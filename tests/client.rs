use hydrafetch::{
    BatchOptions, Client, CompanyResolveHints, CompanySearchOptions, ExtractOptions, Format,
    InvestorKind, InvestorPortfolioOptions, InvestorSearchOptions, Location, MonitorChanges,
    MonitorInput, MonitorPage, MonitorSchedule, MonitorTarget, NewsOptions, RateResultInput,
    Rating, ScrapeOptions, SearchJobsOptions, WaitOptions,
};
use serde_json::{json, Value};
use std::time::Duration;
use wiremock::matchers::{header, method, path, query_param};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

async fn client_for(server: &MockServer) -> Client {
    Client::builder()
        .api_key("hf_test")
        .base_url(server.uri())
        .max_retries(0)
        .build()
        .unwrap()
}

fn ok(body: Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(body)
}

#[tokio::test]
async fn sends_api_key_header_and_never_bearer() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/web/scrape"))
        .and(header("x-api-key", "hf_test"))
        .respond_with(ok(
            json!({ "success": true, "data": { "url": "u", "finalUrl": "u", "redirected": false, "status": 200, "cached": false, "metadata": { "title": null, "structure": "markdown", "pageType": "article", "wordCount": 2, "description": null, "language": null, "author": null, "siteName": null, "publishedTime": null, "modifiedTime": null, "image": null }, "markdown": "# hi" } }),
        ))
        .mount(&server)
        .await;

    let hf = client_for(&server).await;
    let page = hf.scrape("https://example.com", None).await.unwrap();
    assert_eq!(page.markdown.as_deref(), Some("# hi"));

    let requests = server.received_requests().await.unwrap();
    assert!(requests[0].headers.get("authorization").is_none());
}

#[tokio::test]
async fn missing_key_is_rejected_at_construction() {
    std::env::remove_var("HYDRAFETCH_API_KEY");
    let err = Client::builder().build().unwrap_err();
    assert_eq!(err.code(), "MISSING_API_KEY");
}

#[tokio::test]
async fn options_ride_alongside_the_url() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/web/scrape"))
        .respond_with(ok(json!({ "success": true, "data": { "url": "u", "finalUrl": "u", "redirected": false, "status": 200, "cached": false, "metadata": { "title": null, "structure": "markdown", "pageType": "article", "wordCount": 2, "description": null, "language": null, "author": null, "siteName": null, "publishedTime": null, "modifiedTime": null, "image": null } } })))
        .mount(&server)
        .await;

    let hf = client_for(&server).await;
    hf.scrape(
        "https://example.com",
        Some(ScrapeOptions {
            formats: Some(vec![Format::Markdown, Format::Links]),
            prefer_structure: Some(true),
            ..Default::default()
        }),
    )
    .await
    .unwrap();

    let requests = server.received_requests().await.unwrap();
    let body: Value = requests[0].body_json().unwrap();
    assert_eq!(body["url"], "https://example.com");
    assert_eq!(body["preferStructure"], true);
    assert_eq!(body["formats"], json!(["markdown", "links"]));
    assert!(body.get("timeout").is_none());
}

#[tokio::test]
async fn extract_sends_location_and_headers() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/web/extract"))
        .respond_with(ok(json!({ "success": true, "data": { "results": [] } })))
        .mount(&server)
        .await;

    let hf = client_for(&server).await;
    hf.extract(
        &["https://shop.example/s?q=ghee"],
        Some(ExtractOptions {
            prompt: Some("products and prices".into()),
            location: Some(Location {
                country: Some("in".into()),
                languages: Some(vec!["en-IN".into()]),
            }),
            headers: Some([("Cookie".to_string(), "store_id=42".to_string())].into()),
            ..Default::default()
        }),
    )
    .await
    .unwrap();

    let requests = server.received_requests().await.unwrap();
    let body: Value = requests[0].body_json().unwrap();
    assert_eq!(
        body["location"],
        json!({ "country": "in", "languages": ["en-IN"] })
    );
    assert_eq!(body["headers"], json!({ "Cookie": "store_id=42" }));
}

#[tokio::test]
async fn brand_asks_for_the_styleguide_fresh() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/web/brand"))
        .and(query_param("domain", "stripe.com"))
        .and(query_param("include", "styleguide"))
        .and(query_param("maxAge", "0"))
        .respond_with(ok(json!({ "success": true, "data": {} })))
        .expect(1)
        .mount(&server)
        .await;

    let hf = client_for(&server).await;
    let _ = hf
        .brand_with(
            "stripe.com",
            hydrafetch::BrandOptions {
                include: vec![hydrafetch::BrandInclude::Styleguide],
                max_age: Some(0),
            },
        )
        .await;
}

#[tokio::test]
async fn brand_without_options_sends_only_the_domain() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/web/brand"))
        .respond_with(ok(json!({ "success": true, "data": {} })))
        .mount(&server)
        .await;

    let hf = client_for(&server).await;
    let _ = hf.brand("stripe.com").await;
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests[0].url.query(), Some("domain=stripe.com"));
}

#[tokio::test]
async fn scrape_images_format_is_sent_and_typed() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/web/scrape"))
        .respond_with(ok(
            json!({ "success": true, "data": { "url": "u", "finalUrl": "u", "redirected": false, "status": 200, "cached": false, "metadata": { "title": null, "structure": "markdown", "pageType": "article", "wordCount": 2, "description": null, "language": null, "author": null, "siteName": null, "publishedTime": null, "modifiedTime": null, "image": null }, "images": [{ "src": "https://x/a.png", "alt": "A", "width": 10, "height": 20 }] } }),
        ))
        .mount(&server)
        .await;

    let hf = client_for(&server).await;
    let page = hf
        .scrape(
            "https://example.com",
            Some(ScrapeOptions {
                formats: Some(vec![Format::Images]),
                ..Default::default()
            }),
        )
        .await
        .unwrap();

    let body: Value = server.received_requests().await.unwrap()[0]
        .body_json()
        .unwrap();
    assert_eq!(body["formats"], json!(["images"]));
    assert_eq!(page.images[0].src, "https://x/a.png");
}

#[tokio::test]
async fn error_carries_code_status_and_request_id() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(401).set_body_json(json!({
            "success": false,
            "error": { "code": "UNAUTHORIZED", "message": "Invalid API key" },
            "meta": { "requestId": "abc" }
        })))
        .mount(&server)
        .await;

    let hf = client_for(&server).await;
    let err = hf.scrape("https://example.com", None).await.unwrap_err();
    assert_eq!(err.code(), "UNAUTHORIZED");
    assert_eq!(err.status(), Some(401));
    assert_eq!(err.request_id(), Some("abc"));
    assert!(err.is_auth());
}

#[tokio::test]
async fn classifies_statuses() {
    for (status, check) in [
        (401u16, "auth"),
        (402, "credits"),
        (422, "invalid"),
        (429, "retryable"),
        (503, "retryable"),
    ] {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(
                ResponseTemplate::new(status)
                    .set_body_json(json!({ "success": false, "error": { "message": "x" } })),
            )
            .mount(&server)
            .await;

        let hf = client_for(&server).await;
        let err = hf.scrape("https://example.com", None).await.unwrap_err();
        let matched = match check {
            "auth" => err.is_auth(),
            "credits" => err.is_out_of_credits(),
            "invalid" => err.is_invalid_request(),
            _ => err.is_retryable(),
        };
        assert!(matched, "status {status} should classify as {check}");
    }
}

#[tokio::test]
async fn does_not_retry_validation_failures() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(
            ResponseTemplate::new(422)
                .set_body_json(json!({ "success": false, "error": { "message": "bad url" } })),
        )
        .expect(1)
        .mount(&server)
        .await;

    let hf = Client::builder()
        .api_key("hf_test")
        .base_url(server.uri())
        .max_retries(3)
        .build()
        .unwrap();

    assert!(hf.scrape("nope", None).await.is_err());
}

#[tokio::test]
async fn batch_id_comes_from_top_level() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/web/batch"))
        .respond_with(
            ResponseTemplate::new(201)
                .set_body_json(json!({ "batchId": "b_1", "status": "running" })),
        )
        .mount(&server)
        .await;

    let hf = client_for(&server).await;
    assert_eq!(
        hf.start_batch(&["https://a.example"], None).await.unwrap(),
        "b_1"
    );
}

#[tokio::test]
async fn per_page_options_nest_under_scrape_options() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/web/batch"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({ "batchId": "b_1" })))
        .mount(&server)
        .await;

    let hf = client_for(&server).await;
    hf.start_batch(
        &["https://a.example"],
        Some(BatchOptions {
            scrape_options: Some(ScrapeOptions {
                formats: Some(vec![Format::Markdown]),
                ..Default::default()
            }),
            ..Default::default()
        }),
    )
    .await
    .unwrap();

    let requests = server.received_requests().await.unwrap();
    let body: Value = requests[0].body_json().unwrap();
    assert_eq!(body["scrapeOptions"]["formats"], json!(["markdown"]));
    assert!(body.get("formats").is_none());
}

#[tokio::test]
async fn polls_progress_only_then_collects_every_page() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/web/batch"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({ "batchId": "b_1" })))
        .mount(&server)
        .await;

    let statuses = std::sync::Mutex::new(vec!["completed", "running", "running"]);
    let reads = std::sync::Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    let seen = reads.clone();
    Mock::given(method("GET"))
        .and(path("/v1/web/batch/b_1"))
        .respond_with(move |req: &Request| {
            let query = req.url.query().unwrap_or("").to_string();
            seen.lock().unwrap().push(query.clone());
            let page = |url: &str| json!({ "url": url, "status": "completed", "depth": 0, "discoveredVia": "requested", "error": null, "errorCode": null, "retryable": null, "data": null });
            let (status, pages, next) = if query.contains("limit=0") {
                (statuses.lock().unwrap().pop().unwrap_or("completed"), json!([]), Value::Null)
            } else if query.contains("offset=2") {
                ("completed", json!([page("https://c.example")]), Value::Null)
            } else {
                ("completed", json!([page("https://a.example"), page("https://b.example")]), json!(2))
            };
            ok(json!({ "success": true, "data": { "id": "b_1", "kind": "batch", "status": status, "seedUrl": null, "total": 3, "completed": 3, "failed": 0, "creditsUsed": 3, "offset": 0, "nextOffset": next, "pages": pages } }))
        })
        .mount(&server)
        .await;

    let hf = client_for(&server).await;
    let job = hf
        .batch(
            &["https://a.example"],
            None,
            Some(WaitOptions {
                poll_interval: Duration::from_millis(1),
                timeout: Duration::from_secs(5),
            }),
        )
        .await
        .unwrap();

    let urls: Vec<&str> = job.pages.iter().map(|p| p.url.as_str()).collect();
    assert_eq!(
        urls,
        [
            "https://a.example",
            "https://b.example",
            "https://c.example"
        ]
    );
    assert_eq!(job.next_offset, None);
    let reads = reads.lock().unwrap().clone();
    assert!(reads[..3].iter().all(|q| q == "limit=0"));
    assert_eq!(reads[3..], ["offset=0".to_string(), "offset=2".to_string()]);
}

#[tokio::test]
async fn job_polling_times_out() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/web/batch"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({ "batchId": "b_1" })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/web/batch/b_1"))
        .respond_with(ok(
            json!({ "success": true, "data": { "id": "b_1", "kind": "batch", "status": "running", "seedUrl": null, "total": 1, "completed": 0, "failed": 0, "creditsUsed": 0, "offset": 0, "nextOffset": null, "pages": [] } }),
        ))
        .mount(&server)
        .await;

    let hf = client_for(&server).await;
    let err = hf
        .batch(
            &["https://a.example"],
            None,
            Some(WaitOptions {
                poll_interval: Duration::from_millis(1),
                timeout: Duration::from_millis(5),
            }),
        )
        .await
        .unwrap_err();

    assert!(err.is_timeout());
}

#[tokio::test]
async fn rate_result_posts_the_rating_for_the_last_request() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/web/scrape"))
        .respond_with(
            ok(json!({ "success": true, "data": { "url": "u", "finalUrl": "u", "redirected": false, "status": 200, "cached": false, "metadata": { "title": null, "structure": "markdown", "pageType": "article", "wordCount": 2, "description": null, "language": null, "author": null, "siteName": null, "publishedTime": null, "modifiedTime": null, "image": null }, "markdown": "# hi" } }))
                .insert_header("x-request-id", "r1"),
        )
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/web/feedback"))
        .respond_with(ok(
            json!({ "success": true, "data": { "id": "f1", "requestId": "r1", "rating": "bad" } }),
        ))
        .mount(&server)
        .await;

    let hf = client_for(&server).await;
    hf.scrape("https://example.com", None).await.unwrap();
    assert_eq!(hf.last_request_id().as_deref(), Some("r1"));

    let mut input = RateResultInput::for_request(hf.last_request_id().unwrap(), Rating::Bad);
    input.reasons = vec!["missing_content".to_string()];
    input.note = Some("no prices".to_string());
    let out = hf.rate_result(input).await.unwrap();
    assert_eq!(out.rating, Rating::Bad);

    let requests = server.received_requests().await.unwrap();
    let body: Value = serde_json::from_slice(&requests[1].body).unwrap();
    assert_eq!(
        body,
        json!({ "requestId": "r1", "rating": "bad", "reasons": ["missing_content"], "note": "no prices" })
    );
}

#[tokio::test]
async fn rate_result_needs_a_target() {
    let server = MockServer::start().await;
    let hf = client_for(&server).await;
    let input = RateResultInput {
        request_id: None,
        url: None,
        rating: Rating::Good,
        reasons: Vec::new(),
        note: None,
    };
    assert!(hf.rate_result(input).await.is_err());
}

#[tokio::test]
async fn search_jobs_posts_the_query_and_returns_the_list() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/web/index/jobs/search"))
        .respond_with(ok(json!({ "success": true, "data": [{
            "title": "Data Engineer", "company": null, "domain": "acme.com", "board": "greenhouse",
            "department": null, "location": "Berlin", "country": "DE",
            "region": null, "remote": false, "employmentType": null,
            "postedAt": null, "firstSeenAt": "2026-11-01T00:00:00Z", "url": null,
            "applyUrl": null, "pay": { "min": 70000, "max": null, "currency": "EUR", "interval": "year" },
            "seniority": null, "skills": [], "workArrangement": null,
            "experienceYears": 2, "visaSponsorship": null, "education": "bachelor"
        }] })))
        .mount(&server)
        .await;
    let hf = client_for(&server).await;
    let options = SearchJobsOptions {
        location: Some("Berlin".to_string()),
        visa_sponsorship: Some(false),
        max_experience_years: Some(0),
        limit: Some(20),
        ..Default::default()
    };
    let jobs = hf
        .search_jobs("data engineer", Some(options))
        .await
        .unwrap();
    assert_eq!(jobs.len(), 1);
    assert_eq!(jobs[0].pay.as_ref().unwrap().min, Some(70000.0));
    let requests = server.received_requests().await.unwrap();
    let body: Value = requests[0].body_json().unwrap();
    assert_eq!(
        body,
        json!({
            "query": "data engineer",
            "location": "Berlin",
            "visaSponsorship": false,
            "maxExperienceYears": 0,
            "limit": 20
        })
    );
}

#[tokio::test]
async fn hiring_changes_sends_the_domains_and_since() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/web/index/jobs/changes"))
        .respond_with(ok(json!({ "success": true, "data": [{
            "domain": "acme.com", "company": "Acme", "lastReadAt": null, "since": "2026-10-01",
            "totals": { "open": 4, "opened": 2, "closed": 1 },
            "byDepartment": {}, "bySeniority": {}, "byLocation": {},
            "opened": [], "closed": [], "truncated": false
        }] })))
        .mount(&server)
        .await;
    let hf = client_for(&server).await;
    let out = hf
        .hiring_changes(&["acme.com"], "2026-10-01", None)
        .await
        .unwrap();
    assert_eq!(out[0].totals.opened, 2);
    let requests = server.received_requests().await.unwrap();
    let body: Value = requests[0].body_json().unwrap();
    assert_eq!(
        body,
        json!({ "domains": ["acme.com"], "since": "2026-10-01" })
    );
}

#[tokio::test]
async fn news_posts_the_query_and_window() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/web/news"))
        .respond_with(ok(json!({ "success": true, "data": {
            "query": "acme raises", "status": "ok", "results": [{
                "title": "Acme raises $10M", "url": "https://example.com/a", "source": null,
                "publishedAt": "2026-11-04T10:00:00Z", "snippet": null, "data": null
            }]
        } })))
        .mount(&server)
        .await;
    let hf = client_for(&server).await;
    let options = NewsOptions {
        time_range: Some("day".to_string()),
        limit: Some(5),
        ..Default::default()
    };
    let news = hf.news("acme raises", Some(options)).await.unwrap();
    assert_eq!(news.status.to_string(), "ok");
    assert_eq!(news.results[0].published_at, "2026-11-04T10:00:00Z");
    let requests = server.received_requests().await.unwrap();
    let body: Value = requests[0].body_json().unwrap();
    assert_eq!(
        body,
        json!({ "query": "acme raises", "timeRange": "day", "limit": 5 })
    );
}

#[tokio::test]
async fn map_reads_each_link_with_its_lastmod() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/web/map"))
        .respond_with(ok(json!({ "success": true, "data": {
            "url": "https://example.com",
            "links": [
                { "url": "https://example.com/a", "lastmod": "2026-10-20T00:00:00.000Z" },
                { "url": "https://example.com/b", "lastmod": null }
            ],
            "count": 2, "total": 53, "truncated": false
        } })))
        .mount(&server)
        .await;
    let hf = client_for(&server).await;
    let site = hf.map("https://example.com", None).await.unwrap();
    assert_eq!(site.links.len(), 2);
    assert_eq!(site.links[0].url, "https://example.com/a");
    assert!(site.links[1].lastmod.is_none());
    assert_eq!(site.total, 53);
}

fn page_json() -> Value {
    json!({ "url": "u", "finalUrl": "u", "redirected": false, "status": 200, "cached": false, "metadata": { "title": null, "structure": "markdown", "pageType": "article", "wordCount": 2, "description": null, "language": null, "author": null, "siteName": null, "publishedTime": null, "modifiedTime": null, "image": null }, "markdown": "# hi" })
}

async fn polling_client(server: &MockServer) -> Client {
    Client::builder()
        .api_key("hf_test")
        .base_url(server.uri())
        .max_retries(0)
        .job_poll_interval(Duration::from_millis(1))
        .build()
        .unwrap()
}

#[tokio::test]
async fn a_202_is_followed_until_the_job_completes() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/web/scrape"))
        .respond_with(ResponseTemplate::new(202).set_body_json(
            json!({ "jobId": "j-1", "status": "running", "poll": "/v1/web/jobs/j-1" }),
        ))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/web/jobs/j-1"))
        .respond_with(ok(
            json!({ "jobId": "j-1", "status": "completed", "result": { "data": page_json() } }),
        ))
        .mount(&server)
        .await;

    let page = polling_client(&server)
        .await
        .scrape("https://example.com", None)
        .await
        .unwrap();
    assert_eq!(page.markdown.as_deref(), Some("# hi"));
}

#[tokio::test]
async fn a_failed_job_returns_the_error_the_call_would_have() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/web/scrape"))
        .respond_with(ResponseTemplate::new(202).set_body_json(
            json!({ "jobId": "j-1", "status": "running", "poll": "/v1/web/jobs/j-1" }),
        ))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/web/jobs/j-1"))
        .respond_with(ok(json!({ "jobId": "j-1", "status": "failed", "error": { "code": "SERVICE_UNAVAILABLE", "message": "walled", "status": 503 } })))
        .mount(&server)
        .await;

    let err = polling_client(&server)
        .await
        .scrape("https://example.com", None)
        .await
        .unwrap_err();
    match err {
        hydrafetch::Error::Api { code, status, .. } => {
            assert_eq!(code, "SERVICE_UNAVAILABLE");
            assert_eq!(status, 503);
        }
        other => panic!("unexpected {other:?}"),
    }
}

fn retrying_client(server: &MockServer) -> Client {
    Client::builder()
        .api_key("hf_test")
        .base_url(server.uri())
        .max_retries(2)
        .build()
        .unwrap()
}

#[tokio::test]
async fn waits_for_the_retry_after_header_before_retrying() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/web/map"))
        .respond_with(
            ResponseTemplate::new(429)
                .insert_header("Retry-After", "1")
                .set_body_json(json!({ "success": false, "error": { "code": "TOO_MANY_REQUESTS", "message": "slow down" } })),
        )
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/web/map"))
        .respond_with(ok(json!({ "success": true, "data": { "url": "u", "links": [], "count": 0, "total": 0, "truncated": false } })))
        .mount(&server)
        .await;

    let started = std::time::Instant::now();
    let result = retrying_client(&server)
        .map("https://example.com", None)
        .await;
    assert!(result.is_ok(), "{result:?}");
    assert!(started.elapsed() >= Duration::from_millis(950));
}

#[tokio::test]
async fn returns_at_once_when_the_server_asks_for_a_long_wait() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/web/map"))
        .respond_with(ResponseTemplate::new(503).set_body_json(json!({
            "success": false,
            "error": { "code": "SERVICE_UNAVAILABLE", "message": "later", "details": { "retryAfterSeconds": 900 } }
        })))
        .mount(&server)
        .await;

    let err = retrying_client(&server)
        .map("https://example.com", None)
        .await
        .unwrap_err();
    assert_eq!(err.retry_after(), Some(900));
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
}

#[tokio::test]
async fn reuses_one_idempotency_key_across_retries_of_a_post() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/web/map"))
        .respond_with(
            ResponseTemplate::new(503)
                .set_body_json(json!({ "success": false, "error": { "message": "busy" } })),
        )
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/web/map"))
        .respond_with(ok(json!({ "success": true, "data": { "url": "u", "links": [], "count": 0, "total": 0, "truncated": false } })))
        .mount(&server)
        .await;

    retrying_client(&server)
        .map("https://example.com", None)
        .await
        .unwrap();
    retrying_client(&server)
        .map("https://example.com", None)
        .await
        .unwrap();

    let keys: Vec<String> = server
        .received_requests()
        .await
        .unwrap()
        .iter()
        .map(|r| {
            r.headers
                .get("idempotency-key")
                .unwrap()
                .to_str()
                .unwrap()
                .to_string()
        })
        .collect();
    assert_eq!(keys.len(), 3);
    assert_eq!(keys[0], keys[1]);
    assert_ne!(keys[1], keys[2]);
}

#[tokio::test]
async fn cancel_sends_delete_on_the_job_id() {
    let server = MockServer::start().await;
    for kind in ["crawl", "batch"] {
        Mock::given(method("DELETE"))
            .and(path(format!("/v1/web/{kind}/j_1")))
            .respond_with(ok(
                json!({ "success": true, "data": { "id": "j_1", "kind": kind, "status": "cancelled", "seedUrl": null, "total": 1, "completed": 0, "failed": 0, "creditsUsed": 0, "offset": 0, "nextOffset": null, "pages": [] } }),
            ))
            .mount(&server)
            .await;
    }
    let hf = client_for(&server).await;
    let crawl = hf.cancel_crawl("j_1").await.unwrap();
    let batch = hf.cancel_batch("j_1").await.unwrap();
    assert_eq!(
        [format!("{:?}", crawl.status), format!("{:?}", batch.status)],
        ["Cancelled", "Cancelled"]
    );
}

#[tokio::test]
async fn submit_batch_says_which_urls_were_skipped() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/web/batch"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "batchId": "b_1",
            "status": "queued",
            "invalidUrls": ["htps//a"],
            "meta": { "requestId": "r_1", "creditsUsed": 0 }
        })))
        .mount(&server)
        .await;
    let hf = client_for(&server).await;
    let accepted = hf
        .submit_batch(&["https://a.example", "htps//a"], None)
        .await
        .unwrap();
    assert_eq!(
        (
            accepted.batch_id.as_str(),
            accepted.invalid_urls,
            accepted.meta.request_id.as_str()
        ),
        ("b_1", vec!["htps//a".to_string()], "r_1")
    );
}

fn monitor_json() -> Value {
    json!({
        "id": "mon_1", "name": "Competitors", "status": "active", "pausedReason": null,
        "schedule": { "every": "1h" },
        "targets": [{ "id": "t1", "type": "site", "url": "https://acme.com/blog", "limit": 200, "readNewPages": true }],
        "webhook": null, "retentionDays": 30, "email": "off",
        "nextRunAt": null, "lastRunAt": null, "lastCheck": null, "createdAt": "2026-11-20T10:00:00.000Z"
    })
}

fn summary_json() -> Value {
    json!({
        "id": "chk_1", "status": "completed", "trigger": "manual", "totalPages": 1,
        "same": 0, "changed": 0, "new": 1, "removed": 0, "error": 0, "creditsUsed": 2,
        "startedAt": "2026-11-20T10:00:00.000Z", "finishedAt": "2026-11-20T10:00:05.000Z"
    })
}

#[tokio::test]
async fn create_monitor_sends_targets_as_the_api_names_them() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/web/monitors"))
        .respond_with(
            ResponseTemplate::new(201)
                .set_body_json(json!({ "success": true, "data": monitor_json() })),
        )
        .mount(&server)
        .await;
    let hf = client_for(&server).await;
    let monitor = hf
        .create_monitor(&MonitorInput {
            name: "Competitors".into(),
            schedule: MonitorSchedule { every: "1h".into() },
            targets: vec![
                MonitorTarget::pages(["https://acme.com/pricing"]).goal("a plan gets cheaper"),
                MonitorTarget::site("https://acme.com/blog"),
                MonitorTarget::search("acme funding"),
            ],
            email: Some("daily".into()),
            ..MonitorInput::default()
        })
        .await
        .unwrap();
    assert_eq!(monitor.id, "mon_1");
    let sent: Value = server.received_requests().await.unwrap()[0]
        .body_json()
        .unwrap();
    assert_eq!(
        sent,
        json!({
            "name": "Competitors",
            "schedule": { "every": "1h" },
            "targets": [
                { "type": "pages", "urls": ["https://acme.com/pricing"], "goal": "a plan gets cheaper" },
                { "type": "site", "url": "https://acme.com/blog" },
                { "type": "search", "query": "acme funding" }
            ],
            "email": "daily"
        })
    );
}

#[tokio::test]
async fn monitor_routes() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/web/monitors"))
        .and(query_param("limit", "10"))
        .respond_with(ok(json!({ "success": true, "data": [monitor_json()] })))
        .mount(&server)
        .await;
    Mock::given(method("PATCH"))
        .and(path("/v1/web/monitors/mon_1"))
        .respond_with(ok(json!({ "success": true, "data": monitor_json() })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/web/monitors/mon_1/run"))
        .respond_with(
            ResponseTemplate::new(201)
                .set_body_json(json!({ "success": true, "data": summary_json() })),
        )
        .mount(&server)
        .await;
    let mut check = summary_json();
    check["monitorId"] = json!("mon_1");
    check["changes"] = json!([{
        "url": "https://acme.com/blog/c", "targetId": "t1", "status": "new",
        "title": "Series B", "excerpt": "We raised", "judge": { "match": true, "reason": "A funding post." },
        "diff": null, "fieldChanges": [], "error": null, "detectedAt": "2026-11-20T10:00:04.000Z"
    }]);
    Mock::given(method("GET"))
        .and(path("/v1/web/monitors/mon_1/checks/chk%201"))
        .respond_with(ok(json!({ "success": true, "data": check })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/v1/web/monitors/mon_1"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&server)
        .await;
    let hf = client_for(&server).await;
    let listed = hf
        .list_monitors(MonitorPage {
            limit: Some(10),
            offset: None,
        })
        .await
        .unwrap();
    hf.update_monitor(
        "mon_1",
        &MonitorChanges {
            status: Some("paused".into()),
            ..MonitorChanges::default()
        },
    )
    .await
    .unwrap();
    let run = hf.run_monitor("mon_1").await.unwrap();
    let got = hf.get_monitor_check("mon_1", "chk 1").await.unwrap();
    hf.delete_monitor("mon_1").await.unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(run.id, "chk_1");
    assert_eq!(got.changes[0].judge.as_ref().map(|j| j.match_), Some(true));
    let patch: Value = server.received_requests().await.unwrap()[1]
        .body_json()
        .unwrap();
    assert_eq!(patch, json!({ "status": "paused" }));
}

fn company_json(domain: &str) -> Value {
    json!({
        "id": "019df869-7af5-78eb-8454-40555bdddb70", "domain": domain, "domains": [domain],
        "name": "Stripe", "legalName": "Stripe, LLC", "aliases": [], "description": null,
        "tagline": null, "industryGroup": "Financial Services", "industrySubTags": [], "naics": null,
        "headquarters": { "city": null, "region": null, "country": "US" },
        "employeeCountBucket": "5001-10000", "foundedYear": 2010, "operatingStatus": null,
        "businessModel": null, "isListed": false, "stockTicker": null, "stockExchange": null,
        "linkedinUrl": "https://www.linkedin.com/company/stripe/", "socials": [],
        "sources": { "hqCountry": { "source": "public_profile", "seenAt": "2026-11-20T06:12:00.000Z" } },
        "updatedAt": "2026-12-01T10:14:03.000Z"
    })
}

#[tokio::test]
async fn enrich_company_reads_by_domain_or_linkedin_page() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/web/companies/enrich"))
        .respond_with(ok(json!({ "success": true, "data": {
            "company": company_json("stripe.com"), "enriching": false
        } })))
        .mount(&server)
        .await;
    let hf = client_for(&server).await;
    let found = hf.enrich_company("stripe.com").await.unwrap().unwrap();
    assert_eq!(found.company.headquarters.country.as_deref(), Some("US"));
    assert!(!found.enriching);
    hf.enrich_company_by_linkedin("https://www.linkedin.com/company/stripe/")
        .await
        .unwrap();
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests[0].url.query(), Some("domain=stripe.com"));
    assert_eq!(
        requests[1].url.query(),
        Some("linkedin=https%3A%2F%2Fwww.linkedin.com%2Fcompany%2Fstripe%2F")
    );
}

#[tokio::test]
async fn a_company_that_cannot_be_found_is_none() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/web/companies/enrich"))
        .respond_with(ok(
            json!({ "success": true, "data": null, "meta": { "requestId": "req_1" } }),
        ))
        .mount(&server)
        .await;
    let hf = client_for(&server).await;
    assert!(hf.enrich_company("nobody.example").await.unwrap().is_none());
}

#[tokio::test]
async fn search_companies_posts_the_filters_and_returns_the_page() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/web/companies/search"))
        .respond_with(ok(json!({ "success": true, "data": {
            "results": [company_json("acme.de")], "nextCursor": "eyJvIjoxfQ",
            "total": 184, "totalIsLowerBound": false
        } })))
        .mount(&server)
        .await;
    let hf = client_for(&server).await;
    let options = CompanySearchOptions {
        query: Some("payroll".to_string()),
        countries: Some(vec!["DE".to_string()]),
        include_total: Some(true),
        ..Default::default()
    };
    let page = hf.search_companies(Some(options)).await.unwrap();
    assert_eq!(page.results[0].domain, "acme.de");
    assert_eq!(page.next_cursor.as_deref(), Some("eyJvIjoxfQ"));
    assert_eq!(page.total, Some(184.0));
    let requests = server.received_requests().await.unwrap();
    let body: Value = requests[0].body_json().unwrap();
    assert_eq!(
        body,
        json!({ "query": "payroll", "countries": ["DE"], "includeTotal": true })
    );
}

#[tokio::test]
async fn resolve_company_sends_the_name_with_its_hints() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/web/companies/resolve"))
        .respond_with(ok(json!({ "success": true, "data": { "candidates": [
            { "company": company_json("stripe.com"), "score": 0.9, "matchedOn": ["name", "country"] }
        ] } })))
        .mount(&server)
        .await;
    let hf = client_for(&server).await;
    let hints = CompanyResolveHints {
        country: Some("US".to_string()),
        ..Default::default()
    };
    let candidates = hf.resolve_company("Stripe", Some(hints)).await.unwrap();
    assert_eq!(candidates[0].company.domain, "stripe.com");
    assert_eq!(candidates[0].matched_on, vec!["name", "country"]);
    let requests = server.received_requests().await.unwrap();
    let body: Value = requests[0].body_json().unwrap();
    assert_eq!(body, json!({ "name": "Stripe", "country": "US" }));
}

fn investor_json(id: &str, kind: &str) -> Value {
    json!({
        "id": id, "kind": kind, "name": "Acme Ventures", "aliases": [], "type": "vc",
        "domain": "acme.vc", "description": null,
        "headquarters": { "city": null, "region": null, "country": "IN" },
        "foundedYear": 2012, "linkedinUrl": null,
        "portfolio": { "companies": 214, "stages": ["seed", "series-a"],
            "firstInvestedAt": "2013-04-02T00:00:00.000Z", "lastInvestedAt": "2026-11-28T00:00:00.000Z" },
        "updatedAt": "2026-12-04T15:23:39.552Z"
    })
}

#[tokio::test]
async fn search_investors_posts_the_filters_and_returns_the_page() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/web/investors/search"))
        .respond_with(ok(json!({ "success": true, "data": {
            "results": [investor_json("inv_1", "investor")], "nextCursor": "eyJvIjoxfQ",
            "total": 96, "totalIsLowerBound": false
        } })))
        .mount(&server)
        .await;
    let hf = client_for(&server).await;
    let options = InvestorSearchOptions {
        types: Some(vec!["vc".to_string()]),
        last_invested_after: Some("2026-01-01".to_string()),
        sort: Some("portfolioSize".to_string()),
        ..Default::default()
    };
    let page = hf.search_investors(Some(options)).await.unwrap();
    assert_eq!(page.results[0].kind, InvestorKind::Investor);
    assert_eq!(page.results[0].portfolio.companies, 214.0);
    assert_eq!(page.next_cursor.as_deref(), Some("eyJvIjoxfQ"));
    let requests = server.received_requests().await.unwrap();
    let body: Value = requests[0].body_json().unwrap();
    assert_eq!(
        body,
        json!({ "types": ["vc"], "lastInvestedAfter": "2026-01-01", "sort": "portfolioSize" })
    );
}

#[tokio::test]
async fn get_investor_reads_one_investor_and_none_for_an_unknown_id() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/web/investors/inv_1"))
        .respond_with(ok(json!({ "success": true, "data": {
            "investor": investor_json("inv_1", "company")
        } })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/web/investors/nobody"))
        .respond_with(ok(json!({ "success": true, "data": null })))
        .mount(&server)
        .await;
    let hf = client_for(&server).await;
    let found = hf.get_investor("inv_1").await.unwrap().unwrap();
    assert_eq!(found.investor.kind, InvestorKind::Company);
    assert_eq!(found.investor.portfolio.stages, vec!["seed", "series-a"]);
    assert!(hf.get_investor("nobody").await.unwrap().is_none());
}

#[tokio::test]
async fn investor_portfolio_sends_the_cursor_and_limit() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/web/investors/inv_1/portfolio"))
        .respond_with(ok(json!({ "success": true, "data": {
            "companies": [{
                "company": { "id": "org_1", "name": "Northwind", "domain": "northwind.ai" },
                "rounds": 2, "stages": ["seed", "series-a"],
                "firstInvestedAt": "2024-05-27T00:00:00.000Z", "lastInvestedAt": "2026-03-03T00:00:00.000Z"
            }],
            "nextCursor": null, "total": 1
        } })))
        .mount(&server)
        .await;
    let hf = client_for(&server).await;
    let options = InvestorPortfolioOptions {
        cursor: Some("eyJvIjoxMH0".to_string()),
        limit: Some(25),
    };
    let page = hf
        .investor_portfolio("inv_1", Some(options))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        page.companies[0].company.domain.as_deref(),
        Some("northwind.ai")
    );
    assert_eq!(page.companies[0].rounds, 2.0);
    assert!(page.next_cursor.is_none());
    hf.investor_portfolio("inv_1", None).await.unwrap();
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests[0].url.query(), Some("cursor=eyJvIjoxMH0&limit=25"));
    assert_eq!(requests[1].url.query(), None);
}
