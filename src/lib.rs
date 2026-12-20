mod error;
#[allow(clippy::all, dead_code)]
pub mod generated;
#[cfg(feature = "post-quantum")]
mod tls;
mod types;

pub use error::{Error, Result};
pub use types::*;

use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const DEFAULT_BASE_URL: &str = "https://api.hydrafetch.com";
const ACCEPTED: u16 = 202;
const CALL_JOB_TIMEOUT: Duration = Duration::from_secs(330);
const CALL_JOB_POLL: Duration = Duration::from_secs(2);
const MAX_RETRY_WAIT_S: u64 = 30;
const BACKOFF_BASE_MS: u64 = 250;
const BACKOFF_CAP_MS: u64 = 8_000;

#[derive(Deserialize)]
struct ApiError {
    code: Option<String>,
    message: Option<String>,
    details: Option<Value>,
}

#[derive(Deserialize)]
struct Meta {
    #[serde(rename = "requestId")]
    request_id: Option<String>,
}

#[derive(Deserialize)]
struct Envelope {
    success: Option<bool>,
    error: Option<ApiError>,
    meta: Option<Meta>,
    poll: Option<String>,
}

#[derive(Deserialize)]
struct CallJobError {
    code: Option<String>,
    message: Option<String>,
    status: Option<u16>,
}

#[derive(Deserialize)]
struct CallJob {
    #[serde(rename = "jobId")]
    job_id: Option<String>,
    status: String,
    result: Option<Value>,
    error: Option<CallJobError>,
}

pub struct ClientBuilder {
    api_key: Option<String>,
    base_url: String,
    timeout: Duration,
    max_retries: u32,
    job_poll: Duration,
}

impl ClientBuilder {
    pub fn api_key(mut self, key: impl Into<String>) -> Self {
        self.api_key = Some(key.into());
        self
    }

    pub fn base_url(mut self, url: impl Into<String>) -> Self {
        self.base_url = url.into().trim_end_matches('/').to_string();
        self
    }

    pub fn timeout(mut self, d: Duration) -> Self {
        self.timeout = d;
        self
    }

    pub fn max_retries(mut self, n: u32) -> Self {
        self.max_retries = n;
        self
    }

    pub fn job_poll_interval(mut self, d: Duration) -> Self {
        self.job_poll = d;
        self
    }

    pub fn build(self) -> Result<Client> {
        let api_key = self
            .api_key
            .or_else(|| std::env::var("HYDRAFETCH_API_KEY").ok())
            .filter(|k| !k.is_empty())
            .ok_or(Error::MissingApiKey)?;

        let http = reqwest::Client::builder().timeout(self.timeout);
        #[cfg(feature = "post-quantum")]
        let http = match tls::post_quantum_config() {
            Some(config) => http.use_preconfigured_tls(config),
            None => http,
        };
        let http = http.build().map_err(Error::Transport)?;

        Ok(Client {
            api_key,
            base_url: self.base_url,
            http,
            max_retries: self.max_retries,
            job_poll: self.job_poll,
            last_request_id: Arc::new(Mutex::new(None)),
        })
    }
}

#[derive(Clone, Debug)]
pub struct Client {
    api_key: String,
    base_url: String,
    http: reqwest::Client,
    max_retries: u32,
    job_poll: Duration,
    last_request_id: Arc<Mutex<Option<String>>>,
}

impl Client {
    pub fn builder() -> ClientBuilder {
        ClientBuilder {
            api_key: None,
            base_url: DEFAULT_BASE_URL.to_string(),
            timeout: Duration::from_secs(120),
            max_retries: 2,
            job_poll: CALL_JOB_POLL,
        }
    }

    pub fn new(api_key: impl Into<String>) -> Result<Self> {
        Self::builder().api_key(api_key).build()
    }

    pub fn from_env() -> Result<Self> {
        Self::builder().build()
    }

    async fn request<T: for<'de> Deserialize<'de>>(
        &self,
        method: reqwest::Method,
        path: &str,
        body: Option<Value>,
        query: &[(&str, String)],
    ) -> Result<T> {
        let url = format!("{}{}", self.base_url, path);
        let idempotency_key = (method == reqwest::Method::POST).then(idempotency_key);
        let mut attempt = 0;

        loop {
            let mut req = self
                .http
                .request(method.clone(), &url)
                .header("X-API-Key", &self.api_key)
                .header("Accept", "application/json");
            if let Some(key) = &idempotency_key {
                req = req.header("Idempotency-Key", key);
            }

            if !query.is_empty() {
                req = req.query(query);
            }
            if let Some(ref payload) = body {
                req = req.json(payload);
            }

            let response = match req.send().await {
                Ok(r) => r,
                Err(e) if e.is_timeout() => {
                    return Err(Error::Timeout(format!(
                        "request to {path} timed out; raise the timeout, or use the crawl and batch job endpoints for long work"
                    )))
                }
                Err(e) => {
                    if attempt >= self.max_retries {
                        return Err(Error::Transport(e));
                    }
                    attempt += 1;
                    backoff(attempt).await;
                    continue;
                }
            };

            let status = response.status().as_u16();
            let header_wait = response
                .headers()
                .get("retry-after")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.trim().parse::<u64>().ok());
            if let Some(id) = response
                .headers()
                .get("x-request-id")
                .and_then(|v| v.to_str().ok())
            {
                if let Ok(mut last) = self.last_request_id.lock() {
                    *last = Some(id.to_string());
                }
            }
            let text = response.text().await.map_err(Error::Transport)?;
            let parsed: Option<Value> = serde_json::from_str(&text).ok();
            let envelope = parsed.as_ref().and_then(|v| Envelope::deserialize(v).ok());

            let failed = status >= 400
                || envelope
                    .as_ref()
                    .and_then(|e| e.success)
                    .map(|ok| !ok)
                    .unwrap_or(false);

            if failed {
                let (code, message, request_id, body_wait) = match envelope {
                    Some(env) => (
                        env.error.as_ref().and_then(|e| e.code.clone()),
                        env.error.as_ref().and_then(|e| e.message.clone()),
                        env.meta.and_then(|m| m.request_id),
                        env.error
                            .as_ref()
                            .and_then(|e| retry_hint(e.details.as_ref())),
                    ),
                    None => (None, None, None, None),
                };
                let err = Error::Api {
                    code: code.unwrap_or_else(|| format!("HTTP_{status}")),
                    message: message.unwrap_or_else(|| text.chars().take(300).collect()),
                    status,
                    request_id,
                    retry_after: header_wait.or(body_wait),
                };
                if !err.is_retryable() || attempt >= self.max_retries {
                    return Err(err);
                }
                let wait = match err.retry_after() {
                    Some(s) if s > MAX_RETRY_WAIT_S => return Err(err),
                    Some(s) => Duration::from_secs(s),
                    None => backoff_delay(attempt + 1),
                };
                attempt += 1;
                tokio::time::sleep(wait).await;
                continue;
            }

            if status == ACCEPTED {
                if let Some(poll) = envelope.as_ref().and_then(|e| e.poll.clone()) {
                    let payload = self.follow_call_job(&poll).await?;
                    return Ok(serde_json::from_value(payload)?);
                }
            }
            let payload = match parsed {
                Some(Value::Object(mut fields)) => match fields.remove("data") {
                    Some(data) => data,
                    None => Value::Object(fields),
                },
                Some(other) => other,
                None if text.trim().is_empty() => Value::Null,
                None => serde_json::from_str(&text)?,
            };
            return Ok(serde_json::from_value(payload)?);
        }
    }

    async fn follow_call_job(&self, poll: &str) -> Result<Value> {
        let url = format!("{}{}", self.base_url, poll);
        let started = Instant::now();
        let mut blips = 0;
        loop {
            tokio::time::sleep(self.job_poll).await;
            let read = async {
                let response = self
                    .http
                    .get(&url)
                    .header("X-API-Key", &self.api_key)
                    .header("Accept", "application/json")
                    .send()
                    .await?;
                let status = response.status().as_u16();
                Ok::<_, reqwest::Error>((status, response.text().await?))
            };
            let (status, text) = match read.await {
                Ok(read) => {
                    blips = 0;
                    read
                }
                Err(e) if blips < self.max_retries && !e.is_timeout() => {
                    blips += 1;
                    continue;
                }
                Err(e) => return Err(Error::Transport(e)),
            };
            if status >= 400 {
                return Err(Error::Api {
                    code: format!("HTTP_{status}"),
                    message: text.chars().take(300).collect(),
                    status,
                    request_id: None,
                    retry_after: None,
                });
            }
            let job: CallJob = serde_json::from_str(&text)?;
            match job.status.as_str() {
                "completed" => {
                    let result = job.result.unwrap_or(Value::Null);
                    return Ok(match result.get("data") {
                        Some(data) => data.clone(),
                        None => result,
                    });
                }
                "failed" => {
                    let err = job.error.unwrap_or(CallJobError {
                        code: None,
                        message: None,
                        status: None,
                    });
                    return Err(Error::Api {
                        code: err.code.unwrap_or_else(|| "JOB_FAILED".to_string()),
                        message: err.message.unwrap_or_else(|| "The job failed.".to_string()),
                        status: err.status.unwrap_or(500),
                        request_id: job.job_id,
                        retry_after: None,
                    });
                }
                _ => {}
            }
            if started.elapsed() + self.job_poll > CALL_JOB_TIMEOUT {
                return Err(Error::Timeout(format!(
                    "the job did not finish in time; poll {poll} for its result"
                )));
            }
        }
    }

    fn merge(base: Value, extra: Option<impl serde::Serialize>) -> Value {
        let mut body = base;
        if let Some(options) = extra {
            if let Ok(Value::Object(fields)) = serde_json::to_value(options) {
                if let Value::Object(ref mut target) = body {
                    for (k, v) in fields {
                        target.insert(k, v);
                    }
                }
            }
        }
        body
    }

    pub fn last_request_id(&self) -> Option<String> {
        self.last_request_id.lock().ok().and_then(|id| id.clone())
    }

    pub async fn rate_result(&self, input: RateResultInput) -> Result<RateResultResponse> {
        if input.request_id.is_none() && input.url.is_none() {
            return Err(Error::Api {
                code: "VALIDATION_ERROR".to_string(),
                message: "pass request_id or url to say which result you are rating".to_string(),
                status: 400,
                request_id: None,
                retry_after: None,
            });
        }
        let body = serde_json::to_value(input)?;
        self.request(reqwest::Method::POST, "/v1/web/feedback", Some(body), &[])
            .await
    }

    pub async fn scrape(&self, url: &str, options: Option<ScrapeOptions>) -> Result<ScrapeResult> {
        let body = Self::merge(json!({ "url": url }), options);
        self.request(reqwest::Method::POST, "/v1/web/scrape", Some(body), &[])
            .await
    }

    pub async fn markdown(&self, url: &str) -> Result<String> {
        let page = self
            .scrape(
                url,
                Some(ScrapeOptions {
                    formats: Some(vec![Format::Markdown]),
                    ..Default::default()
                }),
            )
            .await?;
        Ok(page.markdown.unwrap_or_default())
    }

    pub async fn map(&self, url: &str, options: Option<MapOptions>) -> Result<MapResult> {
        let body = Self::merge(json!({ "url": url }), options);
        self.request(reqwest::Method::POST, "/v1/web/map", Some(body), &[])
            .await
    }

    pub async fn search(
        &self,
        query: &str,
        options: Option<SearchOptions>,
    ) -> Result<SearchResult> {
        let body = Self::merge(json!({ "query": query }), options);
        self.request(reqwest::Method::POST, "/v1/web/search", Some(body), &[])
            .await
    }

    /// Finds recent news articles about a query, newest first.
    pub async fn news(&self, query: &str, options: Option<NewsOptions>) -> Result<NewsResult> {
        let body = Self::merge(json!({ "query": query }), options);
        self.request(reqwest::Method::POST, "/v1/web/news", Some(body), &[])
            .await
    }

    /// Finds open jobs by the words in the job title, newest first.
    pub async fn search_jobs(
        &self,
        query: &str,
        options: Option<SearchJobsOptions>,
    ) -> Result<Vec<OpenJob>> {
        let body = Self::merge(json!({ "query": query }), options);
        self.request(
            reqwest::Method::POST,
            "/v1/web/index/jobs/search",
            Some(body),
            &[],
        )
        .await
    }

    /// Reports what each company opened and closed since `since`, an ISO 8601 time.
    pub async fn hiring_changes(
        &self,
        domains: &[&str],
        since: &str,
        options: Option<HiringChangesOptions>,
    ) -> Result<Vec<CompanyHiringChanges>> {
        let body = Self::merge(json!({ "domains": domains, "since": since }), options);
        self.request(
            reqwest::Method::POST,
            "/v1/web/index/jobs/changes",
            Some(body),
            &[],
        )
        .await
    }

    /// Returns one company by its domain, or `None` when we cannot find it.
    pub async fn enrich_company(&self, domain: &str) -> Result<Option<CompanyData>> {
        self.enrich_company_by("domain", domain).await
    }

    /// Returns one company by its LinkedIn page, or `None` when we cannot find it.
    pub async fn enrich_company_by_linkedin(
        &self,
        linkedin_url: &str,
    ) -> Result<Option<CompanyData>> {
        self.enrich_company_by("linkedin", linkedin_url).await
    }

    async fn enrich_company_by(&self, key: &str, value: &str) -> Result<Option<CompanyData>> {
        self.request(
            reqwest::Method::GET,
            "/v1/web/companies/enrich",
            None,
            &[(key, value.to_string())],
        )
        .await
    }

    /// Returns one page of companies that match the filters.
    pub async fn search_companies(
        &self,
        options: Option<CompanySearchOptions>,
    ) -> Result<CompanySearchPage> {
        let body = Self::merge(json!({}), options);
        self.request(
            reqwest::Method::POST,
            "/v1/web/companies/search",
            Some(body),
            &[],
        )
        .await
    }

    /// Matches a company name to the companies it most likely is, best first.
    pub async fn resolve_company(
        &self,
        name: &str,
        hints: Option<CompanyResolveHints>,
    ) -> Result<Vec<CompanyCandidate>> {
        let body = Self::merge(json!({ "name": name }), hints);
        let data: crate::generated::CompanyResolveDataDto = self
            .request(
                reqwest::Method::POST,
                "/v1/web/companies/resolve",
                Some(body),
                &[],
            )
            .await?;
        Ok(data.candidates)
    }

    /// Returns one page of investors that match the filters: firms and funds, and companies that also invest.
    pub async fn search_investors(
        &self,
        options: Option<InvestorSearchOptions>,
    ) -> Result<InvestorSearchPage> {
        let body = Self::merge(json!({}), options);
        self.request(
            reqwest::Method::POST,
            "/v1/web/investors/search",
            Some(body),
            &[],
        )
        .await
    }

    /// Returns one investor with a summary of its portfolio, or `None` for an id we do not hold.
    pub async fn get_investor(&self, id: &str) -> Result<Option<InvestorData>> {
        self.request(
            reqwest::Method::GET,
            &format!("/v1/web/investors/{}", path_segment(id)),
            None,
            &[],
        )
        .await
    }

    /// Returns one page of the companies an investor backed, most recent round first, or `None` for an id we do not hold.
    pub async fn investor_portfolio(
        &self,
        id: &str,
        options: Option<InvestorPortfolioOptions>,
    ) -> Result<Option<InvestorPortfolioPage>> {
        let options = options.unwrap_or_default();
        let mut query = Vec::new();
        if let Some(cursor) = options.cursor {
            query.push(("cursor", cursor));
        }
        if let Some(limit) = options.limit {
            query.push(("limit", limit.to_string()));
        }
        self.request(
            reqwest::Method::GET,
            &format!("/v1/web/investors/{}/portfolio", path_segment(id)),
            None,
            &query,
        )
        .await
    }

    pub async fn extract(
        &self,
        urls: &[&str],
        options: Option<ExtractOptions>,
    ) -> Result<ExtractResult> {
        let body = Self::merge(json!({ "urls": urls }), options);
        self.request(reqwest::Method::POST, "/v1/web/extract", Some(body), &[])
            .await
    }

    pub async fn brand(&self, domain: &str) -> Result<BrandResult> {
        self.request(
            reqwest::Method::GET,
            "/v1/web/brand",
            None,
            &[("domain", domain.to_string())],
        )
        .await
    }

    pub async fn logo(&self, domain: &str, options: Option<LogoOptions>) -> Result<LogoResult> {
        let mut query = vec![("domain", domain.to_string())];
        if let Some(opts) = options {
            if let Some(theme) = opts.theme {
                query.push(("theme", theme));
            }
            if let Some(kind) = opts.kind {
                query.push(("type", kind));
            }
        }
        self.request(reqwest::Method::GET, "/v1/web/brand/logo", None, &query)
            .await
    }

    pub async fn styleguide(&self, domain_or_url: &str) -> Result<StyleguideResult> {
        self.styleguide_with(domain_or_url, StyleguideOptions::default())
            .await
    }

    pub async fn styleguide_with(
        &self,
        domain_or_url: &str,
        options: StyleguideOptions,
    ) -> Result<StyleguideResult> {
        let lower = domain_or_url.to_ascii_lowercase();
        let key = if lower.starts_with("http://") || lower.starts_with("https://") {
            "url"
        } else {
            "domain"
        };
        let mut query = vec![(key, domain_or_url.to_string())];
        if let Some(max_age) = options.max_age {
            query.push(("maxAge", max_age.to_string()));
        }
        self.request(reqwest::Method::GET, "/v1/web/styleguide", None, &query)
            .await
    }

    pub async fn screenshot(
        &self,
        url: &str,
        options: Option<ScreenshotOptions>,
    ) -> Result<ScreenshotResult> {
        let body = Self::merge(json!({ "url": url }), options);
        self.request(reqwest::Method::POST, "/v1/web/screenshot", Some(body), &[])
            .await
    }

    pub async fn images(&self, url: &str) -> Result<ImagesResult> {
        self.request(
            reqwest::Method::POST,
            "/v1/web/images",
            Some(json!({ "url": url })),
            &[],
        )
        .await
    }

    pub async fn start_crawl(&self, url: &str, options: Option<CrawlOptions>) -> Result<String> {
        let body = Self::merge(json!({ "url": url }), options);
        let payload: Value = self
            .request(reqwest::Method::POST, "/v1/web/crawl", Some(body), &[])
            .await?;
        job_id(&payload, "crawlId")
    }

    pub async fn start_batch(
        &self,
        urls: &[&str],
        options: Option<BatchOptions>,
    ) -> Result<String> {
        Ok(self.submit_batch(urls, options).await?.batch_id)
    }

    pub async fn submit_batch(
        &self,
        urls: &[&str],
        options: Option<BatchOptions>,
    ) -> Result<BatchAccepted> {
        let body = Self::merge(json!({ "urls": urls }), options);
        let payload: Value = self
            .request(reqwest::Method::POST, "/v1/web/batch", Some(body), &[])
            .await?;
        let invalid_urls = payload
            .get("invalidUrls")
            .and_then(Value::as_array)
            .map(|urls| {
                urls.iter()
                    .filter_map(|u| u.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        let meta = payload
            .get("meta")
            .and_then(|m| crate::generated::WebResponseMeta::deserialize(m).ok())
            .unwrap_or_else(|| crate::generated::WebResponseMeta {
                credits_used: 0,
                request_id: self.last_request_id().unwrap_or_default(),
            });
        Ok(BatchAccepted {
            batch_id: job_id(&payload, "batchId")?,
            invalid_urls,
            meta,
            status: crate::generated::BatchAcceptedDtoStatus::Queued,
        })
    }

    pub async fn crawl_status(&self, id: &str) -> Result<Job> {
        self.crawl_status_page(id, StatusPage::default()).await
    }

    pub async fn crawl_status_page(&self, id: &str, page: StatusPage) -> Result<Job> {
        self.request(
            reqwest::Method::GET,
            &format!("/v1/web/crawl/{id}"),
            None,
            &page.query(),
        )
        .await
    }

    pub async fn batch_status(&self, id: &str) -> Result<Job> {
        self.batch_status_page(id, StatusPage::default()).await
    }

    pub async fn batch_status_page(&self, id: &str, page: StatusPage) -> Result<Job> {
        self.request(
            reqwest::Method::GET,
            &format!("/v1/web/batch/{id}"),
            None,
            &page.query(),
        )
        .await
    }

    pub async fn cancel_crawl(&self, id: &str) -> Result<Job> {
        self.request(
            reqwest::Method::DELETE,
            &format!("/v1/web/crawl/{id}"),
            None,
            &[],
        )
        .await
    }

    pub async fn create_monitor(&self, input: &MonitorInput) -> Result<Monitor> {
        let body = serde_json::to_value(input)?;
        self.request(reqwest::Method::POST, "/v1/web/monitors", Some(body), &[])
            .await
    }

    pub async fn list_monitors(&self, page: MonitorPage) -> Result<Vec<Monitor>> {
        self.request(
            reqwest::Method::GET,
            "/v1/web/monitors",
            None,
            &page_query(page),
        )
        .await
    }

    pub async fn get_monitor(&self, id: &str) -> Result<Monitor> {
        self.request(reqwest::Method::GET, &monitor_path(id, &[]), None, &[])
            .await
    }

    pub async fn update_monitor(&self, id: &str, changes: &MonitorChanges) -> Result<Monitor> {
        let body = serde_json::to_value(changes)?;
        self.request(
            reqwest::Method::PATCH,
            &monitor_path(id, &[]),
            Some(body),
            &[],
        )
        .await
    }

    pub async fn delete_monitor(&self, id: &str) -> Result<()> {
        self.request::<serde_json::Value>(
            reqwest::Method::DELETE,
            &monitor_path(id, &[]),
            None,
            &[],
        )
        .await
        .map(|_| ())
    }

    pub async fn run_monitor(&self, id: &str) -> Result<MonitorCheckSummary> {
        self.request(
            reqwest::Method::POST,
            &monitor_path(id, &["run"]),
            None,
            &[],
        )
        .await
    }

    pub async fn list_monitor_checks(
        &self,
        id: &str,
        page: MonitorPage,
    ) -> Result<Vec<MonitorCheckSummary>> {
        self.request(
            reqwest::Method::GET,
            &monitor_path(id, &["checks"]),
            None,
            &page_query(page),
        )
        .await
    }

    pub async fn get_monitor_check(&self, id: &str, check_id: &str) -> Result<MonitorCheck> {
        self.request(
            reqwest::Method::GET,
            &monitor_path(id, &["checks", check_id]),
            None,
            &[],
        )
        .await
    }

    pub async fn cancel_batch(&self, id: &str) -> Result<Job> {
        self.request(
            reqwest::Method::DELETE,
            &format!("/v1/web/batch/{id}"),
            None,
            &[],
        )
        .await
    }

    pub async fn crawl(
        &self,
        url: &str,
        options: Option<CrawlOptions>,
        wait: Option<WaitOptions>,
    ) -> Result<Job> {
        let id = self.start_crawl(url, options).await?;
        self.poll(JobKind::Crawl, &id, wait.unwrap_or_default())
            .await
    }

    pub async fn batch(
        &self,
        urls: &[&str],
        options: Option<BatchOptions>,
        wait: Option<WaitOptions>,
    ) -> Result<Job> {
        let id = self.start_batch(urls, options).await?;
        self.poll(JobKind::Batch, &id, wait.unwrap_or_default())
            .await
    }

    async fn poll(&self, kind: JobKind, id: &str, wait: WaitOptions) -> Result<Job> {
        let deadline = Instant::now() + wait.timeout;
        let progress = StatusPage {
            offset: None,
            limit: Some(0),
        };
        loop {
            let job = self.status_page(kind, id, progress).await?;
            if job.is_done() {
                return self.every_page(kind, id).await;
            }
            if Instant::now() + wait.poll_interval > deadline {
                return Err(Error::Timeout(format!(
                    "job did not finish within {:?}; it is still running server-side, so poll its status or pass a webhook",
                    wait.timeout
                )));
            }
            tokio::time::sleep(wait.poll_interval).await;
        }
    }

    async fn status_page(&self, kind: JobKind, id: &str, page: StatusPage) -> Result<Job> {
        match kind {
            JobKind::Crawl => self.crawl_status_page(id, page).await,
            JobKind::Batch => self.batch_status_page(id, page).await,
        }
    }

    async fn every_page(&self, kind: JobKind, id: &str) -> Result<Job> {
        let mut pages = Vec::new();
        let mut offset = 0u32;
        loop {
            let page = StatusPage {
                offset: Some(offset),
                limit: None,
            };
            let mut job = self.status_page(kind, id, page).await?;
            pages.append(&mut job.pages);
            match job.next_offset.and_then(|next| u32::try_from(next).ok()) {
                Some(next) if next > offset => offset = next,
                _ => {
                    job.pages = pages;
                    job.offset = 0;
                    job.next_offset = None;
                    return Ok(job);
                }
            }
        }
    }
}

#[derive(Clone, Copy)]
enum JobKind {
    Crawl,
    Batch,
}

fn path_segment(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for b in raw.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn monitor_path(id: &str, rest: &[&str]) -> String {
    let mut path = format!("/v1/web/monitors/{}", path_segment(id));
    for part in rest {
        path.push('/');
        path.push_str(&path_segment(part));
    }
    path
}

fn page_query(page: MonitorPage) -> Vec<(&'static str, String)> {
    let mut query = Vec::new();
    if let Some(limit) = page.limit {
        query.push(("limit", limit.to_string()));
    }
    if let Some(offset) = page.offset {
        query.push(("offset", offset.to_string()));
    }
    query
}

fn job_id(payload: &Value, key: &str) -> Result<String> {
    for candidate in [key, "id"] {
        if let Some(value) = payload.get(candidate).and_then(|v| v.as_str()) {
            if !value.is_empty() {
                return Ok(value.to_string());
            }
        }
    }
    Err(Error::Api {
        code: "NO_JOB_ID".into(),
        message: "job accepted but returned no id".into(),
        status: 502,
        request_id: None,
        retry_after: None,
    })
}

fn idempotency_key() -> String {
    use std::hash::BuildHasher;
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let high = std::collections::hash_map::RandomState::new().hash_one(seed);
    let low = std::collections::hash_map::RandomState::new().hash_one(seed);
    format!("{high:016x}{low:016x}")
}

fn retry_hint(details: Option<&Value>) -> Option<u64> {
    let details = details?;
    ["retryAfterSeconds", "retryAfter"]
        .iter()
        .find_map(|k| details.get(k).and_then(Value::as_u64))
}

fn backoff_delay(attempt: u32) -> Duration {
    let ceiling = (BACKOFF_BASE_MS << attempt.min(5)).min(BACKOFF_CAP_MS);
    let noise = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| u64::from(d.subsec_nanos()));
    Duration::from_millis(noise % (ceiling + 1))
}

async fn backoff(attempt: u32) {
    tokio::time::sleep(backoff_delay(attempt)).await;
}
