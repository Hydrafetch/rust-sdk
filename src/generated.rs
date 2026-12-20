#![allow(clippy::redundant_closure_call)]
#![allow(clippy::needless_lifetimes)]
#![allow(clippy::match_single_binding)]
#![allow(clippy::clone_on_copy)]

#[doc = "`BatchAcceptedDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct BatchAcceptedDto {
    #[doc = "Poll this batch id for progress and results."]
    #[serde(rename = "batchId")]
    pub batch_id: ::std::string::String,
    #[doc = "Entries that were not valid http(s) URLs and were skipped. Absent when every URL was valid."]
    #[serde(
        rename = "invalidUrls",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub invalid_urls: ::std::vec::Vec<::std::string::String>,
    pub meta: WebResponseMeta,
    #[doc = "The job has been accepted."]
    pub status: BatchAcceptedDtoStatus,
}
#[doc = "The job has been accepted."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum BatchAcceptedDtoStatus {
    #[serde(rename = "queued")]
    Queued,
}
impl ::std::fmt::Display for BatchAcceptedDtoStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Queued => f.write_str("queued"),
        }
    }
}
impl ::std::str::FromStr for BatchAcceptedDtoStatus {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "queued" => Ok(Self::Queued),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for BatchAcceptedDtoStatus {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for BatchAcceptedDtoStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`BatchRequestDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct BatchRequestDto {
    #[doc = "How to scrape each URL. Same options as a single scrape."]
    #[serde(
        rename = "scrapeOptions",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub scrape_options: ::std::option::Option<ScrapeOptionsDto>,
    #[doc = "The explicit list of URLs to scrape, each http(s). Malformed entries are skipped and returned in invalidUrls; the batch is refused only when none is valid."]
    pub urls: ::std::vec::Vec<::std::string::String>,
    #[doc = "Register a callback to be notified as the batch progresses instead of polling."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub webhook: ::std::option::Option<WebhookDto>,
}
#[doc = "`BrandAddressDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct BrandAddressDto {
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub city: ::std::option::Option<::std::string::String>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub country: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "postalCode",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub postal_code: ::std::option::Option<::std::string::String>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub region: ::std::option::Option<::std::string::String>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub street: ::std::option::Option<::std::string::String>,
}
#[doc = "`BrandAssetDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct BrandAssetDto {
    #[doc = "Tiny placeholder hash, so a client can render something before the image lands."]
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub blurhash: ::std::option::Option<::std::string::String>,
    #[doc = "The colours in the asset itself. A logo's own palette is the brand's, by definition."]
    pub colors: ::std::vec::Vec<BrandColorDto>,
    pub format: ::std::string::String,
    #[doc = "What kind of mark this is."]
    pub kind: BrandAssetDtoKind,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub resolution: ::std::option::Option<BrandResolutionDto>,
    #[doc = "Public and immutable, so it can be embedded anywhere."]
    pub url: ::std::string::String,
    #[doc = "Which background the asset is legible on. `mono` is a single-colour mark that works on both."]
    pub variant: BrandAssetDtoVariant,
}
#[doc = "What kind of mark this is."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum BrandAssetDtoKind {
    #[serde(rename = "wordmark")]
    Wordmark,
    #[serde(rename = "symbol")]
    Symbol,
    #[serde(rename = "favicon")]
    Favicon,
    #[serde(rename = "backdrop")]
    Backdrop,
}
impl ::std::fmt::Display for BrandAssetDtoKind {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Wordmark => f.write_str("wordmark"),
            Self::Symbol => f.write_str("symbol"),
            Self::Favicon => f.write_str("favicon"),
            Self::Backdrop => f.write_str("backdrop"),
        }
    }
}
impl ::std::str::FromStr for BrandAssetDtoKind {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "wordmark" => Ok(Self::Wordmark),
            "symbol" => Ok(Self::Symbol),
            "favicon" => Ok(Self::Favicon),
            "backdrop" => Ok(Self::Backdrop),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for BrandAssetDtoKind {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for BrandAssetDtoKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "Which background the asset is legible on. `mono` is a single-colour mark that works on both."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum BrandAssetDtoVariant {
    #[serde(rename = "light")]
    Light,
    #[serde(rename = "dark")]
    Dark,
    #[serde(rename = "mono")]
    Mono,
}
impl ::std::fmt::Display for BrandAssetDtoVariant {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Light => f.write_str("light"),
            Self::Dark => f.write_str("dark"),
            Self::Mono => f.write_str("mono"),
        }
    }
}
impl ::std::str::FromStr for BrandAssetDtoVariant {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "light" => Ok(Self::Light),
            "dark" => Ok(Self::Dark),
            "mono" => Ok(Self::Mono),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for BrandAssetDtoVariant {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for BrandAssetDtoVariant {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`BrandBatchDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct BrandBatchDto {
    #[doc = "The domains to resolve, up to 50 in one request."]
    pub domains: ::std::vec::Vec<::std::string::String>,
}
#[doc = "`BrandBatchResponseDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct BrandBatchResponseDto {
    #[doc = "One entry per requested domain, in the order you sent them. Null where unresolved."]
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub data: ::std::option::Option<::std::vec::Vec<WebBrandDataDto>>,
    pub meta: WebResponseMeta,
}
#[doc = "`BrandColorDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct BrandColorDto {
    pub hex: ::std::string::String,
    #[doc = "Nearest CSS colour name, so a swatch reads as something and not only as six digits."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub role: ::std::option::Option<BrandColorDtoRole>,
    #[doc = "How much the site itself uses it — the ranking that makes this the brand's colour."]
    pub weight: f64,
}
#[doc = "`BrandColorDtoRole`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum BrandColorDtoRole {
    #[serde(rename = "primary")]
    Primary,
    #[serde(rename = "accent")]
    Accent,
    #[serde(rename = "background")]
    Background,
    #[serde(rename = "text")]
    Text,
}
impl ::std::fmt::Display for BrandColorDtoRole {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Primary => f.write_str("primary"),
            Self::Accent => f.write_str("accent"),
            Self::Background => f.write_str("background"),
            Self::Text => f.write_str("text"),
        }
    }
}
impl ::std::str::FromStr for BrandColorDtoRole {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "primary" => Ok(Self::Primary),
            "accent" => Ok(Self::Accent),
            "background" => Ok(Self::Background),
            "text" => Ok(Self::Text),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for BrandColorDtoRole {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for BrandColorDtoRole {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`BrandFieldProvenanceDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct BrandFieldProvenanceDto {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub confidence: ::std::option::Option<f64>,
    #[doc = "`declared` the site said it in its own markup. `harvested` we processed an asset or read its CSS. `inferred` we worked it out rather than read it, such as a name taken from the domain. `external` an enrichment source rather than the site."]
    pub source: BrandFieldProvenanceDtoSource,
}
#[doc = "`declared` the site said it in its own markup. `harvested` we processed an asset or read its CSS. `inferred` we worked it out rather than read it, such as a name taken from the domain. `external` an enrichment source rather than the site."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum BrandFieldProvenanceDtoSource {
    #[serde(rename = "declared")]
    Declared,
    #[serde(rename = "harvested")]
    Harvested,
    #[serde(rename = "inferred")]
    Inferred,
    #[serde(rename = "external")]
    External,
}
impl ::std::fmt::Display for BrandFieldProvenanceDtoSource {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Declared => f.write_str("declared"),
            Self::Harvested => f.write_str("harvested"),
            Self::Inferred => f.write_str("inferred"),
            Self::External => f.write_str("external"),
        }
    }
}
impl ::std::str::FromStr for BrandFieldProvenanceDtoSource {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "declared" => Ok(Self::Declared),
            "harvested" => Ok(Self::Harvested),
            "inferred" => Ok(Self::Inferred),
            "external" => Ok(Self::External),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for BrandFieldProvenanceDtoSource {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for BrandFieldProvenanceDtoSource {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`BrandFontDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct BrandFontDto {
    pub family: ::std::string::String,
    #[doc = "Absent when the page does not say which the face is."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub role: ::std::option::Option<BrandFontDtoRole>,
    #[doc = "How much of the site's type this face sets, 1 for the most-used one."]
    pub weight: f64,
}
#[doc = "Absent when the page does not say which the face is."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum BrandFontDtoRole {
    #[serde(rename = "heading")]
    Heading,
    #[serde(rename = "body")]
    Body,
}
impl ::std::fmt::Display for BrandFontDtoRole {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Heading => f.write_str("heading"),
            Self::Body => f.write_str("body"),
        }
    }
}
impl ::std::str::FromStr for BrandFontDtoRole {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "heading" => Ok(Self::Heading),
            "body" => Ok(Self::Body),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for BrandFontDtoRole {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for BrandFontDtoRole {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`BrandLinksDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct BrandLinksDto {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub blog: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub careers: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub contact: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub docs: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub pricing: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub privacy: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub terms: ::std::option::Option<::std::string::String>,
}
#[doc = "`BrandLogoResponseDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct BrandLogoResponseDto {
    #[doc = "Null when we hold no mark for the domain. A domain with no logo is free."]
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub data: ::std::option::Option<LogoDescriptionDto>,
    pub meta: WebResponseMeta,
}
#[doc = "`BrandNaicsDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct BrandNaicsDto {
    pub code: ::std::string::String,
    #[doc = "How much evidence the classification found, not a model's self-report."]
    pub confidence: f64,
    #[doc = "How specific the answer is. `industry_group` is the 4-digit level, `national_industry` the 6-digit one."]
    pub level: BrandNaicsDtoLevel,
    pub sector: BrandNaicsSectorDto,
    pub title: ::std::string::String,
}
#[doc = "How specific the answer is. `industry_group` is the 4-digit level, `national_industry` the 6-digit one."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum BrandNaicsDtoLevel {
    #[serde(rename = "sector")]
    Sector,
    #[serde(rename = "industry_group")]
    IndustryGroup,
    #[serde(rename = "national_industry")]
    NationalIndustry,
}
impl ::std::fmt::Display for BrandNaicsDtoLevel {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Sector => f.write_str("sector"),
            Self::IndustryGroup => f.write_str("industry_group"),
            Self::NationalIndustry => f.write_str("national_industry"),
        }
    }
}
impl ::std::str::FromStr for BrandNaicsDtoLevel {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "sector" => Ok(Self::Sector),
            "industry_group" => Ok(Self::IndustryGroup),
            "national_industry" => Ok(Self::NationalIndustry),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for BrandNaicsDtoLevel {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for BrandNaicsDtoLevel {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`BrandNaicsSectorDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct BrandNaicsSectorDto {
    pub code: ::std::string::String,
    pub title: ::std::string::String,
}
#[doc = "`BrandResolutionDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct BrandResolutionDto {
    #[doc = "Width over height — what a caller reserves layout space with."]
    #[serde(rename = "aspectRatio")]
    pub aspect_ratio: f64,
    pub height: i64,
    pub width: i64,
}
#[doc = "`BrandResponseDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct BrandResponseDto {
    #[doc = "Null when the domain could not be resolved at all. Unresolved domains are free."]
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub data: ::std::option::Option<WebBrandDataDto>,
    pub meta: WebResponseMeta,
}
#[doc = "`BrandSearchResponseDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct BrandSearchResponseDto {
    pub data: WebBrandSearchDataDto,
    pub meta: WebResponseMeta,
}
#[doc = "`BrandSearchResultDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct BrandSearchResultDto {
    #[doc = "The brand's primary colour."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub color: ::std::option::Option<::std::string::String>,
    pub domain: ::std::string::String,
    #[doc = "The primary logo, so a picker can render a recognisable row."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub logo: ::std::option::Option<::std::string::String>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub name: ::std::option::Option<::std::string::String>,
}
#[doc = "`BrandSocialDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct BrandSocialDto {
    #[doc = "The account name, without the `@`."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub handle: ::std::option::Option<::std::string::String>,
    pub platform: ::std::string::String,
    pub url: ::std::string::String,
}
#[doc = "`CallAcceptedDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct CallAcceptedDto {
    #[serde(rename = "jobId")]
    pub job_id: ::std::string::String,
    pub meta: WebResponseMeta,
    #[doc = "Poll this path until the status is completed or failed."]
    pub poll: ::std::string::String,
    pub status: CallAcceptedDtoStatus,
}
#[doc = "`CallAcceptedDtoStatus`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum CallAcceptedDtoStatus {
    #[serde(rename = "running")]
    Running,
}
impl ::std::fmt::Display for CallAcceptedDtoStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Running => f.write_str("running"),
        }
    }
}
impl ::std::str::FromStr for CallAcceptedDtoStatus {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "running" => Ok(Self::Running),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for CallAcceptedDtoStatus {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for CallAcceptedDtoStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`CallJobErrorDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct CallJobErrorDto {
    pub code: ::std::string::String,
    #[serde(default, skip_serializing_if = "::serde_json::Map::is_empty")]
    pub details: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    pub message: ::std::string::String,
    #[doc = "The HTTP status the call would have answered with."]
    pub status: f64,
}
#[doc = "`CallJobStateDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct CallJobStateDto {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<CallJobErrorDto>,
    #[serde(rename = "jobId")]
    pub job_id: ::std::string::String,
    pub meta: WebResponseMeta,
    #[doc = "When completed: exactly the body the call returns when it answers in time."]
    #[serde(default, skip_serializing_if = "::serde_json::Map::is_empty")]
    pub result: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    pub status: CallJobStateDtoStatus,
}
#[doc = "`CallJobStateDtoStatus`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum CallJobStateDtoStatus {
    #[serde(rename = "running")]
    Running,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "failed")]
    Failed,
}
impl ::std::fmt::Display for CallJobStateDtoStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Running => f.write_str("running"),
            Self::Completed => f.write_str("completed"),
            Self::Failed => f.write_str("failed"),
        }
    }
}
impl ::std::str::FromStr for CallJobStateDtoStatus {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "running" => Ok(Self::Running),
            "completed" => Ok(Self::Completed),
            "failed" => Ok(Self::Failed),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for CallJobStateDtoStatus {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for CallJobStateDtoStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`CompanyCandidateDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct CompanyCandidateDto {
    pub company: CompanyDto,
    #[doc = "What matched: domain, linkedin, name, alias, partial_name, country."]
    #[serde(rename = "matchedOn")]
    pub matched_on: ::std::vec::Vec<::std::string::String>,
    #[doc = "How sure we are, 0 to 1."]
    pub score: f64,
}
#[doc = "`CompanyDataDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct CompanyDataDto {
    pub company: CompanyDto,
    #[doc = "True when we had never seen the company: we read its site for this answer and are still gathering the rest. Ask again later for a fuller record."]
    pub enriching: bool,
}
#[doc = "`CompanyDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct CompanyDto {
    #[doc = "Other names they go by."]
    pub aliases: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "businessModel",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub business_model: ::std::option::Option<::std::string::String>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub description: ::std::option::Option<::std::string::String>,
    #[doc = "The main domain."]
    pub domain: ::std::string::String,
    #[doc = "Every domain we know is theirs, main domain first."]
    pub domains: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "employeeCountBucket",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub employee_count_bucket: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "foundedYear",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub founded_year: ::std::option::Option<f64>,
    pub headquarters: CompanyHeadquartersDto,
    #[doc = "Stable id for this company."]
    pub id: ::std::string::String,
    #[doc = "The LinkedIn industry label."]
    #[serde(
        rename = "industryGroup",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub industry_group: ::std::option::Option<::std::string::String>,
    #[serde(rename = "industrySubTags")]
    pub industry_sub_tags: ::std::vec::Vec<::std::string::String>,
    #[serde(
        rename = "isListed",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub is_listed: ::std::option::Option<bool>,
    #[serde(
        rename = "legalName",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub legal_name: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "linkedinUrl",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub linkedin_url: ::std::option::Option<::std::string::String>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub naics: ::std::option::Option<BrandNaicsDto>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "operatingStatus",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub operating_status: ::std::option::Option<::std::string::String>,
    pub socials: ::std::vec::Vec<BrandSocialDto>,
    #[doc = "Where each field came from and when it was last seen there, keyed by field name."]
    pub sources: ::std::collections::HashMap<::std::string::String, CompanyFieldSourceDto>,
    #[serde(
        rename = "stockExchange",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub stock_exchange: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "stockTicker",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub stock_ticker: ::std::option::Option<::std::string::String>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub tagline: ::std::option::Option<::std::string::String>,
    #[doc = "When this record last changed."]
    #[serde(rename = "updatedAt")]
    pub updated_at: ::std::string::String,
}
#[doc = "`CompanyFieldSourceDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct CompanyFieldSourceDto {
    #[doc = "When the value was last seen at that source."]
    #[serde(rename = "seenAt")]
    pub seen_at: ::std::string::String,
    #[doc = "`company_website` the company says it on its own site. `public_profile` a public company profile. `public_filing` a public registry filing. `open_data` an open knowledge base. `web_mentions` independent pages that agree on it. `estimate` we worked it out rather than read it. `reviewed` a person checked it. `earlier_record` a record we held before this one."]
    pub source: CompanyFieldSourceDtoSource,
}
#[doc = "`company_website` the company says it on its own site. `public_profile` a public company profile. `public_filing` a public registry filing. `open_data` an open knowledge base. `web_mentions` independent pages that agree on it. `estimate` we worked it out rather than read it. `reviewed` a person checked it. `earlier_record` a record we held before this one."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum CompanyFieldSourceDtoSource {
    #[serde(rename = "company_website")]
    CompanyWebsite,
    #[serde(rename = "estimate")]
    Estimate,
    #[serde(rename = "reviewed")]
    Reviewed,
    #[serde(rename = "public_profile")]
    PublicProfile,
    #[serde(rename = "public_filing")]
    PublicFiling,
    #[serde(rename = "open_data")]
    OpenData,
    #[serde(rename = "web_mentions")]
    WebMentions,
    #[serde(rename = "earlier_record")]
    EarlierRecord,
}
impl ::std::fmt::Display for CompanyFieldSourceDtoSource {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::CompanyWebsite => f.write_str("company_website"),
            Self::Estimate => f.write_str("estimate"),
            Self::Reviewed => f.write_str("reviewed"),
            Self::PublicProfile => f.write_str("public_profile"),
            Self::PublicFiling => f.write_str("public_filing"),
            Self::OpenData => f.write_str("open_data"),
            Self::WebMentions => f.write_str("web_mentions"),
            Self::EarlierRecord => f.write_str("earlier_record"),
        }
    }
}
impl ::std::str::FromStr for CompanyFieldSourceDtoSource {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "company_website" => Ok(Self::CompanyWebsite),
            "estimate" => Ok(Self::Estimate),
            "reviewed" => Ok(Self::Reviewed),
            "public_profile" => Ok(Self::PublicProfile),
            "public_filing" => Ok(Self::PublicFiling),
            "open_data" => Ok(Self::OpenData),
            "web_mentions" => Ok(Self::WebMentions),
            "earlier_record" => Ok(Self::EarlierRecord),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for CompanyFieldSourceDtoSource {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for CompanyFieldSourceDtoSource {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`CompanyHeadquartersDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct CompanyHeadquartersDto {
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub city: ::std::option::Option<::std::string::String>,
    #[doc = "Two-letter ISO 3166 code."]
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub country: ::std::option::Option<::std::string::String>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub region: ::std::option::Option<::std::string::String>,
}
#[doc = "`CompanyResolveDataDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct CompanyResolveDataDto {
    #[doc = "Best first. Empty when nothing matched."]
    pub candidates: ::std::vec::Vec<CompanyCandidateDto>,
}
#[doc = "`CompanyResolveRequestDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct CompanyResolveRequestDto {
    #[doc = "The headquarters country you expect, as a two-letter ISO 3166 code."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub country: ::std::option::Option<::std::string::String>,
    #[doc = "A domain you believe is theirs. A match ranks first."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub domain: ::std::option::Option<::std::string::String>,
    #[doc = "A LinkedIn page you believe is theirs. A match ranks first."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub linkedin: ::std::option::Option<::std::string::String>,
    #[doc = "The company name as you have it."]
    pub name: CompanyResolveRequestDtoName,
}
#[doc = "The company name as you have it."]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct CompanyResolveRequestDtoName(::std::string::String);
impl ::std::ops::Deref for CompanyResolveRequestDtoName {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<CompanyResolveRequestDtoName> for ::std::string::String {
    fn from(value: CompanyResolveRequestDtoName) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for CompanyResolveRequestDtoName {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() > 200usize {
            return Err("longer than 200 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for CompanyResolveRequestDtoName {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for CompanyResolveRequestDtoName {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for CompanyResolveRequestDtoName {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "`CompanyResolveResponseDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct CompanyResolveResponseDto {
    pub data: CompanyResolveDataDto,
    pub meta: WebResponseMeta,
}
#[doc = "`CompanyResponseDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct CompanyResponseDto {
    #[doc = "Null when we could not find the company. A miss is free."]
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub data: ::std::option::Option<CompanyDataDto>,
    pub meta: WebResponseMeta,
}
#[doc = "`CompanySearchDataDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct CompanySearchDataDto {
    #[doc = "Pass this as cursor for the next page. Null on the last page."]
    #[serde(
        rename = "nextCursor",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub next_cursor: ::std::option::Option<::std::string::String>,
    pub results: ::std::vec::Vec<CompanyDto>,
    #[doc = "Matches across all pages, when asked for."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub total: ::std::option::Option<f64>,
    #[doc = "True when there are at least this many matches but we stopped counting."]
    #[serde(
        rename = "totalIsLowerBound",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub total_is_lower_bound: ::std::option::Option<bool>,
}
#[doc = "`CompanySearchRequestDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct CompanySearchRequestDto {
    #[doc = "Headquarters countries as two-letter ISO 3166 codes (any of them). `unknown` matches companies with no country on file."]
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub countries: ::std::vec::Vec<::std::string::String>,
    #[doc = "The nextCursor from the previous page. Send the same filters with it."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cursor: ::std::option::Option<::std::string::String>,
    #[doc = "Only the company at this domain, matching its main domain or any domain it has used."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub domain: ::std::option::Option<::std::string::String>,
    #[doc = "Employee count buckets (any of them). `unknown` matches companies with no headcount on file."]
    #[serde(
        rename = "employeeCountBuckets",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub employee_count_buckets: ::std::vec::Vec<CompanySearchRequestDtoEmployeeCountBucketsItem>,
    #[doc = "Founded in or before this year."]
    #[serde(
        rename = "foundedYearMax",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub founded_year_max: ::std::option::Option<i64>,
    #[doc = "Founded in or after this year."]
    #[serde(
        rename = "foundedYearMin",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub founded_year_min: ::std::option::Option<i64>,
    #[doc = "Also return the number of companies that match across all pages. Free. Above 10,000 it is reported as 10,000 with totalIsLowerBound set."]
    #[serde(
        rename = "includeTotal",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub include_total: ::std::option::Option<bool>,
    #[doc = "Industry groups (any of them), as the LinkedIn industry labels, matched without regard to case. `unknown` matches companies with no industry on file."]
    #[serde(
        rename = "industryGroups",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub industry_groups: ::std::vec::Vec<::std::string::String>,
    #[doc = "Companies per page. Each company returned costs 1 credit."]
    #[serde(default = "defaults::default_nzu64::<::std::num::NonZeroU64, 20>")]
    pub limit: ::std::num::NonZeroU64,
    #[doc = "A NAICS 2022 code. Matches the code and everything beneath it, so `51` also returns 5132. The sector ranges `31-33`, `44-45` and `48-49` work too. `unknown` matches companies with no code."]
    #[serde(
        rename = "naicsCode",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub naics_code: ::std::option::Option<::std::string::String>,
    #[doc = "Words to find in the company name, other names, domain or description."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub query: ::std::option::Option<CompanySearchRequestDtoQuery>,
    #[doc = "Only companies whose record changed on or after this date. With no query, results come oldest change first, which is the order to page the whole index in."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub since: ::std::option::Option<::std::string::String>,
}
impl ::std::default::Default for CompanySearchRequestDto {
    fn default() -> Self {
        Self {
            countries: Default::default(),
            cursor: Default::default(),
            domain: Default::default(),
            employee_count_buckets: Default::default(),
            founded_year_max: Default::default(),
            founded_year_min: Default::default(),
            include_total: Default::default(),
            industry_groups: Default::default(),
            limit: defaults::default_nzu64::<::std::num::NonZeroU64, 20>(),
            naics_code: Default::default(),
            query: Default::default(),
            since: Default::default(),
        }
    }
}
#[doc = "`CompanySearchRequestDtoEmployeeCountBucketsItem`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum CompanySearchRequestDtoEmployeeCountBucketsItem {
    #[serde(rename = "1-10")]
    X110,
    #[serde(rename = "11-50")]
    X1150,
    #[serde(rename = "51-200")]
    X51200,
    #[serde(rename = "201-500")]
    X201500,
    #[serde(rename = "501-1000")]
    X5011000,
    #[serde(rename = "1001-5000")]
    X10015000,
    #[serde(rename = "5001-10000")]
    X500110000,
    #[serde(rename = "10001+")]
    X10001,
    #[serde(rename = "unknown")]
    Unknown,
}
impl ::std::fmt::Display for CompanySearchRequestDtoEmployeeCountBucketsItem {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::X110 => f.write_str("1-10"),
            Self::X1150 => f.write_str("11-50"),
            Self::X51200 => f.write_str("51-200"),
            Self::X201500 => f.write_str("201-500"),
            Self::X5011000 => f.write_str("501-1000"),
            Self::X10015000 => f.write_str("1001-5000"),
            Self::X500110000 => f.write_str("5001-10000"),
            Self::X10001 => f.write_str("10001+"),
            Self::Unknown => f.write_str("unknown"),
        }
    }
}
impl ::std::str::FromStr for CompanySearchRequestDtoEmployeeCountBucketsItem {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "1-10" => Ok(Self::X110),
            "11-50" => Ok(Self::X1150),
            "51-200" => Ok(Self::X51200),
            "201-500" => Ok(Self::X201500),
            "501-1000" => Ok(Self::X5011000),
            "1001-5000" => Ok(Self::X10015000),
            "5001-10000" => Ok(Self::X500110000),
            "10001+" => Ok(Self::X10001),
            "unknown" => Ok(Self::Unknown),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for CompanySearchRequestDtoEmployeeCountBucketsItem {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String>
    for CompanySearchRequestDtoEmployeeCountBucketsItem
{
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "Words to find in the company name, other names, domain or description."]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct CompanySearchRequestDtoQuery(::std::string::String);
impl ::std::ops::Deref for CompanySearchRequestDtoQuery {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<CompanySearchRequestDtoQuery> for ::std::string::String {
    fn from(value: CompanySearchRequestDtoQuery) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for CompanySearchRequestDtoQuery {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() > 200usize {
            return Err("longer than 200 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for CompanySearchRequestDtoQuery {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for CompanySearchRequestDtoQuery {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for CompanySearchRequestDtoQuery {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "`CompanySearchResponseDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct CompanySearchResponseDto {
    pub data: CompanySearchDataDto,
    pub meta: WebResponseMeta,
}
#[doc = "`CrawlAcceptedDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct CrawlAcceptedDto {
    #[doc = "Poll this crawl id for progress and results."]
    #[serde(rename = "crawlId")]
    pub crawl_id: ::std::string::String,
    pub meta: WebResponseMeta,
    #[doc = "The job has been accepted."]
    pub status: CrawlAcceptedDtoStatus,
}
#[doc = "The job has been accepted."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum CrawlAcceptedDtoStatus {
    #[serde(rename = "queued")]
    Queued,
}
impl ::std::fmt::Display for CrawlAcceptedDtoStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Queued => f.write_str("queued"),
        }
    }
}
impl ::std::str::FromStr for CrawlAcceptedDtoStatus {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "queued" => Ok(Self::Queued),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for CrawlAcceptedDtoStatus {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for CrawlAcceptedDtoStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`CrawlPageResultDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct CrawlPageResultDto {
    #[doc = "The scraped page, once completed."]
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub data: ::std::option::Option<WebScrapeDataDto>,
    #[doc = "How many links deep this page was from the start."]
    pub depth: i64,
    #[doc = "How this URL entered the job. `requested` is a URL you gave us, meaning the crawl seed or a batch entry. `sitemap` came from the site's sitemap, `link` from following a link on a page we had already fetched."]
    #[serde(rename = "discoveredVia")]
    pub discovered_via: CrawlPageResultDtoDiscoveredVia,
    #[doc = "Human-readable failure message. Set when this page failed."]
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub error: ::std::option::Option<::std::string::String>,
    #[doc = "Stable machine-readable failure code. Set when this page failed."]
    #[serde(
        rename = "errorCode",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub error_code: ::std::option::Option<::std::string::String>,
    #[doc = "For a batch, the URL exactly as you sent it, present only when it differed from `url` after normalisation (a trailing slash or #fragment). A batch always returns one entry per URL you submitted, in order, including duplicates — so you can match results back to your input list positionally."]
    #[serde(
        rename = "requestedUrl",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub requested_url: ::std::option::Option<::std::string::String>,
    #[doc = "When failed: true if it gave up after real retries (transient — safe to re-submit), false if a terminal failure."]
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub retryable: ::std::option::Option<bool>,
    #[doc = "State of this page."]
    pub status: CrawlPageResultDtoStatus,
    #[doc = "The page URL."]
    pub url: ::std::string::String,
}
#[doc = "How this URL entered the job. `requested` is a URL you gave us, meaning the crawl seed or a batch entry. `sitemap` came from the site's sitemap, `link` from following a link on a page we had already fetched."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum CrawlPageResultDtoDiscoveredVia {
    #[serde(rename = "requested")]
    Requested,
    #[serde(rename = "sitemap")]
    Sitemap,
    #[serde(rename = "link")]
    Link,
}
impl ::std::fmt::Display for CrawlPageResultDtoDiscoveredVia {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Requested => f.write_str("requested"),
            Self::Sitemap => f.write_str("sitemap"),
            Self::Link => f.write_str("link"),
        }
    }
}
impl ::std::str::FromStr for CrawlPageResultDtoDiscoveredVia {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "requested" => Ok(Self::Requested),
            "sitemap" => Ok(Self::Sitemap),
            "link" => Ok(Self::Link),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for CrawlPageResultDtoDiscoveredVia {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for CrawlPageResultDtoDiscoveredVia {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "State of this page."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum CrawlPageResultDtoStatus {
    #[serde(rename = "queued")]
    Queued,
    #[serde(rename = "running")]
    Running,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "failed")]
    Failed,
}
impl ::std::fmt::Display for CrawlPageResultDtoStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Queued => f.write_str("queued"),
            Self::Running => f.write_str("running"),
            Self::Completed => f.write_str("completed"),
            Self::Failed => f.write_str("failed"),
        }
    }
}
impl ::std::str::FromStr for CrawlPageResultDtoStatus {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "queued" => Ok(Self::Queued),
            "running" => Ok(Self::Running),
            "completed" => Ok(Self::Completed),
            "failed" => Ok(Self::Failed),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for CrawlPageResultDtoStatus {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for CrawlPageResultDtoStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`CrawlRequestDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct CrawlRequestDto {
    #[doc = "Also follow links that lead off the starting site. Default off."]
    #[serde(
        rename = "allowExternalLinks",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub allow_external_links: ::std::option::Option<bool>,
    #[doc = "Also follow links into subdomains of the starting site. Default off."]
    #[serde(
        rename = "allowSubdomains",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub allow_subdomains: ::std::option::Option<bool>,
    #[doc = "Crawl the whole site instead of only the section the starting URL is in. A crawl of /docs stays under /docs unless this is on or includePaths is set. Default off."]
    #[serde(
        rename = "crawlEntireDomain",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub crawl_entire_domain: ::std::option::Option<bool>,
    #[doc = "Skip URLs whose path matches any of these patterns."]
    #[serde(
        rename = "excludePaths",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub exclude_paths: ::std::vec::Vec<::std::string::String>,
    #[doc = "Treat URLs that differ only by query string as the same page. Default off."]
    #[serde(
        rename = "ignoreQueryParameters",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub ignore_query_parameters: ::std::option::Option<bool>,
    #[doc = "Only follow URLs whose path matches every one of these patterns."]
    #[serde(
        rename = "includePaths",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub include_paths: ::std::vec::Vec<::std::string::String>,
    #[doc = "Maximum number of pages to scrape."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub limit: ::std::option::Option<::std::num::NonZeroU64>,
    #[doc = "How many links deep from the starting page to follow."]
    #[serde(
        rename = "maxDepth",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub max_depth: ::std::option::Option<i64>,
    #[doc = "How to scrape each page. Same options as a single scrape."]
    #[serde(
        rename = "scrapeOptions",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub scrape_options: ::std::option::Option<ScrapeOptionsDto>,
    #[doc = "Whether to seed discovery from the site's published page list. Default includes it."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub sitemap: ::std::option::Option<CrawlRequestDtoSitemap>,
    #[doc = "The site to start from. Must be http(s)."]
    pub url: ::std::string::String,
    #[doc = "Register a callback to be notified as the crawl progresses instead of polling."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub webhook: ::std::option::Option<WebhookDto>,
}
#[doc = "Whether to seed discovery from the site's published page list. Default includes it."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum CrawlRequestDtoSitemap {
    #[serde(rename = "skip")]
    Skip,
    #[serde(rename = "include")]
    Include,
}
impl ::std::fmt::Display for CrawlRequestDtoSitemap {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Skip => f.write_str("skip"),
            Self::Include => f.write_str("include"),
        }
    }
}
impl ::std::str::FromStr for CrawlRequestDtoSitemap {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "skip" => Ok(Self::Skip),
            "include" => Ok(Self::Include),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for CrawlRequestDtoSitemap {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for CrawlRequestDtoSitemap {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`CrawlStatusEnvelopeDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct CrawlStatusEnvelopeDto {
    pub data: CrawlStatusPageDto,
    pub meta: WebResponseMeta,
}
#[doc = "`CrawlStatusPageDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct CrawlStatusPageDto {
    #[doc = "Pages scraped so far."]
    pub completed: i64,
    #[doc = "Credits consumed so far. One per scraped page."]
    #[serde(rename = "creditsUsed")]
    pub credits_used: i64,
    #[doc = "Pages that failed."]
    pub failed: i64,
    #[doc = "The crawl or batch id."]
    pub id: ::std::string::String,
    #[doc = "Which kind of job this is."]
    pub kind: CrawlStatusPageDtoKind,
    #[doc = "Pass this as offset to read the next pages; null once every page has been returned."]
    #[serde(
        rename = "nextOffset",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub next_offset: ::std::option::Option<i64>,
    #[doc = "Position of the first page in this response."]
    pub offset: i64,
    #[doc = "Per-page status and results."]
    pub pages: ::std::vec::Vec<CrawlPageResultDto>,
    #[doc = "The starting URL, for a crawl."]
    #[serde(
        rename = "seedUrl",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub seed_url: ::std::option::Option<::std::string::String>,
    #[doc = "Overall job state."]
    pub status: CrawlStatusPageDtoStatus,
    #[doc = "Total pages in this job."]
    pub total: i64,
}
#[doc = "Which kind of job this is."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum CrawlStatusPageDtoKind {
    #[serde(rename = "crawl")]
    Crawl,
    #[serde(rename = "batch")]
    Batch,
}
impl ::std::fmt::Display for CrawlStatusPageDtoKind {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Crawl => f.write_str("crawl"),
            Self::Batch => f.write_str("batch"),
        }
    }
}
impl ::std::str::FromStr for CrawlStatusPageDtoKind {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "crawl" => Ok(Self::Crawl),
            "batch" => Ok(Self::Batch),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for CrawlStatusPageDtoKind {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for CrawlStatusPageDtoKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "Overall job state."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum CrawlStatusPageDtoStatus {
    #[serde(rename = "running")]
    Running,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "cancelled")]
    Cancelled,
}
impl ::std::fmt::Display for CrawlStatusPageDtoStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Running => f.write_str("running"),
            Self::Completed => f.write_str("completed"),
            Self::Failed => f.write_str("failed"),
            Self::Cancelled => f.write_str("cancelled"),
        }
    }
}
impl ::std::str::FromStr for CrawlStatusPageDtoStatus {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "running" => Ok(Self::Running),
            "completed" => Ok(Self::Completed),
            "failed" => Ok(Self::Failed),
            "cancelled" => Ok(Self::Cancelled),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for CrawlStatusPageDtoStatus {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for CrawlStatusPageDtoStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`CreateMonitorDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct CreateMonitorDto {
    #[doc = "Send the workspace owner a daily email listing what this monitor found. Nothing is sent on a day without changes."]
    #[serde(default = "defaults::create_monitor_dto_email")]
    pub email: CreateMonitorDtoEmail,
    #[doc = "A name to tell this monitor apart from your others."]
    pub name: CreateMonitorDtoName,
    #[doc = "How many days of check history to keep."]
    #[serde(
        rename = "retentionDays",
        default = "defaults::default_nzu64::<::std::num::NonZeroU64, 30>"
    )]
    pub retention_days: ::std::num::NonZeroU64,
    #[doc = "How often the monitor checks."]
    pub schedule: MonitorScheduleDto,
    #[doc = "What to watch, up to 10 targets: pages, a whole site, or a search."]
    pub targets: ::std::vec::Vec<CreateMonitorDtoTargetsItem>,
    #[doc = "Register a callback to be notified of changes instead of polling."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub webhook: ::std::option::Option<MonitorWebhookDto>,
}
#[doc = "Send the workspace owner a daily email listing what this monitor found. Nothing is sent on a day without changes."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum CreateMonitorDtoEmail {
    #[serde(rename = "off")]
    Off,
    #[serde(rename = "daily")]
    Daily,
}
impl ::std::fmt::Display for CreateMonitorDtoEmail {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Off => f.write_str("off"),
            Self::Daily => f.write_str("daily"),
        }
    }
}
impl ::std::str::FromStr for CreateMonitorDtoEmail {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "off" => Ok(Self::Off),
            "daily" => Ok(Self::Daily),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for CreateMonitorDtoEmail {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for CreateMonitorDtoEmail {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::default::Default for CreateMonitorDtoEmail {
    fn default() -> Self {
        CreateMonitorDtoEmail::Off
    }
}
#[doc = "A name to tell this monitor apart from your others."]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct CreateMonitorDtoName(::std::string::String);
impl ::std::ops::Deref for CreateMonitorDtoName {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<CreateMonitorDtoName> for ::std::string::String {
    fn from(value: CreateMonitorDtoName) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for CreateMonitorDtoName {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() > 200usize {
            return Err("longer than 200 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for CreateMonitorDtoName {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for CreateMonitorDtoName {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for CreateMonitorDtoName {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "`CreateMonitorDtoTargetsItem`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum CreateMonitorDtoTargetsItem {
    PagesTargetDto(MonitorPagesTargetDto),
    SiteTargetDto(MonitorSiteTargetDto),
    SearchTargetDto(MonitorSearchTargetDto),
}
impl ::std::convert::From<MonitorPagesTargetDto> for CreateMonitorDtoTargetsItem {
    fn from(value: MonitorPagesTargetDto) -> Self {
        Self::PagesTargetDto(value)
    }
}
impl ::std::convert::From<MonitorSiteTargetDto> for CreateMonitorDtoTargetsItem {
    fn from(value: MonitorSiteTargetDto) -> Self {
        Self::SiteTargetDto(value)
    }
}
impl ::std::convert::From<MonitorSearchTargetDto> for CreateMonitorDtoTargetsItem {
    fn from(value: MonitorSearchTargetDto) -> Self {
        Self::SearchTargetDto(value)
    }
}
#[doc = "`ExtractItemResultDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct ExtractItemResultDto {
    #[doc = "The extracted data, shaped by your schema and/or prompt. Null when nothing matched."]
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub data: ::std::option::Option<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
    #[doc = "Set when this page could not be extracted; null on success."]
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub error: ::std::option::Option<::std::string::String>,
    #[doc = "Per-field confidence and source passage, keyed by field name. Present only when `showConfidence` is set."]
    #[serde(
        default,
        skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
    )]
    pub fields: ::std::collections::HashMap<::std::string::String, FieldProvenanceDto>,
    #[doc = "The page this result came from."]
    pub url: ::std::string::String,
}
#[doc = "`ExtractRequestDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct ExtractRequestDto {
    #[doc = "Pull in extra source pages by web-searching your prompt, to fill fields your URLs do not cover. Requires a `prompt`."]
    #[serde(
        rename = "enableWebSearch",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub enable_web_search: ::std::option::Option<bool>,
    #[doc = "Extra request headers to send when fetching each page, such as a cookie that picks the store or delivery area a site prices by."]
    #[serde(
        default,
        skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
    )]
    pub headers: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "Fetch each page as if from this country and with these preferred languages, for sites that change prices or content by region."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub location: ::std::option::Option<LocationDto>,
    #[doc = "Reuse a recent capture of each page if it is younger than this many milliseconds. Omit or 0 to always fetch fresh. Capped at 7 days."]
    #[serde(
        rename = "maxAge",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub max_age: ::std::option::Option<i64>,
    #[doc = "Merge the per-page results into one deduplicated collection — one row per entity, with its contributing source URLs — instead of a separate result per page. Default off."]
    #[serde(
        rename = "mergeEntities",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub merge_entities: ::std::option::Option<bool>,
    #[doc = "Preserve document structure (headings, lists, tables) over prose density when reading the page — good for listing and catalog pages. Default off."]
    #[serde(
        rename = "preferStructure",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub prefer_structure: ::std::option::Option<bool>,
    #[doc = "Natural-language instruction for what to extract. Use with or instead of a schema."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub prompt: ::std::option::Option<ExtractRequestDtoPrompt>,
    #[doc = "JSON Schema describing the shape you want back. Optional if `prompt` is given; when both are present the schema fixes the field names and types while the prompt guides what to pull."]
    #[serde(default, skip_serializing_if = "::serde_json::Map::is_empty")]
    pub schema: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    #[doc = "For each field, return a confidence score and the exact source passage the value was drawn from. Default off."]
    #[serde(
        rename = "showConfidence",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub show_confidence: ::std::option::Option<bool>,
    #[doc = "Return the concrete list of URLs that were actually extracted, after any wildcard and web-search expansion. Default off."]
    #[serde(
        rename = "showSources",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub show_sources: ::std::option::Option<bool>,
    #[doc = "The pages to extract from. Each must be an http(s) URL. A trailing `/*` marks a crawl scope: every page discovered under that path is extracted and merged into the result."]
    pub urls: ::std::vec::Vec<::std::string::String>,
}
#[doc = "Natural-language instruction for what to extract. Use with or instead of a schema."]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct ExtractRequestDtoPrompt(::std::string::String);
impl ::std::ops::Deref for ExtractRequestDtoPrompt {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ExtractRequestDtoPrompt> for ::std::string::String {
    fn from(value: ExtractRequestDtoPrompt) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for ExtractRequestDtoPrompt {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() > 2000usize {
            return Err("longer than 2000 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for ExtractRequestDtoPrompt {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ExtractRequestDtoPrompt {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for ExtractRequestDtoPrompt {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "`ExtractResponseDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct ExtractResponseDto {
    pub data: ExtractResultDto,
    pub meta: WebResponseMeta,
}
#[doc = "`ExtractResultDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct ExtractResultDto {
    #[doc = "The deduplicated collection, one row per entity. Present only when `mergeEntities` is set."]
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub collection: ::std::vec::Vec<MergedEntityDto>,
    #[doc = "One result per extracted page."]
    pub results: ::std::vec::Vec<ExtractItemResultDto>,
    #[doc = "The concrete URLs actually extracted, after wildcard and web-search expansion. Present only when `showSources` is set."]
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub sources: ::std::vec::Vec<::std::string::String>,
}
#[doc = "`FieldProvenanceDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct FieldProvenanceDto {
    #[doc = "How certain the value is correct given the page, from 0 to 1."]
    pub confidence: f64,
    #[doc = "The exact short passage the value was drawn from, or an empty string if none."]
    pub evidence: ::std::string::String,
}
#[doc = "`ImagesRequestDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct ImagesRequestDto {
    #[doc = "Serve from cache if a capture of this URL is younger than this many milliseconds. Omit for the default window; 0 always fetches fresh. Capped at 7 days."]
    #[serde(
        rename = "maxAge",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub max_age: ::std::option::Option<i64>,
    #[doc = "The URL to harvest images from. Must be http(s)."]
    pub url: ::std::string::String,
}
#[doc = "`ImagesResponseDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct ImagesResponseDto {
    pub data: WebImagesDataDto,
    pub meta: WebResponseMeta,
}
#[doc = "`InvestedCompanyDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct InvestedCompanyDto {
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub domain: ::std::option::Option<::std::string::String>,
    pub id: ::std::string::String,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub name: ::std::option::Option<::std::string::String>,
}
#[doc = "`InvestmentDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct InvestmentDto {
    pub company: InvestedCompanyDto,
    #[serde(
        rename = "firstInvestedAt",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub first_invested_at: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "lastInvestedAt",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub last_invested_at: ::std::option::Option<::std::string::String>,
    #[doc = "Rounds of this company the investor took part in."]
    pub rounds: f64,
    pub stages: ::std::vec::Vec<::std::string::String>,
}
#[doc = "`InvestorDataDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct InvestorDataDto {
    pub investor: InvestorDto,
}
#[doc = "`InvestorDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct InvestorDto {
    #[doc = "Other names they go by."]
    pub aliases: ::std::vec::Vec<::std::string::String>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub description: ::std::option::Option<::std::string::String>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub domain: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "foundedYear",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub founded_year: ::std::option::Option<f64>,
    pub headquarters: CompanyHeadquartersDto,
    #[doc = "Stable id for this investor."]
    pub id: ::std::string::String,
    #[doc = "investor for an investment firm or fund; company for an operating company that also invests."]
    pub kind: InvestorDtoKind,
    #[serde(
        rename = "linkedinUrl",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub linkedin_url: ::std::option::Option<::std::string::String>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub name: ::std::option::Option<::std::string::String>,
    pub portfolio: InvestorPortfolioSummaryDto,
    #[serde(
        rename = "type",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub type_: ::std::option::Option<InvestorDtoType>,
    #[doc = "When this record last changed."]
    #[serde(rename = "updatedAt")]
    pub updated_at: ::std::string::String,
}
#[doc = "investor for an investment firm or fund; company for an operating company that also invests."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum InvestorDtoKind {
    #[serde(rename = "investor")]
    Investor,
    #[serde(rename = "company")]
    Company,
}
impl ::std::fmt::Display for InvestorDtoKind {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Investor => f.write_str("investor"),
            Self::Company => f.write_str("company"),
        }
    }
}
impl ::std::str::FromStr for InvestorDtoKind {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "investor" => Ok(Self::Investor),
            "company" => Ok(Self::Company),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for InvestorDtoKind {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for InvestorDtoKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`InvestorDtoType`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum InvestorDtoType {
    #[serde(rename = "vc")]
    Vc,
    #[serde(rename = "pe")]
    Pe,
    #[serde(rename = "cvc")]
    Cvc,
    #[serde(rename = "growth")]
    Growth,
    #[serde(rename = "family_office")]
    FamilyOffice,
    #[serde(rename = "accelerator")]
    Accelerator,
    #[serde(rename = "syndicate")]
    Syndicate,
    #[serde(rename = "angel_network")]
    AngelNetwork,
    #[serde(rename = "angel")]
    Angel,
    #[serde(rename = "other")]
    Other,
}
impl ::std::fmt::Display for InvestorDtoType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Vc => f.write_str("vc"),
            Self::Pe => f.write_str("pe"),
            Self::Cvc => f.write_str("cvc"),
            Self::Growth => f.write_str("growth"),
            Self::FamilyOffice => f.write_str("family_office"),
            Self::Accelerator => f.write_str("accelerator"),
            Self::Syndicate => f.write_str("syndicate"),
            Self::AngelNetwork => f.write_str("angel_network"),
            Self::Angel => f.write_str("angel"),
            Self::Other => f.write_str("other"),
        }
    }
}
impl ::std::str::FromStr for InvestorDtoType {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "vc" => Ok(Self::Vc),
            "pe" => Ok(Self::Pe),
            "cvc" => Ok(Self::Cvc),
            "growth" => Ok(Self::Growth),
            "family_office" => Ok(Self::FamilyOffice),
            "accelerator" => Ok(Self::Accelerator),
            "syndicate" => Ok(Self::Syndicate),
            "angel_network" => Ok(Self::AngelNetwork),
            "angel" => Ok(Self::Angel),
            "other" => Ok(Self::Other),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for InvestorDtoType {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for InvestorDtoType {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`InvestorPortfolioDataDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct InvestorPortfolioDataDto {
    pub companies: ::std::vec::Vec<InvestmentDto>,
    #[doc = "Pass this as cursor for the next page. Null on the last page."]
    #[serde(
        rename = "nextCursor",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub next_cursor: ::std::option::Option<::std::string::String>,
    #[doc = "Companies in the whole portfolio."]
    pub total: f64,
}
#[doc = "`InvestorPortfolioResponseDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct InvestorPortfolioResponseDto {
    #[doc = "Null when we hold no investor with this id. A miss is free."]
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub data: ::std::option::Option<InvestorPortfolioDataDto>,
    pub meta: WebResponseMeta,
}
#[doc = "`InvestorPortfolioSummaryDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct InvestorPortfolioSummaryDto {
    #[doc = "Companies backed, across the rounds we know of."]
    pub companies: f64,
    #[doc = "Date of the earliest round we know of."]
    #[serde(
        rename = "firstInvestedAt",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub first_invested_at: ::std::option::Option<::std::string::String>,
    #[doc = "Date of the most recent round we know of."]
    #[serde(
        rename = "lastInvestedAt",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub last_invested_at: ::std::option::Option<::std::string::String>,
    pub stages: ::std::vec::Vec<::std::string::String>,
}
#[doc = "`InvestorResponseDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct InvestorResponseDto {
    #[doc = "Null when we hold no investor with this id. A miss is free."]
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub data: ::std::option::Option<InvestorDataDto>,
    pub meta: WebResponseMeta,
}
#[doc = "`InvestorSearchDataDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct InvestorSearchDataDto {
    #[doc = "Pass this as cursor for the next page. Null on the last page."]
    #[serde(
        rename = "nextCursor",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub next_cursor: ::std::option::Option<::std::string::String>,
    pub results: ::std::vec::Vec<InvestorDto>,
    #[doc = "Matches across all pages, when asked for."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub total: ::std::option::Option<f64>,
    #[doc = "True when there are at least this many matches but we stopped counting."]
    #[serde(
        rename = "totalIsLowerBound",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub total_is_lower_bound: ::std::option::Option<bool>,
}
#[doc = "`InvestorSearchRequestDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct InvestorSearchRequestDto {
    #[doc = "Headquarters countries as two-letter ISO 3166 codes (any of them)."]
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub countries: ::std::vec::Vec<::std::string::String>,
    #[doc = "The nextCursor from the previous page. Send the same filters and sort with it."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cursor: ::std::option::Option<::std::string::String>,
    #[doc = "Only the investor at this domain."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub domain: ::std::option::Option<::std::string::String>,
    #[doc = "Also return the number of investors that match across all pages. Free. Above 10,000 it is reported as 10,000 with totalIsLowerBound set."]
    #[serde(
        rename = "includeTotal",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub include_total: ::std::option::Option<bool>,
    #[doc = "Only investors whose most recent round we know of is on or after this date."]
    #[serde(
        rename = "lastInvestedAfter",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub last_invested_after: ::std::option::Option<::std::string::String>,
    #[doc = "Investors per page. Each investor returned costs 1 credit."]
    #[serde(default = "defaults::default_nzu64::<::std::num::NonZeroU64, 20>")]
    pub limit: ::std::num::NonZeroU64,
    #[doc = "Only investors that backed at least this many companies."]
    #[serde(
        rename = "minPortfolioSize",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub min_portfolio_size: ::std::option::Option<i64>,
    #[doc = "Words to find in the investor name, other names or domain."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub query: ::std::option::Option<::std::string::String>,
    #[doc = "Only investors whose record changed on or after this date."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub since: ::std::option::Option<::std::string::String>,
    #[doc = "Order of results: changed (oldest change first, the order to page the whole index in), portfolioSize (most companies backed first) or lastInvested (most recent round first). With a query, results rank by relevance first."]
    #[serde(default = "defaults::investor_search_request_dto_sort")]
    pub sort: InvestorSearchRequestDtoSort,
    #[doc = "Stages the investor has backed rounds at (any of them), like pre-seed, seed, series-a, series-b, growth."]
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub stages: ::std::vec::Vec<::std::string::String>,
    #[doc = "Investor types (any of them)."]
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub types: ::std::vec::Vec<InvestorSearchRequestDtoTypesItem>,
}
impl ::std::default::Default for InvestorSearchRequestDto {
    fn default() -> Self {
        Self {
            countries: Default::default(),
            cursor: Default::default(),
            domain: Default::default(),
            include_total: Default::default(),
            last_invested_after: Default::default(),
            limit: defaults::default_nzu64::<::std::num::NonZeroU64, 20>(),
            min_portfolio_size: Default::default(),
            query: Default::default(),
            since: Default::default(),
            sort: defaults::investor_search_request_dto_sort(),
            stages: Default::default(),
            types: Default::default(),
        }
    }
}
#[doc = "Order of results: changed (oldest change first, the order to page the whole index in), portfolioSize (most companies backed first) or lastInvested (most recent round first). With a query, results rank by relevance first."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum InvestorSearchRequestDtoSort {
    #[serde(rename = "changed")]
    Changed,
    #[serde(rename = "portfolioSize")]
    PortfolioSize,
    #[serde(rename = "lastInvested")]
    LastInvested,
}
impl ::std::fmt::Display for InvestorSearchRequestDtoSort {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Changed => f.write_str("changed"),
            Self::PortfolioSize => f.write_str("portfolioSize"),
            Self::LastInvested => f.write_str("lastInvested"),
        }
    }
}
impl ::std::str::FromStr for InvestorSearchRequestDtoSort {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "changed" => Ok(Self::Changed),
            "portfolioSize" => Ok(Self::PortfolioSize),
            "lastInvested" => Ok(Self::LastInvested),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for InvestorSearchRequestDtoSort {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for InvestorSearchRequestDtoSort {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::default::Default for InvestorSearchRequestDtoSort {
    fn default() -> Self {
        InvestorSearchRequestDtoSort::Changed
    }
}
#[doc = "`InvestorSearchRequestDtoTypesItem`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum InvestorSearchRequestDtoTypesItem {
    #[serde(rename = "vc")]
    Vc,
    #[serde(rename = "pe")]
    Pe,
    #[serde(rename = "cvc")]
    Cvc,
    #[serde(rename = "growth")]
    Growth,
    #[serde(rename = "family_office")]
    FamilyOffice,
    #[serde(rename = "accelerator")]
    Accelerator,
    #[serde(rename = "syndicate")]
    Syndicate,
    #[serde(rename = "angel_network")]
    AngelNetwork,
    #[serde(rename = "angel")]
    Angel,
    #[serde(rename = "other")]
    Other,
}
impl ::std::fmt::Display for InvestorSearchRequestDtoTypesItem {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Vc => f.write_str("vc"),
            Self::Pe => f.write_str("pe"),
            Self::Cvc => f.write_str("cvc"),
            Self::Growth => f.write_str("growth"),
            Self::FamilyOffice => f.write_str("family_office"),
            Self::Accelerator => f.write_str("accelerator"),
            Self::Syndicate => f.write_str("syndicate"),
            Self::AngelNetwork => f.write_str("angel_network"),
            Self::Angel => f.write_str("angel"),
            Self::Other => f.write_str("other"),
        }
    }
}
impl ::std::str::FromStr for InvestorSearchRequestDtoTypesItem {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "vc" => Ok(Self::Vc),
            "pe" => Ok(Self::Pe),
            "cvc" => Ok(Self::Cvc),
            "growth" => Ok(Self::Growth),
            "family_office" => Ok(Self::FamilyOffice),
            "accelerator" => Ok(Self::Accelerator),
            "syndicate" => Ok(Self::Syndicate),
            "angel_network" => Ok(Self::AngelNetwork),
            "angel" => Ok(Self::Angel),
            "other" => Ok(Self::Other),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for InvestorSearchRequestDtoTypesItem {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for InvestorSearchRequestDtoTypesItem {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`InvestorSearchResponseDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct InvestorSearchResponseDto {
    pub data: InvestorSearchDataDto,
    pub meta: WebResponseMeta,
}
#[doc = "`JobsIndexChangePostingDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct JobsIndexChangePostingDto {
    pub board: ::std::string::String,
    #[serde(
        rename = "closedAt",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub closed_at: ::std::option::Option<::std::string::String>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub department: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub description: ::std::option::Option<::std::string::String>,
    #[serde(rename = "firstSeenAt")]
    pub first_seen_at: ::std::string::String,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub location: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "postedAt",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub posted_at: ::std::option::Option<::std::string::String>,
    #[doc = "intern, junior, mid, senior, lead, manager, director, vp or c-level, from the title."]
    pub seniority: ::std::string::String,
    pub title: ::std::string::String,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub url: ::std::option::Option<::std::string::String>,
}
#[doc = "`JobsIndexChangesRequestDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct JobsIndexChangesRequestDto {
    #[doc = "Company websites to report on."]
    pub domains: ::std::vec::Vec<::std::string::String>,
    #[doc = "Include the description of each newly opened job when we have it."]
    #[serde(
        rename = "includeDescriptions",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub include_descriptions: ::std::option::Option<bool>,
    #[doc = "Report changes since this time, at most about 400 days back."]
    pub since: ::std::string::String,
}
#[doc = "`JobsIndexChangesResponseDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct JobsIndexChangesResponseDto {
    pub data: ::std::vec::Vec<JobsIndexCompanyChangesDto>,
    pub meta: WebResponseMeta,
}
#[doc = "`JobsIndexCompanyChangesDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct JobsIndexCompanyChangesDto {
    #[serde(rename = "byDepartment")]
    pub by_department: ::std::collections::HashMap<::std::string::String, JobsIndexCountsDto>,
    #[doc = "The top locations by open jobs."]
    #[serde(rename = "byLocation")]
    pub by_location: ::std::collections::HashMap<::std::string::String, JobsIndexCountsDto>,
    #[serde(rename = "bySeniority")]
    pub by_seniority: ::std::collections::HashMap<::std::string::String, JobsIndexCountsDto>,
    #[doc = "Newest first, up to 200."]
    pub closed: ::std::vec::Vec<JobsIndexChangePostingDto>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub company: ::std::option::Option<::std::string::String>,
    pub domain: ::std::string::String,
    #[doc = "When we last read the company."]
    #[serde(
        rename = "lastReadAt",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub last_read_at: ::std::option::Option<::std::string::String>,
    #[doc = "Newest first, up to 200."]
    pub opened: ::std::vec::Vec<JobsIndexChangePostingDto>,
    pub since: ::std::string::String,
    pub totals: JobsIndexCountsDto,
    #[doc = "True when the company had more postings than one call reports."]
    pub truncated: bool,
}
#[doc = "`JobsIndexCountsDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct JobsIndexCountsDto {
    #[doc = "Closed since the date. A company moving its jobs to another board does not count as closing them."]
    pub closed: i64,
    #[doc = "Open now."]
    pub open: i64,
    #[doc = "Opened since the date: posted on or after it, or new on a later read of a board we had already read in full. A job already listed the first time we read a company counts only when its posting date is on or after the date."]
    pub opened: i64,
}
#[doc = "`JobsIndexJobDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct JobsIndexJobDto {
    #[doc = "Direct apply link, when different."]
    #[serde(
        rename = "applyUrl",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub apply_url: ::std::option::Option<::std::string::String>,
    #[doc = "The hiring platform the job is posted on."]
    pub board: ::std::string::String,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub company: ::std::option::Option<::std::string::String>,
    #[doc = "The country of the job location, as a two-letter ISO 3166 code."]
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub country: ::std::option::Option<::std::string::String>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub department: ::std::option::Option<::std::string::String>,
    #[doc = "Present when includeDescriptions is true."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub description: ::std::option::Option<::std::string::String>,
    #[doc = "The company's website."]
    pub domain: ::std::string::String,
    #[doc = "Lowest education the posting requires: high_school, associate, bachelor, master or phd, or none when it says no degree is needed. Null when it does not say."]
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub education: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "employmentType",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub employment_type: ::std::option::Option<::std::string::String>,
    #[doc = "Fewest years of experience the posting asks for. Null when it does not say, or only prefers it."]
    #[serde(
        rename = "experienceYears",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub experience_years: ::std::option::Option<f64>,
    #[doc = "When we first saw it open."]
    #[serde(rename = "firstSeenAt")]
    pub first_seen_at: ::std::string::String,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub location: ::std::option::Option<::std::string::String>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub pay: ::std::option::Option<JobsIndexPayDto>,
    #[serde(
        rename = "postedAt",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub posted_at: ::std::option::Option<::std::string::String>,
    #[doc = "The state or province code, for jobs in the United States, Canada and Australia."]
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub region: ::std::option::Option<::std::string::String>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub remote: ::std::option::Option<bool>,
    #[doc = "Level read from the title: intern, junior, senior, lead, manager, director, vp or c-level. Null when the title does not say."]
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub seniority: ::std::option::Option<::std::string::String>,
    #[doc = "Tools and technologies the title and description name."]
    pub skills: ::std::vec::Vec<::std::string::String>,
    pub title: ::std::string::String,
    #[doc = "Link to the employer's posting."]
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub url: ::std::option::Option<::std::string::String>,
    #[doc = "True when the posting says it sponsors work visas, false when it says it does not. Null when it does not say."]
    #[serde(
        rename = "visaSponsorship",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub visa_sponsorship: ::std::option::Option<bool>,
    #[doc = "onsite, hybrid or remote, when the posting says. Null when it does not."]
    #[serde(
        rename = "workArrangement",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub work_arrangement: ::std::option::Option<::std::string::String>,
}
#[doc = "`JobsIndexPayDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct JobsIndexPayDto {
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub currency: ::std::option::Option<::std::string::String>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub interval: ::std::option::Option<::std::string::String>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub max: ::std::option::Option<f64>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub min: ::std::option::Option<f64>,
}
#[doc = "`JobsIndexSearchRequestDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct JobsIndexSearchRequestDto {
    #[doc = "Only jobs in this country, as a two-letter ISO 3166 code."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub country: ::std::option::Option<::std::string::String>,
    #[doc = "Include each job description when we have it."]
    #[serde(
        rename = "includeDescriptions",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub include_descriptions: ::std::option::Option<bool>,
    #[doc = "How many jobs to return, best matches first. Defaults to 10."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub limit: ::std::option::Option<::std::num::NonZeroU64>,
    #[doc = "A city, region or country the job location must mention."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub location: ::std::option::Option<JobsIndexSearchRequestDtoLocation>,
    #[doc = "Only jobs whose posting requires at most this level: none, high_school, associate, bachelor, master or phd. Jobs that state no requirement are left out."]
    #[serde(
        rename = "maxEducation",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub max_education: ::std::option::Option<JobsIndexSearchRequestDtoMaxEducation>,
    #[doc = "Only jobs whose posting asks for at most this many years of experience. Jobs that state no number are left out."]
    #[serde(
        rename = "maxExperienceYears",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub max_experience_years: ::std::option::Option<i64>,
    #[doc = "Only jobs posted in the last N days. A job the board gives no date for counts from when it appeared on a board we were already reading, and is left out when it was already listed the first time we read the company."]
    #[serde(
        rename = "postedWithinDays",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub posted_within_days: ::std::option::Option<::std::num::NonZeroU64>,
    #[doc = "Words to find in the job title, description or skills. Every word must appear."]
    pub query: JobsIndexSearchRequestDtoQuery,
    #[doc = "Only jobs marked remote."]
    #[serde(
        rename = "remoteOnly",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub remote_only: ::std::option::Option<bool>,
    #[doc = "true keeps only jobs whose posting says it sponsors a work visa, false only those that say it does not. Jobs that do not say are left out either way."]
    #[serde(
        rename = "visaSponsorship",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub visa_sponsorship: ::std::option::Option<bool>,
}
#[doc = "A city, region or country the job location must mention."]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct JobsIndexSearchRequestDtoLocation(::std::string::String);
impl ::std::ops::Deref for JobsIndexSearchRequestDtoLocation {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<JobsIndexSearchRequestDtoLocation> for ::std::string::String {
    fn from(value: JobsIndexSearchRequestDtoLocation) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for JobsIndexSearchRequestDtoLocation {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() > 200usize {
            return Err("longer than 200 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for JobsIndexSearchRequestDtoLocation {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for JobsIndexSearchRequestDtoLocation {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for JobsIndexSearchRequestDtoLocation {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "Only jobs whose posting requires at most this level: none, high_school, associate, bachelor, master or phd. Jobs that state no requirement are left out."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum JobsIndexSearchRequestDtoMaxEducation {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "high_school")]
    HighSchool,
    #[serde(rename = "associate")]
    Associate,
    #[serde(rename = "bachelor")]
    Bachelor,
    #[serde(rename = "master")]
    Master,
    #[serde(rename = "phd")]
    Phd,
}
impl ::std::fmt::Display for JobsIndexSearchRequestDtoMaxEducation {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::None => f.write_str("none"),
            Self::HighSchool => f.write_str("high_school"),
            Self::Associate => f.write_str("associate"),
            Self::Bachelor => f.write_str("bachelor"),
            Self::Master => f.write_str("master"),
            Self::Phd => f.write_str("phd"),
        }
    }
}
impl ::std::str::FromStr for JobsIndexSearchRequestDtoMaxEducation {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "none" => Ok(Self::None),
            "high_school" => Ok(Self::HighSchool),
            "associate" => Ok(Self::Associate),
            "bachelor" => Ok(Self::Bachelor),
            "master" => Ok(Self::Master),
            "phd" => Ok(Self::Phd),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for JobsIndexSearchRequestDtoMaxEducation {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for JobsIndexSearchRequestDtoMaxEducation {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "Words to find in the job title, description or skills. Every word must appear."]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct JobsIndexSearchRequestDtoQuery(::std::string::String);
impl ::std::ops::Deref for JobsIndexSearchRequestDtoQuery {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<JobsIndexSearchRequestDtoQuery> for ::std::string::String {
    fn from(value: JobsIndexSearchRequestDtoQuery) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for JobsIndexSearchRequestDtoQuery {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() > 300usize {
            return Err("longer than 300 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for JobsIndexSearchRequestDtoQuery {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for JobsIndexSearchRequestDtoQuery {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for JobsIndexSearchRequestDtoQuery {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "`JobsIndexSearchResponseDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct JobsIndexSearchResponseDto {
    pub data: ::std::vec::Vec<JobsIndexJobDto>,
    pub meta: WebResponseMeta,
}
#[doc = "`JsonOptionsDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct JsonOptionsDto {
    #[doc = "Natural-language instruction for the `json` format. Use with or instead of a schema."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub prompt: ::std::option::Option<JsonOptionsDtoPrompt>,
    #[doc = "JSON Schema describing the shape you want the `json` format to return."]
    #[serde(default, skip_serializing_if = "::serde_json::Map::is_empty")]
    pub schema: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
}
#[doc = "Natural-language instruction for the `json` format. Use with or instead of a schema."]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct JsonOptionsDtoPrompt(::std::string::String);
impl ::std::ops::Deref for JsonOptionsDtoPrompt {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<JsonOptionsDtoPrompt> for ::std::string::String {
    fn from(value: JsonOptionsDtoPrompt) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for JsonOptionsDtoPrompt {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() > 2000usize {
            return Err("longer than 2000 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for JsonOptionsDtoPrompt {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for JsonOptionsDtoPrompt {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for JsonOptionsDtoPrompt {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "`LocationDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct LocationDto {
    #[doc = "Two-letter country to read the page from: `us` or `de`. Any other country is refused with a 400 that lists the supported codes."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub country: ::std::option::Option<::std::string::String>,
    #[doc = "Preferred content languages, most-preferred first."]
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub languages: ::std::vec::Vec<::std::string::String>,
}
#[doc = "`LogoDescriptionDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct LogoDescriptionDto {
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub blurhash: ::std::option::Option<::std::string::String>,
    pub domain: ::std::string::String,
    #[serde(
        rename = "dominantColor",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub dominant_color: ::std::option::Option<::std::string::String>,
    pub format: ::std::string::String,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub height: ::std::option::Option<i64>,
    pub kind: ::std::string::String,
    #[doc = "Public and immutable, so it can be embedded anywhere."]
    pub url: ::std::string::String,
    pub variant: LogoDescriptionDtoVariant,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub width: ::std::option::Option<i64>,
}
#[doc = "`LogoDescriptionDtoVariant`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum LogoDescriptionDtoVariant {
    #[serde(rename = "light")]
    Light,
    #[serde(rename = "dark")]
    Dark,
    #[serde(rename = "mono")]
    Mono,
}
impl ::std::fmt::Display for LogoDescriptionDtoVariant {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Light => f.write_str("light"),
            Self::Dark => f.write_str("dark"),
            Self::Mono => f.write_str("mono"),
        }
    }
}
impl ::std::str::FromStr for LogoDescriptionDtoVariant {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "light" => Ok(Self::Light),
            "dark" => Ok(Self::Dark),
            "mono" => Ok(Self::Mono),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for LogoDescriptionDtoVariant {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for LogoDescriptionDtoVariant {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`MapRequestDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct MapRequestDto {
    #[doc = "Cursor for paging a large archive newest→oldest: return only URLs with lastmod at or before this ISO timestamp. Page by passing the oldest lastmod from the previous page; dedupe by url across pages."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub before: ::std::option::Option<::std::string::String>,
    #[doc = "Treat URLs that differ only by query string as one. Default off."]
    #[serde(
        rename = "ignoreQueryParameters",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub ignore_query_parameters: ::std::option::Option<bool>,
    #[doc = "Also include same-site links found on the starting page, not just the site's page list. A site with no page list gets them either way."]
    #[serde(
        rename = "includeLinks",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub include_links: ::std::option::Option<bool>,
    #[doc = "Also include URLs on subdomains of the site. Default off."]
    #[serde(
        rename = "includeSubdomains",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub include_subdomains: ::std::option::Option<bool>,
    #[doc = "Maximum number of URLs to return."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub limit: ::std::option::Option<::std::num::NonZeroU64>,
    #[doc = "Skip the first N results (in the sorted order) then return the next `limit`. Pagination for sources with no lastmod (WordPress-core), where the date cursor can't apply. Page sequentially (0, limit, 2·limit, …) so the sub-sitemap cache keeps deep pages fast."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub offset: ::std::option::Option<i64>,
    #[doc = "Sort order by sitemap lastmod. \"newest\" (default) returns the most recent URLs first — the wanted end of a large archive under the limit. URLs without a lastmod sort last."]
    #[serde(default = "defaults::map_request_dto_order")]
    pub order: MapRequestDtoOrder,
    #[doc = "Keep only discovered URLs containing this term."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub search: ::std::option::Option<MapRequestDtoSearch>,
    #[doc = "Whether to use the site's published page list: skip it, include it alongside discovered links, or use it only."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub sitemap: ::std::option::Option<MapRequestDtoSitemap>,
    #[doc = "Skip sub-sitemaps whose URL contains any of these comma-separated terms (case-insensitive). Compose with sitemapInclude — e.g. include \"post\" + exclude \"tag,category,author\" avoids WordPress taxonomy sitemaps (post_tag-sitemap, …-taxonomies-post_tag-*) that also contain \"post\"."]
    #[serde(
        rename = "sitemapExclude",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub sitemap_exclude: ::std::option::Option<MapRequestDtoSitemapExclude>,
    #[doc = "On sitemap-index sites, only descend into sub-sitemaps whose URL contains one of these comma-separated terms (case-insensitive). E.g. \"post\" to target article sitemaps."]
    #[serde(
        rename = "sitemapInclude",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub sitemap_include: ::std::option::Option<MapRequestDtoSitemapInclude>,
    #[doc = "The site whose URLs you want to enumerate. Must be http(s)."]
    pub url: ::std::string::String,
}
#[doc = "Sort order by sitemap lastmod. \"newest\" (default) returns the most recent URLs first — the wanted end of a large archive under the limit. URLs without a lastmod sort last."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum MapRequestDtoOrder {
    #[serde(rename = "newest")]
    Newest,
    #[serde(rename = "oldest")]
    Oldest,
    #[serde(rename = "sitemap")]
    Sitemap,
}
impl ::std::fmt::Display for MapRequestDtoOrder {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Newest => f.write_str("newest"),
            Self::Oldest => f.write_str("oldest"),
            Self::Sitemap => f.write_str("sitemap"),
        }
    }
}
impl ::std::str::FromStr for MapRequestDtoOrder {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "newest" => Ok(Self::Newest),
            "oldest" => Ok(Self::Oldest),
            "sitemap" => Ok(Self::Sitemap),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for MapRequestDtoOrder {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for MapRequestDtoOrder {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::default::Default for MapRequestDtoOrder {
    fn default() -> Self {
        MapRequestDtoOrder::Newest
    }
}
#[doc = "Keep only discovered URLs containing this term."]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct MapRequestDtoSearch(::std::string::String);
impl ::std::ops::Deref for MapRequestDtoSearch {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<MapRequestDtoSearch> for ::std::string::String {
    fn from(value: MapRequestDtoSearch) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for MapRequestDtoSearch {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() > 200usize {
            return Err("longer than 200 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for MapRequestDtoSearch {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for MapRequestDtoSearch {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for MapRequestDtoSearch {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "Whether to use the site's published page list: skip it, include it alongside discovered links, or use it only."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum MapRequestDtoSitemap {
    #[serde(rename = "skip")]
    Skip,
    #[serde(rename = "include")]
    Include,
    #[serde(rename = "only")]
    Only,
}
impl ::std::fmt::Display for MapRequestDtoSitemap {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Skip => f.write_str("skip"),
            Self::Include => f.write_str("include"),
            Self::Only => f.write_str("only"),
        }
    }
}
impl ::std::str::FromStr for MapRequestDtoSitemap {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "skip" => Ok(Self::Skip),
            "include" => Ok(Self::Include),
            "only" => Ok(Self::Only),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for MapRequestDtoSitemap {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for MapRequestDtoSitemap {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "Skip sub-sitemaps whose URL contains any of these comma-separated terms (case-insensitive). Compose with sitemapInclude — e.g. include \"post\" + exclude \"tag,category,author\" avoids WordPress taxonomy sitemaps (post_tag-sitemap, …-taxonomies-post_tag-*) that also contain \"post\"."]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct MapRequestDtoSitemapExclude(::std::string::String);
impl ::std::ops::Deref for MapRequestDtoSitemapExclude {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<MapRequestDtoSitemapExclude> for ::std::string::String {
    fn from(value: MapRequestDtoSitemapExclude) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for MapRequestDtoSitemapExclude {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() > 200usize {
            return Err("longer than 200 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for MapRequestDtoSitemapExclude {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for MapRequestDtoSitemapExclude {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for MapRequestDtoSitemapExclude {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "On sitemap-index sites, only descend into sub-sitemaps whose URL contains one of these comma-separated terms (case-insensitive). E.g. \"post\" to target article sitemaps."]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct MapRequestDtoSitemapInclude(::std::string::String);
impl ::std::ops::Deref for MapRequestDtoSitemapInclude {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<MapRequestDtoSitemapInclude> for ::std::string::String {
    fn from(value: MapRequestDtoSitemapInclude) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for MapRequestDtoSitemapInclude {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() > 200usize {
            return Err("longer than 200 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for MapRequestDtoSitemapInclude {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for MapRequestDtoSitemapInclude {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for MapRequestDtoSitemapInclude {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "`MapResponseDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct MapResponseDto {
    pub data: MapResultDto,
    pub meta: WebResponseMeta,
}
#[doc = "`MapResultDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct MapResultDto {
    #[doc = "How many URLs were returned."]
    pub count: i64,
    #[doc = "The site's discovered URLs, each with its sitemap lastmod (null when unknown)."]
    pub links: ::std::vec::Vec<MapUrlEntryDto>,
    #[doc = "Total URLs in the enumeration this page is a slice of. Page with `offset` until offset+count reaches this — do not infer the end from a short page."]
    pub total: i64,
    #[doc = "Whether enumeration hit its ceiling or time budget. When true, `total` is a floor rather than the real size of the site."]
    pub truncated: bool,
    #[doc = "The site you requested."]
    pub url: ::std::string::String,
}
#[doc = "`MapUrlEntryDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct MapUrlEntryDto {
    #[doc = "The <lastmod> from the sitemap, if present. null for links found on the page."]
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub lastmod: ::std::option::Option<::std::string::String>,
    pub url: ::std::string::String,
}
#[doc = "`MergedEntityDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct MergedEntityDto {
    #[doc = "The unioned data for one entity, filled across every contributing page."]
    pub data: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    #[doc = "Every source URL that contributed to this entity."]
    pub sources: ::std::vec::Vec<::std::string::String>,
}
#[doc = "`MonitorChangeDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct MonitorChangeDto {
    #[serde(rename = "detectedAt")]
    pub detected_at: ::std::string::String,
    #[doc = "Unified diff of the page text."]
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub diff: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    #[doc = "Opening lines of a page that appeared on a site, or the snippet of a new search result."]
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub excerpt: ::std::option::Option<::std::string::String>,
    #[serde(rename = "fieldChanges")]
    pub field_changes: ::std::vec::Vec<MonitorFieldChangeDto>,
    #[doc = "The verdict against the target's goal. Null when the target has no goal, the change was not checked, or the check could not be made."]
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub judge: ::std::option::Option<MonitorJudgeDto>,
    pub status: MonitorChangeDtoStatus,
    #[serde(rename = "targetId")]
    pub target_id: ::std::string::String,
    #[doc = "Title of a page that appeared on a site, or of a new search result."]
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub title: ::std::option::Option<::std::string::String>,
    pub url: ::std::string::String,
}
#[doc = "`MonitorChangeDtoStatus`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum MonitorChangeDtoStatus {
    #[serde(rename = "same")]
    Same,
    #[serde(rename = "new")]
    New,
    #[serde(rename = "changed")]
    Changed,
    #[serde(rename = "removed")]
    Removed,
    #[serde(rename = "error")]
    Error,
}
impl ::std::fmt::Display for MonitorChangeDtoStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Same => f.write_str("same"),
            Self::New => f.write_str("new"),
            Self::Changed => f.write_str("changed"),
            Self::Removed => f.write_str("removed"),
            Self::Error => f.write_str("error"),
        }
    }
}
impl ::std::str::FromStr for MonitorChangeDtoStatus {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "same" => Ok(Self::Same),
            "new" => Ok(Self::New),
            "changed" => Ok(Self::Changed),
            "removed" => Ok(Self::Removed),
            "error" => Ok(Self::Error),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for MonitorChangeDtoStatus {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for MonitorChangeDtoStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`MonitorCheckEnvelopeDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct MonitorCheckEnvelopeDto {
    pub data: MonitorCheckResponseDto,
    pub meta: WebResponseMeta,
}
#[doc = "`MonitorCheckListDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct MonitorCheckListDto {
    pub data: ::std::vec::Vec<MonitorCheckSummaryDto>,
    pub meta: WebResponseMeta,
}
#[doc = "`MonitorCheckResponseDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct MonitorCheckResponseDto {
    pub changed: f64,
    pub changes: ::std::vec::Vec<MonitorChangeDto>,
    #[serde(rename = "creditsUsed")]
    pub credits_used: f64,
    #[doc = "Pages we could not read this time. Never counted as a change."]
    pub error: f64,
    #[serde(
        rename = "finishedAt",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub finished_at: ::std::option::Option<::std::string::String>,
    pub id: ::std::string::String,
    #[serde(rename = "monitorId")]
    pub monitor_id: ::std::string::String,
    pub new: f64,
    pub removed: f64,
    pub same: f64,
    #[serde(rename = "startedAt")]
    pub started_at: ::std::string::String,
    pub status: MonitorCheckResponseDtoStatus,
    #[doc = "Pages this check reads."]
    #[serde(rename = "totalPages")]
    pub total_pages: f64,
    pub trigger: MonitorCheckResponseDtoTrigger,
}
#[doc = "`MonitorCheckResponseDtoStatus`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum MonitorCheckResponseDtoStatus {
    #[serde(rename = "running")]
    Running,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "partial")]
    Partial,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "skipped_no_credits")]
    SkippedNoCredits,
    #[serde(rename = "skipped_overlap")]
    SkippedOverlap,
}
impl ::std::fmt::Display for MonitorCheckResponseDtoStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Running => f.write_str("running"),
            Self::Completed => f.write_str("completed"),
            Self::Partial => f.write_str("partial"),
            Self::Failed => f.write_str("failed"),
            Self::SkippedNoCredits => f.write_str("skipped_no_credits"),
            Self::SkippedOverlap => f.write_str("skipped_overlap"),
        }
    }
}
impl ::std::str::FromStr for MonitorCheckResponseDtoStatus {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "running" => Ok(Self::Running),
            "completed" => Ok(Self::Completed),
            "partial" => Ok(Self::Partial),
            "failed" => Ok(Self::Failed),
            "skipped_no_credits" => Ok(Self::SkippedNoCredits),
            "skipped_overlap" => Ok(Self::SkippedOverlap),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for MonitorCheckResponseDtoStatus {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for MonitorCheckResponseDtoStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`MonitorCheckResponseDtoTrigger`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum MonitorCheckResponseDtoTrigger {
    #[serde(rename = "scheduled")]
    Scheduled,
    #[serde(rename = "manual")]
    Manual,
}
impl ::std::fmt::Display for MonitorCheckResponseDtoTrigger {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Scheduled => f.write_str("scheduled"),
            Self::Manual => f.write_str("manual"),
        }
    }
}
impl ::std::str::FromStr for MonitorCheckResponseDtoTrigger {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "scheduled" => Ok(Self::Scheduled),
            "manual" => Ok(Self::Manual),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for MonitorCheckResponseDtoTrigger {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for MonitorCheckResponseDtoTrigger {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`MonitorCheckSummaryDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct MonitorCheckSummaryDto {
    pub changed: f64,
    #[serde(rename = "creditsUsed")]
    pub credits_used: f64,
    #[doc = "Pages we could not read this time. Never counted as a change."]
    pub error: f64,
    #[serde(
        rename = "finishedAt",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub finished_at: ::std::option::Option<::std::string::String>,
    pub id: ::std::string::String,
    pub new: f64,
    pub removed: f64,
    pub same: f64,
    #[serde(rename = "startedAt")]
    pub started_at: ::std::string::String,
    pub status: MonitorCheckSummaryDtoStatus,
    #[doc = "Pages this check reads."]
    #[serde(rename = "totalPages")]
    pub total_pages: f64,
    pub trigger: MonitorCheckSummaryDtoTrigger,
}
#[doc = "`MonitorCheckSummaryDtoStatus`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum MonitorCheckSummaryDtoStatus {
    #[serde(rename = "running")]
    Running,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "partial")]
    Partial,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "skipped_no_credits")]
    SkippedNoCredits,
    #[serde(rename = "skipped_overlap")]
    SkippedOverlap,
}
impl ::std::fmt::Display for MonitorCheckSummaryDtoStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Running => f.write_str("running"),
            Self::Completed => f.write_str("completed"),
            Self::Partial => f.write_str("partial"),
            Self::Failed => f.write_str("failed"),
            Self::SkippedNoCredits => f.write_str("skipped_no_credits"),
            Self::SkippedOverlap => f.write_str("skipped_overlap"),
        }
    }
}
impl ::std::str::FromStr for MonitorCheckSummaryDtoStatus {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "running" => Ok(Self::Running),
            "completed" => Ok(Self::Completed),
            "partial" => Ok(Self::Partial),
            "failed" => Ok(Self::Failed),
            "skipped_no_credits" => Ok(Self::SkippedNoCredits),
            "skipped_overlap" => Ok(Self::SkippedOverlap),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for MonitorCheckSummaryDtoStatus {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for MonitorCheckSummaryDtoStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`MonitorCheckSummaryDtoTrigger`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum MonitorCheckSummaryDtoTrigger {
    #[serde(rename = "scheduled")]
    Scheduled,
    #[serde(rename = "manual")]
    Manual,
}
impl ::std::fmt::Display for MonitorCheckSummaryDtoTrigger {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Scheduled => f.write_str("scheduled"),
            Self::Manual => f.write_str("manual"),
        }
    }
}
impl ::std::str::FromStr for MonitorCheckSummaryDtoTrigger {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "scheduled" => Ok(Self::Scheduled),
            "manual" => Ok(Self::Manual),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for MonitorCheckSummaryDtoTrigger {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for MonitorCheckSummaryDtoTrigger {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`MonitorCheckSummaryEnvelopeDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct MonitorCheckSummaryEnvelopeDto {
    pub data: MonitorCheckSummaryDto,
    pub meta: WebResponseMeta,
}
#[doc = "`MonitorEnvelopeDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct MonitorEnvelopeDto {
    pub data: MonitorResponseDto,
    pub meta: WebResponseMeta,
}
#[doc = "`MonitorFieldChangeDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct MonitorFieldChangeDto {
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub current: ::std::option::Option<::std::string::String>,
    pub field: ::std::string::String,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub previous: ::std::option::Option<::std::string::String>,
}
#[doc = "`MonitorJudgeDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct MonitorJudgeDto {
    #[doc = "Whether the change matched the target's goal."]
    #[serde(rename = "match")]
    pub match_: bool,
    #[doc = "One sentence on what in the change decided it."]
    pub reason: ::std::string::String,
}
#[doc = "`MonitorListDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct MonitorListDto {
    pub data: ::std::vec::Vec<MonitorResponseDto>,
    pub meta: WebResponseMeta,
}
#[doc = "`MonitorPagesTargetDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct MonitorPagesTargetDto {
    #[doc = "What you are watching for, in plain words. Each change is checked against it and only alerts when it matches; every change is still kept in the history with the verdict. One extra credit per change checked."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub goal: ::std::option::Option<MonitorPagesTargetDtoGoal>,
    #[doc = "Lines to leave out before comparing. Plain text matches anywhere in a line, ignoring case; wrap a pattern in slashes for a regular expression."]
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ignore: ::std::vec::Vec<::std::string::String>,
    #[doc = "How each page is read. The same options as a scrape; formats are chosen by the monitor."]
    #[serde(
        rename = "scrapeOptions",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub scrape_options: ::std::option::Option<ScrapeOptionsDto>,
    #[doc = "CSS selectors. Only the content inside them is compared, the rest of the page is ignored."]
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub selector: ::std::vec::Vec<::std::string::String>,
    #[doc = "Only alert when an added or removed line contains one of these. Plain text or a regular expression in slashes. Every change is still kept in the history."]
    #[serde(
        rename = "triggerOn",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub trigger_on: ::std::vec::Vec<::std::string::String>,
    #[doc = "Watch a list of pages for changes to their content."]
    #[serde(rename = "type")]
    pub type_: MonitorPagesTargetDtoType,
    #[doc = "The pages to watch, up to 50."]
    pub urls: ::std::vec::Vec<::std::string::String>,
}
#[doc = "What you are watching for, in plain words. Each change is checked against it and only alerts when it matches; every change is still kept in the history with the verdict. One extra credit per change checked."]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct MonitorPagesTargetDtoGoal(::std::string::String);
impl ::std::ops::Deref for MonitorPagesTargetDtoGoal {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<MonitorPagesTargetDtoGoal> for ::std::string::String {
    fn from(value: MonitorPagesTargetDtoGoal) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for MonitorPagesTargetDtoGoal {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() > 300usize {
            return Err("longer than 300 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for MonitorPagesTargetDtoGoal {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for MonitorPagesTargetDtoGoal {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for MonitorPagesTargetDtoGoal {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "Watch a list of pages for changes to their content."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum MonitorPagesTargetDtoType {
    #[serde(rename = "pages")]
    Pages,
}
impl ::std::fmt::Display for MonitorPagesTargetDtoType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Pages => f.write_str("pages"),
        }
    }
}
impl ::std::str::FromStr for MonitorPagesTargetDtoType {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "pages" => Ok(Self::Pages),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for MonitorPagesTargetDtoType {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for MonitorPagesTargetDtoType {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`MonitorPagesTargetResponseDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct MonitorPagesTargetResponseDto {
    #[doc = "What you are watching for, in plain words. Each change is checked against it and only alerts when it matches; every change is still kept in the history with the verdict. One extra credit per change checked."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub goal: ::std::option::Option<MonitorPagesTargetResponseDtoGoal>,
    #[doc = "Stable id of this target within the monitor."]
    pub id: ::std::string::String,
    #[doc = "Lines to leave out before comparing. Plain text matches anywhere in a line, ignoring case; wrap a pattern in slashes for a regular expression."]
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub ignore: ::std::vec::Vec<::std::string::String>,
    #[doc = "How each page is read. The same options as a scrape; formats are chosen by the monitor."]
    #[serde(
        rename = "scrapeOptions",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub scrape_options: ::std::option::Option<ScrapeOptionsDto>,
    #[doc = "CSS selectors. Only the content inside them is compared, the rest of the page is ignored."]
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub selector: ::std::vec::Vec<::std::string::String>,
    #[doc = "Only alert when an added or removed line contains one of these. Plain text or a regular expression in slashes. Every change is still kept in the history."]
    #[serde(
        rename = "triggerOn",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub trigger_on: ::std::vec::Vec<::std::string::String>,
    #[doc = "Watch a list of pages for changes to their content."]
    #[serde(rename = "type")]
    pub type_: MonitorPagesTargetResponseDtoType,
    #[doc = "The pages to watch, up to 50."]
    pub urls: ::std::vec::Vec<::std::string::String>,
}
#[doc = "What you are watching for, in plain words. Each change is checked against it and only alerts when it matches; every change is still kept in the history with the verdict. One extra credit per change checked."]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct MonitorPagesTargetResponseDtoGoal(::std::string::String);
impl ::std::ops::Deref for MonitorPagesTargetResponseDtoGoal {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<MonitorPagesTargetResponseDtoGoal> for ::std::string::String {
    fn from(value: MonitorPagesTargetResponseDtoGoal) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for MonitorPagesTargetResponseDtoGoal {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() > 300usize {
            return Err("longer than 300 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for MonitorPagesTargetResponseDtoGoal {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for MonitorPagesTargetResponseDtoGoal {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for MonitorPagesTargetResponseDtoGoal {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "Watch a list of pages for changes to their content."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum MonitorPagesTargetResponseDtoType {
    #[serde(rename = "pages")]
    Pages,
}
impl ::std::fmt::Display for MonitorPagesTargetResponseDtoType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Pages => f.write_str("pages"),
        }
    }
}
impl ::std::str::FromStr for MonitorPagesTargetResponseDtoType {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "pages" => Ok(Self::Pages),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for MonitorPagesTargetResponseDtoType {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for MonitorPagesTargetResponseDtoType {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`MonitorResponseDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct MonitorResponseDto {
    #[serde(rename = "createdAt")]
    pub created_at: ::std::string::String,
    pub email: MonitorResponseDtoEmail,
    pub id: ::std::string::String,
    #[serde(
        rename = "lastCheck",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub last_check: ::std::option::Option<MonitorCheckSummaryDto>,
    #[serde(
        rename = "lastRunAt",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub last_run_at: ::std::option::Option<::std::string::String>,
    pub name: ::std::string::String,
    #[serde(
        rename = "nextRunAt",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub next_run_at: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "pausedReason",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub paused_reason: ::std::option::Option<MonitorResponseDtoPausedReason>,
    #[serde(rename = "retentionDays")]
    pub retention_days: f64,
    pub schedule: MonitorScheduleResponseDto,
    pub status: MonitorResponseDtoStatus,
    pub targets: ::std::vec::Vec<MonitorResponseDtoTargetsItem>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub webhook: ::std::option::Option<MonitorWebhookResponseDto>,
}
#[doc = "`MonitorResponseDtoEmail`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum MonitorResponseDtoEmail {
    #[serde(rename = "off")]
    Off,
    #[serde(rename = "daily")]
    Daily,
}
impl ::std::fmt::Display for MonitorResponseDtoEmail {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Off => f.write_str("off"),
            Self::Daily => f.write_str("daily"),
        }
    }
}
impl ::std::str::FromStr for MonitorResponseDtoEmail {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "off" => Ok(Self::Off),
            "daily" => Ok(Self::Daily),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for MonitorResponseDtoEmail {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for MonitorResponseDtoEmail {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`MonitorResponseDtoPausedReason`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum MonitorResponseDtoPausedReason {
    #[serde(rename = "user")]
    User,
    #[serde(rename = "plan")]
    Plan,
    #[serde(rename = "failing")]
    Failing,
}
impl ::std::fmt::Display for MonitorResponseDtoPausedReason {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::User => f.write_str("user"),
            Self::Plan => f.write_str("plan"),
            Self::Failing => f.write_str("failing"),
        }
    }
}
impl ::std::str::FromStr for MonitorResponseDtoPausedReason {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "user" => Ok(Self::User),
            "plan" => Ok(Self::Plan),
            "failing" => Ok(Self::Failing),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for MonitorResponseDtoPausedReason {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for MonitorResponseDtoPausedReason {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`MonitorResponseDtoStatus`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum MonitorResponseDtoStatus {
    #[serde(rename = "active")]
    Active,
    #[serde(rename = "paused")]
    Paused,
}
impl ::std::fmt::Display for MonitorResponseDtoStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Active => f.write_str("active"),
            Self::Paused => f.write_str("paused"),
        }
    }
}
impl ::std::str::FromStr for MonitorResponseDtoStatus {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "active" => Ok(Self::Active),
            "paused" => Ok(Self::Paused),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for MonitorResponseDtoStatus {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for MonitorResponseDtoStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`MonitorResponseDtoTargetsItem`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum MonitorResponseDtoTargetsItem {
    PagesTargetResponseDto(MonitorPagesTargetResponseDto),
    SiteTargetResponseDto(MonitorSiteTargetResponseDto),
    SearchTargetResponseDto(MonitorSearchTargetResponseDto),
}
impl ::std::convert::From<MonitorPagesTargetResponseDto> for MonitorResponseDtoTargetsItem {
    fn from(value: MonitorPagesTargetResponseDto) -> Self {
        Self::PagesTargetResponseDto(value)
    }
}
impl ::std::convert::From<MonitorSiteTargetResponseDto> for MonitorResponseDtoTargetsItem {
    fn from(value: MonitorSiteTargetResponseDto) -> Self {
        Self::SiteTargetResponseDto(value)
    }
}
impl ::std::convert::From<MonitorSearchTargetResponseDto> for MonitorResponseDtoTargetsItem {
    fn from(value: MonitorSearchTargetResponseDto) -> Self {
        Self::SearchTargetResponseDto(value)
    }
}
#[doc = "`MonitorScheduleDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct MonitorScheduleDto {
    #[doc = "How often to check. The shortest is every 15 minutes."]
    pub every: MonitorScheduleDtoEvery,
}
#[doc = "How often to check. The shortest is every 15 minutes."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum MonitorScheduleDtoEvery {
    #[serde(rename = "15m")]
    X15m,
    #[serde(rename = "30m")]
    X30m,
    #[serde(rename = "1h")]
    X1h,
    #[serde(rename = "2h")]
    X2h,
    #[serde(rename = "6h")]
    X6h,
    #[serde(rename = "12h")]
    X12h,
    #[serde(rename = "1d")]
    X1d,
    #[serde(rename = "7d")]
    X7d,
}
impl ::std::fmt::Display for MonitorScheduleDtoEvery {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::X15m => f.write_str("15m"),
            Self::X30m => f.write_str("30m"),
            Self::X1h => f.write_str("1h"),
            Self::X2h => f.write_str("2h"),
            Self::X6h => f.write_str("6h"),
            Self::X12h => f.write_str("12h"),
            Self::X1d => f.write_str("1d"),
            Self::X7d => f.write_str("7d"),
        }
    }
}
impl ::std::str::FromStr for MonitorScheduleDtoEvery {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "15m" => Ok(Self::X15m),
            "30m" => Ok(Self::X30m),
            "1h" => Ok(Self::X1h),
            "2h" => Ok(Self::X2h),
            "6h" => Ok(Self::X6h),
            "12h" => Ok(Self::X12h),
            "1d" => Ok(Self::X1d),
            "7d" => Ok(Self::X7d),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for MonitorScheduleDtoEvery {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for MonitorScheduleDtoEvery {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`MonitorScheduleResponseDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct MonitorScheduleResponseDto {
    pub every: MonitorScheduleResponseDtoEvery,
}
#[doc = "`MonitorScheduleResponseDtoEvery`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum MonitorScheduleResponseDtoEvery {
    #[serde(rename = "15m")]
    X15m,
    #[serde(rename = "30m")]
    X30m,
    #[serde(rename = "1h")]
    X1h,
    #[serde(rename = "2h")]
    X2h,
    #[serde(rename = "6h")]
    X6h,
    #[serde(rename = "12h")]
    X12h,
    #[serde(rename = "1d")]
    X1d,
    #[serde(rename = "7d")]
    X7d,
}
impl ::std::fmt::Display for MonitorScheduleResponseDtoEvery {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::X15m => f.write_str("15m"),
            Self::X30m => f.write_str("30m"),
            Self::X1h => f.write_str("1h"),
            Self::X2h => f.write_str("2h"),
            Self::X6h => f.write_str("6h"),
            Self::X12h => f.write_str("12h"),
            Self::X1d => f.write_str("1d"),
            Self::X7d => f.write_str("7d"),
        }
    }
}
impl ::std::str::FromStr for MonitorScheduleResponseDtoEvery {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "15m" => Ok(Self::X15m),
            "30m" => Ok(Self::X30m),
            "1h" => Ok(Self::X1h),
            "2h" => Ok(Self::X2h),
            "6h" => Ok(Self::X6h),
            "12h" => Ok(Self::X12h),
            "1d" => Ok(Self::X1d),
            "7d" => Ok(Self::X7d),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for MonitorScheduleResponseDtoEvery {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for MonitorScheduleResponseDtoEvery {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`MonitorSearchTargetDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct MonitorSearchTargetDto {
    #[doc = "ISO 3166 alpha-2 country code to bias results toward a region."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub country: ::std::option::Option<::std::string::String>,
    #[doc = "Drop results from these domains."]
    #[serde(
        rename = "excludeDomains",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub exclude_domains: ::std::vec::Vec<::std::string::String>,
    #[doc = "What you are watching for, in plain words. Each change is checked against it and only alerts when it matches; every change is still kept in the history with the verdict. One extra credit per change checked."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub goal: ::std::option::Option<MonitorSearchTargetDtoGoal>,
    #[doc = "Only return results from these domains."]
    #[serde(
        rename = "includeDomains",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub include_domains: ::std::vec::Vec<::std::string::String>,
    #[doc = "How many top results to look at each time."]
    #[serde(default = "defaults::default_nzu64::<::std::num::NonZeroU64, 10>")]
    pub limit: ::std::num::NonZeroU64,
    #[doc = "What to search the web for."]
    pub query: MonitorSearchTargetDtoQuery,
    #[doc = "Restrict results to a recency window relative to now."]
    #[serde(
        rename = "timeRange",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub time_range: ::std::option::Option<MonitorSearchTargetDtoTimeRange>,
    #[doc = "Run a search on a schedule and report results it has never returned before. Checks at most once an hour."]
    #[serde(rename = "type")]
    pub type_: MonitorSearchTargetDtoType,
}
#[doc = "What you are watching for, in plain words. Each change is checked against it and only alerts when it matches; every change is still kept in the history with the verdict. One extra credit per change checked."]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct MonitorSearchTargetDtoGoal(::std::string::String);
impl ::std::ops::Deref for MonitorSearchTargetDtoGoal {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<MonitorSearchTargetDtoGoal> for ::std::string::String {
    fn from(value: MonitorSearchTargetDtoGoal) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for MonitorSearchTargetDtoGoal {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() > 300usize {
            return Err("longer than 300 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for MonitorSearchTargetDtoGoal {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for MonitorSearchTargetDtoGoal {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for MonitorSearchTargetDtoGoal {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "What to search the web for."]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct MonitorSearchTargetDtoQuery(::std::string::String);
impl ::std::ops::Deref for MonitorSearchTargetDtoQuery {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<MonitorSearchTargetDtoQuery> for ::std::string::String {
    fn from(value: MonitorSearchTargetDtoQuery) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for MonitorSearchTargetDtoQuery {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() > 500usize {
            return Err("longer than 500 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for MonitorSearchTargetDtoQuery {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for MonitorSearchTargetDtoQuery {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for MonitorSearchTargetDtoQuery {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "Restrict results to a recency window relative to now."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum MonitorSearchTargetDtoTimeRange {
    #[serde(rename = "day")]
    Day,
    #[serde(rename = "week")]
    Week,
    #[serde(rename = "month")]
    Month,
    #[serde(rename = "year")]
    Year,
}
impl ::std::fmt::Display for MonitorSearchTargetDtoTimeRange {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Day => f.write_str("day"),
            Self::Week => f.write_str("week"),
            Self::Month => f.write_str("month"),
            Self::Year => f.write_str("year"),
        }
    }
}
impl ::std::str::FromStr for MonitorSearchTargetDtoTimeRange {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "day" => Ok(Self::Day),
            "week" => Ok(Self::Week),
            "month" => Ok(Self::Month),
            "year" => Ok(Self::Year),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for MonitorSearchTargetDtoTimeRange {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for MonitorSearchTargetDtoTimeRange {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "Run a search on a schedule and report results it has never returned before. Checks at most once an hour."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum MonitorSearchTargetDtoType {
    #[serde(rename = "search")]
    Search,
}
impl ::std::fmt::Display for MonitorSearchTargetDtoType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Search => f.write_str("search"),
        }
    }
}
impl ::std::str::FromStr for MonitorSearchTargetDtoType {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "search" => Ok(Self::Search),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for MonitorSearchTargetDtoType {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for MonitorSearchTargetDtoType {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`MonitorSearchTargetResponseDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct MonitorSearchTargetResponseDto {
    #[doc = "ISO 3166 alpha-2 country code to bias results toward a region."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub country: ::std::option::Option<::std::string::String>,
    #[doc = "Drop results from these domains."]
    #[serde(
        rename = "excludeDomains",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub exclude_domains: ::std::vec::Vec<::std::string::String>,
    #[doc = "What you are watching for, in plain words. Each change is checked against it and only alerts when it matches; every change is still kept in the history with the verdict. One extra credit per change checked."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub goal: ::std::option::Option<MonitorSearchTargetResponseDtoGoal>,
    #[doc = "Stable id of this target within the monitor."]
    pub id: ::std::string::String,
    #[doc = "Only return results from these domains."]
    #[serde(
        rename = "includeDomains",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub include_domains: ::std::vec::Vec<::std::string::String>,
    #[doc = "How many top results to look at each time."]
    #[serde(default = "defaults::monitor_search_target_response_dto_limit")]
    pub limit: f64,
    #[doc = "What to search the web for."]
    pub query: MonitorSearchTargetResponseDtoQuery,
    #[doc = "Restrict results to a recency window relative to now."]
    #[serde(
        rename = "timeRange",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub time_range: ::std::option::Option<MonitorSearchTargetResponseDtoTimeRange>,
    #[doc = "Run a search on a schedule and report results it has never returned before. Checks at most once an hour."]
    #[serde(rename = "type")]
    pub type_: MonitorSearchTargetResponseDtoType,
}
#[doc = "What you are watching for, in plain words. Each change is checked against it and only alerts when it matches; every change is still kept in the history with the verdict. One extra credit per change checked."]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct MonitorSearchTargetResponseDtoGoal(::std::string::String);
impl ::std::ops::Deref for MonitorSearchTargetResponseDtoGoal {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<MonitorSearchTargetResponseDtoGoal> for ::std::string::String {
    fn from(value: MonitorSearchTargetResponseDtoGoal) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for MonitorSearchTargetResponseDtoGoal {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() > 300usize {
            return Err("longer than 300 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for MonitorSearchTargetResponseDtoGoal {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for MonitorSearchTargetResponseDtoGoal {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for MonitorSearchTargetResponseDtoGoal {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "What to search the web for."]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct MonitorSearchTargetResponseDtoQuery(::std::string::String);
impl ::std::ops::Deref for MonitorSearchTargetResponseDtoQuery {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<MonitorSearchTargetResponseDtoQuery> for ::std::string::String {
    fn from(value: MonitorSearchTargetResponseDtoQuery) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for MonitorSearchTargetResponseDtoQuery {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() > 500usize {
            return Err("longer than 500 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for MonitorSearchTargetResponseDtoQuery {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for MonitorSearchTargetResponseDtoQuery {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for MonitorSearchTargetResponseDtoQuery {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "Restrict results to a recency window relative to now."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum MonitorSearchTargetResponseDtoTimeRange {
    #[serde(rename = "day")]
    Day,
    #[serde(rename = "week")]
    Week,
    #[serde(rename = "month")]
    Month,
    #[serde(rename = "year")]
    Year,
}
impl ::std::fmt::Display for MonitorSearchTargetResponseDtoTimeRange {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Day => f.write_str("day"),
            Self::Week => f.write_str("week"),
            Self::Month => f.write_str("month"),
            Self::Year => f.write_str("year"),
        }
    }
}
impl ::std::str::FromStr for MonitorSearchTargetResponseDtoTimeRange {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "day" => Ok(Self::Day),
            "week" => Ok(Self::Week),
            "month" => Ok(Self::Month),
            "year" => Ok(Self::Year),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for MonitorSearchTargetResponseDtoTimeRange {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for MonitorSearchTargetResponseDtoTimeRange {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "Run a search on a schedule and report results it has never returned before. Checks at most once an hour."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum MonitorSearchTargetResponseDtoType {
    #[serde(rename = "search")]
    Search,
}
impl ::std::fmt::Display for MonitorSearchTargetResponseDtoType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Search => f.write_str("search"),
        }
    }
}
impl ::std::str::FromStr for MonitorSearchTargetResponseDtoType {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "search" => Ok(Self::Search),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for MonitorSearchTargetResponseDtoType {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for MonitorSearchTargetResponseDtoType {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`MonitorSiteTargetDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct MonitorSiteTargetDto {
    #[doc = "Leave out pages whose path matches one of these patterns."]
    #[serde(
        rename = "excludePaths",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub exclude_paths: ::std::vec::Vec<::std::string::String>,
    #[doc = "What you are watching for, in plain words. Each change is checked against it and only alerts when it matches; every change is still kept in the history with the verdict. One extra credit per change checked."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub goal: ::std::option::Option<MonitorSiteTargetDtoGoal>,
    #[doc = "Only count pages whose path matches one of these patterns."]
    #[serde(
        rename = "includePaths",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub include_paths: ::std::vec::Vec<::std::string::String>,
    #[doc = "The most pages to track. When a site has more, new pages are still found but none are reported as removed."]
    #[serde(default = "defaults::default_nzu64::<::std::num::NonZeroU64, 200>")]
    pub limit: ::std::num::NonZeroU64,
    #[doc = "Read each new page once for its title and opening lines, up to 20 a check, at one credit each. Off reports the address only."]
    #[serde(rename = "readNewPages", default = "defaults::default_bool::<true>")]
    pub read_new_pages: bool,
    #[doc = "Watch a whole site for pages that appear or disappear. Each new page is read once for its title and opening lines."]
    #[serde(rename = "type")]
    pub type_: MonitorSiteTargetDtoType,
    #[doc = "Where the site starts."]
    pub url: ::std::string::String,
}
#[doc = "What you are watching for, in plain words. Each change is checked against it and only alerts when it matches; every change is still kept in the history with the verdict. One extra credit per change checked."]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct MonitorSiteTargetDtoGoal(::std::string::String);
impl ::std::ops::Deref for MonitorSiteTargetDtoGoal {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<MonitorSiteTargetDtoGoal> for ::std::string::String {
    fn from(value: MonitorSiteTargetDtoGoal) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for MonitorSiteTargetDtoGoal {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() > 300usize {
            return Err("longer than 300 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for MonitorSiteTargetDtoGoal {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for MonitorSiteTargetDtoGoal {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for MonitorSiteTargetDtoGoal {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "Watch a whole site for pages that appear or disappear. Each new page is read once for its title and opening lines."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum MonitorSiteTargetDtoType {
    #[serde(rename = "site")]
    Site,
}
impl ::std::fmt::Display for MonitorSiteTargetDtoType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Site => f.write_str("site"),
        }
    }
}
impl ::std::str::FromStr for MonitorSiteTargetDtoType {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "site" => Ok(Self::Site),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for MonitorSiteTargetDtoType {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for MonitorSiteTargetDtoType {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`MonitorSiteTargetResponseDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct MonitorSiteTargetResponseDto {
    #[doc = "Leave out pages whose path matches one of these patterns."]
    #[serde(
        rename = "excludePaths",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub exclude_paths: ::std::vec::Vec<::std::string::String>,
    #[doc = "What you are watching for, in plain words. Each change is checked against it and only alerts when it matches; every change is still kept in the history with the verdict. One extra credit per change checked."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub goal: ::std::option::Option<MonitorSiteTargetResponseDtoGoal>,
    #[doc = "Stable id of this target within the monitor."]
    pub id: ::std::string::String,
    #[doc = "Only count pages whose path matches one of these patterns."]
    #[serde(
        rename = "includePaths",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub include_paths: ::std::vec::Vec<::std::string::String>,
    #[doc = "The most pages to track. When a site has more, new pages are still found but none are reported as removed."]
    #[serde(default = "defaults::monitor_site_target_response_dto_limit")]
    pub limit: f64,
    #[doc = "Read each new page once for its title and opening lines, up to 20 a check, at one credit each. Off reports the address only."]
    #[serde(rename = "readNewPages", default = "defaults::default_bool::<true>")]
    pub read_new_pages: bool,
    #[doc = "Watch a whole site for pages that appear or disappear. Each new page is read once for its title and opening lines."]
    #[serde(rename = "type")]
    pub type_: MonitorSiteTargetResponseDtoType,
    #[doc = "Where the site starts."]
    pub url: ::std::string::String,
}
#[doc = "What you are watching for, in plain words. Each change is checked against it and only alerts when it matches; every change is still kept in the history with the verdict. One extra credit per change checked."]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct MonitorSiteTargetResponseDtoGoal(::std::string::String);
impl ::std::ops::Deref for MonitorSiteTargetResponseDtoGoal {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<MonitorSiteTargetResponseDtoGoal> for ::std::string::String {
    fn from(value: MonitorSiteTargetResponseDtoGoal) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for MonitorSiteTargetResponseDtoGoal {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() > 300usize {
            return Err("longer than 300 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for MonitorSiteTargetResponseDtoGoal {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for MonitorSiteTargetResponseDtoGoal {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for MonitorSiteTargetResponseDtoGoal {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "Watch a whole site for pages that appear or disappear. Each new page is read once for its title and opening lines."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum MonitorSiteTargetResponseDtoType {
    #[serde(rename = "site")]
    Site,
}
impl ::std::fmt::Display for MonitorSiteTargetResponseDtoType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Site => f.write_str("site"),
        }
    }
}
impl ::std::str::FromStr for MonitorSiteTargetResponseDtoType {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "site" => Ok(Self::Site),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for MonitorSiteTargetResponseDtoType {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for MonitorSiteTargetResponseDtoType {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`MonitorWebhookDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct MonitorWebhookDto {
    #[doc = "`change` fires for each page that changed, appeared, or was removed; `completed` fires once per check with the counts. Defaults to both."]
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub events: ::std::vec::Vec<MonitorWebhookDtoEventsItem>,
    #[doc = "Extra headers to send with each callback, e.g. for authentication."]
    #[serde(
        default,
        skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
    )]
    pub headers: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "A shared secret. When set, each callback carries an X-Hydrafetch-Signature header you can verify to prove the request came from us and is not a replay."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub secret: ::std::option::Option<MonitorWebhookDtoSecret>,
    #[doc = "The URL to POST events to. Must be a public http(s) URL; private, loopback, and link-local addresses are rejected."]
    pub url: ::std::string::String,
}
#[doc = "`MonitorWebhookDtoEventsItem`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum MonitorWebhookDtoEventsItem {
    #[serde(rename = "change")]
    Change,
    #[serde(rename = "completed")]
    Completed,
}
impl ::std::fmt::Display for MonitorWebhookDtoEventsItem {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Change => f.write_str("change"),
            Self::Completed => f.write_str("completed"),
        }
    }
}
impl ::std::str::FromStr for MonitorWebhookDtoEventsItem {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "change" => Ok(Self::Change),
            "completed" => Ok(Self::Completed),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for MonitorWebhookDtoEventsItem {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for MonitorWebhookDtoEventsItem {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "A shared secret. When set, each callback carries an X-Hydrafetch-Signature header you can verify to prove the request came from us and is not a replay."]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct MonitorWebhookDtoSecret(::std::string::String);
impl ::std::ops::Deref for MonitorWebhookDtoSecret {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<MonitorWebhookDtoSecret> for ::std::string::String {
    fn from(value: MonitorWebhookDtoSecret) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for MonitorWebhookDtoSecret {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() > 256usize {
            return Err("longer than 256 characters".into());
        }
        if value.chars().count() < 16usize {
            return Err("shorter than 16 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for MonitorWebhookDtoSecret {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for MonitorWebhookDtoSecret {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for MonitorWebhookDtoSecret {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "`MonitorWebhookResponseDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct MonitorWebhookResponseDto {
    pub events: ::std::vec::Vec<MonitorWebhookResponseDtoEventsItem>,
    pub url: ::std::string::String,
}
#[doc = "`MonitorWebhookResponseDtoEventsItem`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum MonitorWebhookResponseDtoEventsItem {
    #[serde(rename = "change")]
    Change,
    #[serde(rename = "completed")]
    Completed,
}
impl ::std::fmt::Display for MonitorWebhookResponseDtoEventsItem {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Change => f.write_str("change"),
            Self::Completed => f.write_str("completed"),
        }
    }
}
impl ::std::str::FromStr for MonitorWebhookResponseDtoEventsItem {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "change" => Ok(Self::Change),
            "completed" => Ok(Self::Completed),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for MonitorWebhookResponseDtoEventsItem {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for MonitorWebhookResponseDtoEventsItem {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`NewsRequestDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct NewsRequestDto {
    #[doc = "ISO 3166 alpha-2 country code to lean results toward that edition."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub country: ::std::option::Option<::std::string::String>,
    #[doc = "Drop articles from these sites."]
    #[serde(
        rename = "excludeDomains",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub exclude_domains: ::std::vec::Vec<::std::string::String>,
    #[doc = "Only return articles from these sites."]
    #[serde(
        rename = "includeDomains",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub include_domains: ::std::vec::Vec<::std::string::String>,
    #[doc = "How many articles to return, newest first."]
    #[serde(default = "defaults::default_nzu64::<::std::num::NonZeroU64, 10>")]
    pub limit: ::std::num::NonZeroU64,
    #[doc = "Accept a recent answer to the same search no older than this many milliseconds. Leave it out to accept answers up to 5 minutes old for `hour`, 15 for `day` and 30 for `week` or `month`. `0` always searches fresh."]
    #[serde(
        rename = "maxAge",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub max_age: ::std::option::Option<u64>,
    #[doc = "What to find news about."]
    pub query: NewsRequestDtoQuery,
    #[doc = "How to scrape each result when scrapeResults is on. Same options as a single scrape."]
    #[serde(
        rename = "scrapeOptions",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub scrape_options: ::std::option::Option<ScrapeOptionsDto>,
    #[doc = "When true, each article also comes back with its page read and returned as clean data, at 1 additional credit per article read."]
    #[serde(
        rename = "scrapeResults",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub scrape_results: ::std::option::Option<bool>,
    #[doc = "Only articles published within this window before now."]
    #[serde(
        rename = "timeRange",
        default = "defaults::news_request_dto_time_range"
    )]
    pub time_range: NewsRequestDtoTimeRange,
}
#[doc = "What to find news about."]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct NewsRequestDtoQuery(::std::string::String);
impl ::std::ops::Deref for NewsRequestDtoQuery {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<NewsRequestDtoQuery> for ::std::string::String {
    fn from(value: NewsRequestDtoQuery) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for NewsRequestDtoQuery {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() > 500usize {
            return Err("longer than 500 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for NewsRequestDtoQuery {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for NewsRequestDtoQuery {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for NewsRequestDtoQuery {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "Only articles published within this window before now."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum NewsRequestDtoTimeRange {
    #[serde(rename = "hour")]
    Hour,
    #[serde(rename = "day")]
    Day,
    #[serde(rename = "week")]
    Week,
    #[serde(rename = "month")]
    Month,
}
impl ::std::fmt::Display for NewsRequestDtoTimeRange {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Hour => f.write_str("hour"),
            Self::Day => f.write_str("day"),
            Self::Week => f.write_str("week"),
            Self::Month => f.write_str("month"),
        }
    }
}
impl ::std::str::FromStr for NewsRequestDtoTimeRange {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "hour" => Ok(Self::Hour),
            "day" => Ok(Self::Day),
            "week" => Ok(Self::Week),
            "month" => Ok(Self::Month),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for NewsRequestDtoTimeRange {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for NewsRequestDtoTimeRange {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::default::Default for NewsRequestDtoTimeRange {
    fn default() -> Self {
        NewsRequestDtoTimeRange::Week
    }
}
#[doc = "`NewsResponseDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct NewsResponseDto {
    pub data: NewsResultDto,
    pub meta: WebResponseMeta,
}
#[doc = "`NewsResultDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct NewsResultDto {
    #[doc = "The query you searched."]
    pub query: ::std::string::String,
    #[doc = "Articles, newest first."]
    pub results: ::std::vec::Vec<NewsResultItemDto>,
    #[doc = "`ok` when articles were found, `no_results` when none matched in the window. If news cannot be searched at all, the request fails with 503 rather than returning an empty list."]
    pub status: NewsResultDtoStatus,
}
#[doc = "`ok` when articles were found, `no_results` when none matched in the window. If news cannot be searched at all, the request fails with 503 rather than returning an empty list."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum NewsResultDtoStatus {
    #[serde(rename = "ok")]
    Ok,
    #[serde(rename = "no_results")]
    NoResults,
}
impl ::std::fmt::Display for NewsResultDtoStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Ok => f.write_str("ok"),
            Self::NoResults => f.write_str("no_results"),
        }
    }
}
impl ::std::str::FromStr for NewsResultDtoStatus {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "ok" => Ok(Self::Ok),
            "no_results" => Ok(Self::NoResults),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for NewsResultDtoStatus {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for NewsResultDtoStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`NewsResultItemDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct NewsResultItemDto {
    #[doc = "The article read as clean data, or null when `scrapeResults` is off or the page could not be read."]
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub data: ::std::option::Option<WebScrapeDataDto>,
    #[doc = "When it was published. Exact when the listing gives a time, otherwise worked out from its stated age, such as 2 days ago."]
    #[serde(rename = "publishedAt")]
    pub published_at: ::std::string::String,
    #[doc = "A short summary of the article."]
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub snippet: ::std::option::Option<::std::string::String>,
    #[doc = "The outlet that published it."]
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub source: ::std::option::Option<::std::string::String>,
    #[doc = "The headline."]
    pub title: ::std::string::String,
    #[doc = "The article's address on the publisher's own site."]
    pub url: ::std::string::String,
}
#[doc = "`ResultFeedbackDataDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct ResultFeedbackDataDto {
    pub id: ::std::string::String,
    pub rating: ResultFeedbackDataDtoRating,
    #[serde(rename = "requestId")]
    pub request_id: ::std::string::String,
}
#[doc = "`ResultFeedbackDataDtoRating`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum ResultFeedbackDataDtoRating {
    #[serde(rename = "good")]
    Good,
    #[serde(rename = "bad")]
    Bad,
}
impl ::std::fmt::Display for ResultFeedbackDataDtoRating {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Good => f.write_str("good"),
            Self::Bad => f.write_str("bad"),
        }
    }
}
impl ::std::str::FromStr for ResultFeedbackDataDtoRating {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "good" => Ok(Self::Good),
            "bad" => Ok(Self::Bad),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ResultFeedbackDataDtoRating {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ResultFeedbackDataDtoRating {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`ResultFeedbackDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct ResultFeedbackDto {
    #[doc = "More detail, in your own words."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub note: ::std::option::Option<ResultFeedbackDtoNote>,
    #[doc = "Whether the result was accurate."]
    pub rating: ResultFeedbackDtoRating,
    #[doc = "What was wrong, for a bad rating."]
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub reasons: ::std::vec::Vec<ResultFeedbackDtoReasonsItem>,
    #[doc = "The request being rated: the X-Request-Id response header, or usage.requestId from an MCP tool. Give this or url."]
    #[serde(
        rename = "requestId",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub request_id: ::std::option::Option<::std::string::String>,
    #[doc = "The URL that was read, when the request id is not to hand. Rates the latest request for it in the last 24 hours."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub url: ::std::option::Option<::std::string::String>,
}
#[doc = "More detail, in your own words."]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct ResultFeedbackDtoNote(::std::string::String);
impl ::std::ops::Deref for ResultFeedbackDtoNote {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ResultFeedbackDtoNote> for ::std::string::String {
    fn from(value: ResultFeedbackDtoNote) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for ResultFeedbackDtoNote {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() > 500usize {
            return Err("longer than 500 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for ResultFeedbackDtoNote {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ResultFeedbackDtoNote {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for ResultFeedbackDtoNote {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "Whether the result was accurate."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum ResultFeedbackDtoRating {
    #[serde(rename = "good")]
    Good,
    #[serde(rename = "bad")]
    Bad,
}
impl ::std::fmt::Display for ResultFeedbackDtoRating {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Good => f.write_str("good"),
            Self::Bad => f.write_str("bad"),
        }
    }
}
impl ::std::str::FromStr for ResultFeedbackDtoRating {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "good" => Ok(Self::Good),
            "bad" => Ok(Self::Bad),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ResultFeedbackDtoRating {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ResultFeedbackDtoRating {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`ResultFeedbackDtoReasonsItem`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum ResultFeedbackDtoReasonsItem {
    #[serde(rename = "missing_content")]
    MissingContent,
    #[serde(rename = "wrong_content")]
    WrongContent,
    #[serde(rename = "blocked")]
    Blocked,
    #[serde(rename = "slow")]
    Slow,
    #[serde(rename = "formatting")]
    Formatting,
    #[serde(rename = "other")]
    Other,
}
impl ::std::fmt::Display for ResultFeedbackDtoReasonsItem {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::MissingContent => f.write_str("missing_content"),
            Self::WrongContent => f.write_str("wrong_content"),
            Self::Blocked => f.write_str("blocked"),
            Self::Slow => f.write_str("slow"),
            Self::Formatting => f.write_str("formatting"),
            Self::Other => f.write_str("other"),
        }
    }
}
impl ::std::str::FromStr for ResultFeedbackDtoReasonsItem {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "missing_content" => Ok(Self::MissingContent),
            "wrong_content" => Ok(Self::WrongContent),
            "blocked" => Ok(Self::Blocked),
            "slow" => Ok(Self::Slow),
            "formatting" => Ok(Self::Formatting),
            "other" => Ok(Self::Other),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ResultFeedbackDtoReasonsItem {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ResultFeedbackDtoReasonsItem {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`ResultFeedbackResponseDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct ResultFeedbackResponseDto {
    pub data: ResultFeedbackDataDto,
    pub meta: WebResponseMeta,
}
#[doc = "`ScrapeFormatRequestDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct ScrapeFormatRequestDto {
    #[doc = "Return a job id immediately instead of waiting for the result. Poll GET /v1/web/scrape/{id}. Opt in only: a synchronous call never degrades to a job id on its own, so you get a page or an error, not two response shapes."]
    #[serde(
        rename = "async",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub async_: ::std::option::Option<bool>,
    #[doc = "Remove ads and tracking elements. Default true."]
    #[serde(
        rename = "blockAds",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub block_ads: ::std::option::Option<bool>,
    #[doc = "Request body, sent verbatim. Only used when `method` is POST. Set the content type yourself via `headers`; nothing is assumed about the format."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub body: ::std::option::Option<ScrapeFormatRequestDtoBody>,
    #[doc = "Only serve from cache. If there is no fresh cached copy, return 404 instead of fetching."]
    #[serde(
        rename = "cacheOnly",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cache_only: ::std::option::Option<bool>,
    #[doc = "Remove cookie and consent banners. Default true. Set false to keep them; a banner the site adds with scripts after load is kept only when the page is rendered."]
    #[serde(
        rename = "dismissCookies",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub dismiss_cookies: ::std::option::Option<bool>,
    #[doc = "Close newsletter and promotion popups when the page is rendered. Default true. Set false to keep them."]
    #[serde(
        rename = "dismissPopups",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub dismiss_popups: ::std::option::Option<bool>,
    #[doc = "CSS selectors to strip before extraction."]
    #[serde(
        rename = "excludeTags",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub exclude_tags: ::std::vec::Vec<::std::string::String>,
    #[doc = "Extra request headers to send when fetching the page."]
    #[serde(
        default,
        skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
    )]
    pub headers: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "Keep inline links in the markdown. By default links are kept wherever the page text carries them. Set true to keep them on every page, or false for the densest prose."]
    #[serde(
        rename = "includeLinks",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub include_links: ::std::option::Option<bool>,
    #[doc = "CSS selectors to keep. When set, only matching elements are considered."]
    #[serde(
        rename = "includeTags",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub include_tags: ::std::vec::Vec<::std::string::String>,
    #[doc = "Fetch the page as if from this country and with these preferred languages, for sites that change prices or content by region."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub location: ::std::option::Option<LocationDto>,
    #[doc = "Serve from cache if a capture of this URL is younger than this many milliseconds. Omit for the default window, two days for a page and one hour for a feed; 0 always fetches fresh. Capped at 7 days."]
    #[serde(
        rename = "maxAge",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub max_age: ::std::option::Option<i64>,
    #[doc = "HTTP method to fetch the URL with. Use POST for endpoints that only answer a POST, such as JSON and GraphQL APIs. Defaults to GET."]
    #[serde(default = "defaults::scrape_format_request_dto_method")]
    pub method: ScrapeFormatRequestDtoMethod,
    #[doc = "Render the page as a phone would see it: a phone-sized screen, touch and a mobile browser identity. Use it for sites that serve different content to phones."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub mobile: ::std::option::Option<bool>,
    #[doc = "Return only the main content, dropping nav/boilerplate. Default true."]
    #[serde(
        rename = "onlyMainContent",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub only_main_content: ::std::option::Option<bool>,
    #[doc = "Preserve document structure (headings, lists, tables) over prose density — good for marketing and service pages. Default off."]
    #[serde(
        rename = "preferStructure",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub prefer_structure: ::std::option::Option<bool>,
    #[doc = "Strip inline base64 images from the output. Default true."]
    #[serde(
        rename = "removeBase64Images",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub remove_base64_images: ::std::option::Option<bool>,
    #[doc = "Always read the page in a browser, as a visitor sees it once its scripts have run. Default false: the page is read in a browser only when its HTML is not enough. Combine with dismissCookies and dismissPopups set to false to keep what scripts add after load."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub render: ::std::option::Option<bool>,
    #[doc = "Persist the capture for later re-extraction. Default true."]
    #[serde(
        rename = "storeInCache",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub store_in_cache: ::std::option::Option<bool>,
    #[doc = "Overall time budget for the request, in milliseconds."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub timeout: ::std::option::Option<i64>,
    #[doc = "The URL to scrape. Must be http(s); a bare domain such as example.com is read over https."]
    pub url: ::std::string::String,
    #[doc = "Extra milliseconds to let the page settle before capture."]
    #[serde(
        rename = "waitFor",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub wait_for: ::std::option::Option<i64>,
    #[doc = "A CSS selector to wait for before capture. The page is rendered in a browser and read once an element matching it exists, or when the time budget runs out, in which case the result says the element never appeared."]
    #[serde(
        rename = "waitForSelector",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub wait_for_selector: ::std::option::Option<ScrapeFormatRequestDtoWaitForSelector>,
}
#[doc = "Request body, sent verbatim. Only used when `method` is POST. Set the content type yourself via `headers`; nothing is assumed about the format."]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct ScrapeFormatRequestDtoBody(::std::string::String);
impl ::std::ops::Deref for ScrapeFormatRequestDtoBody {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ScrapeFormatRequestDtoBody> for ::std::string::String {
    fn from(value: ScrapeFormatRequestDtoBody) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for ScrapeFormatRequestDtoBody {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() > 65536usize {
            return Err("longer than 65536 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for ScrapeFormatRequestDtoBody {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ScrapeFormatRequestDtoBody {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for ScrapeFormatRequestDtoBody {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "HTTP method to fetch the URL with. Use POST for endpoints that only answer a POST, such as JSON and GraphQL APIs. Defaults to GET."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum ScrapeFormatRequestDtoMethod {
    #[serde(rename = "GET")]
    Get,
    #[serde(rename = "POST")]
    Post,
}
impl ::std::fmt::Display for ScrapeFormatRequestDtoMethod {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Get => f.write_str("GET"),
            Self::Post => f.write_str("POST"),
        }
    }
}
impl ::std::str::FromStr for ScrapeFormatRequestDtoMethod {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "GET" => Ok(Self::Get),
            "POST" => Ok(Self::Post),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ScrapeFormatRequestDtoMethod {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ScrapeFormatRequestDtoMethod {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::default::Default for ScrapeFormatRequestDtoMethod {
    fn default() -> Self {
        ScrapeFormatRequestDtoMethod::Get
    }
}
#[doc = "A CSS selector to wait for before capture. The page is rendered in a browser and read once an element matching it exists, or when the time budget runs out, in which case the result says the element never appeared."]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct ScrapeFormatRequestDtoWaitForSelector(::std::string::String);
impl ::std::ops::Deref for ScrapeFormatRequestDtoWaitForSelector {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ScrapeFormatRequestDtoWaitForSelector> for ::std::string::String {
    fn from(value: ScrapeFormatRequestDtoWaitForSelector) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for ScrapeFormatRequestDtoWaitForSelector {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() > 500usize {
            return Err("longer than 500 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for ScrapeFormatRequestDtoWaitForSelector {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ScrapeFormatRequestDtoWaitForSelector {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for ScrapeFormatRequestDtoWaitForSelector {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "`ScrapeOptionsDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct ScrapeOptionsDto {
    #[doc = "Remove ads and tracking elements. Default true."]
    #[serde(
        rename = "blockAds",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub block_ads: ::std::option::Option<bool>,
    #[doc = "Remove cookie and consent banners. Default true. Set false to keep them; a banner the site adds with scripts after load is kept only when the page is rendered."]
    #[serde(
        rename = "dismissCookies",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub dismiss_cookies: ::std::option::Option<bool>,
    #[doc = "Close newsletter and promotion popups when the page is rendered. Default true. Set false to keep them."]
    #[serde(
        rename = "dismissPopups",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub dismiss_popups: ::std::option::Option<bool>,
    #[doc = "CSS selectors to strip before extraction."]
    #[serde(
        rename = "excludeTags",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub exclude_tags: ::std::vec::Vec<::std::string::String>,
    #[doc = "What to return per page. Omit for Markdown only."]
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub formats: ::std::vec::Vec<ScrapeOptionsDtoFormatsItem>,
    #[doc = "Extra request headers to send when fetching each page."]
    #[serde(
        default,
        skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
    )]
    pub headers: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "Keep inline links in the markdown. By default links are kept wherever the page text carries them. Set true to keep them on every page, or false for the densest prose."]
    #[serde(
        rename = "includeLinks",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub include_links: ::std::option::Option<bool>,
    #[doc = "CSS selectors to keep."]
    #[serde(
        rename = "includeTags",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub include_tags: ::std::vec::Vec<::std::string::String>,
    #[doc = "Fetch the page as if from this country and with these preferred languages, for sites that change prices or content by region."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub location: ::std::option::Option<LocationDto>,
    #[doc = "Serve a page from cache if younger than this many milliseconds."]
    #[serde(
        rename = "maxAge",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub max_age: ::std::option::Option<i64>,
    #[doc = "Render the page as a phone would see it: a phone-sized screen, touch and a mobile browser identity. Use it for sites that serve different content to phones."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub mobile: ::std::option::Option<bool>,
    #[doc = "Return only the main content, dropping boilerplate. Default true."]
    #[serde(
        rename = "onlyMainContent",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub only_main_content: ::std::option::Option<bool>,
    #[doc = "Preserve document structure over prose density. Default off."]
    #[serde(
        rename = "preferStructure",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub prefer_structure: ::std::option::Option<bool>,
    #[doc = "Strip inline base64 images. Default true."]
    #[serde(
        rename = "removeBase64Images",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub remove_base64_images: ::std::option::Option<bool>,
    #[doc = "Always read the page in a browser, as a visitor sees it once its scripts have run. Default false: the page is read in a browser only when its HTML is not enough. Combine with dismissCookies and dismissPopups set to false to keep what scripts add after load."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub render: ::std::option::Option<bool>,
    #[doc = "Per-page time budget, in milliseconds."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub timeout: ::std::option::Option<i64>,
    #[doc = "Extra milliseconds to let the page settle before capture."]
    #[serde(
        rename = "waitFor",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub wait_for: ::std::option::Option<i64>,
    #[doc = "A CSS selector to wait for before capture. The page is rendered in a browser and read once an element matching it exists, or when the time budget runs out, in which case the result says the element never appeared."]
    #[serde(
        rename = "waitForSelector",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub wait_for_selector: ::std::option::Option<ScrapeOptionsDtoWaitForSelector>,
}
#[doc = "`ScrapeOptionsDtoFormatsItem`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum ScrapeOptionsDtoFormatsItem {
    #[serde(rename = "markdown")]
    Markdown,
    #[serde(rename = "html")]
    Html,
    #[serde(rename = "rawHtml")]
    RawHtml,
    #[serde(rename = "links")]
    Links,
    #[serde(rename = "structured")]
    Structured,
}
impl ::std::fmt::Display for ScrapeOptionsDtoFormatsItem {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Markdown => f.write_str("markdown"),
            Self::Html => f.write_str("html"),
            Self::RawHtml => f.write_str("rawHtml"),
            Self::Links => f.write_str("links"),
            Self::Structured => f.write_str("structured"),
        }
    }
}
impl ::std::str::FromStr for ScrapeOptionsDtoFormatsItem {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "markdown" => Ok(Self::Markdown),
            "html" => Ok(Self::Html),
            "rawHtml" => Ok(Self::RawHtml),
            "links" => Ok(Self::Links),
            "structured" => Ok(Self::Structured),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ScrapeOptionsDtoFormatsItem {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ScrapeOptionsDtoFormatsItem {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "A CSS selector to wait for before capture. The page is rendered in a browser and read once an element matching it exists, or when the time budget runs out, in which case the result says the element never appeared."]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct ScrapeOptionsDtoWaitForSelector(::std::string::String);
impl ::std::ops::Deref for ScrapeOptionsDtoWaitForSelector {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ScrapeOptionsDtoWaitForSelector> for ::std::string::String {
    fn from(value: ScrapeOptionsDtoWaitForSelector) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for ScrapeOptionsDtoWaitForSelector {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() > 500usize {
            return Err("longer than 500 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for ScrapeOptionsDtoWaitForSelector {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ScrapeOptionsDtoWaitForSelector {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for ScrapeOptionsDtoWaitForSelector {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "`ScrapeRequestDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct ScrapeRequestDto {
    #[doc = "Return a job id immediately instead of waiting for the result. Poll GET /v1/web/scrape/{id}. Opt in only: a synchronous call never degrades to a job id on its own, so you get a page or an error, not two response shapes."]
    #[serde(
        rename = "async",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub async_: ::std::option::Option<bool>,
    #[doc = "Remove ads and tracking elements. Default true."]
    #[serde(
        rename = "blockAds",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub block_ads: ::std::option::Option<bool>,
    #[doc = "Request body, sent verbatim. Only used when `method` is POST. Set the content type yourself via `headers`; nothing is assumed about the format."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub body: ::std::option::Option<ScrapeRequestDtoBody>,
    #[doc = "Only serve from cache. If there is no fresh cached copy, return 404 instead of fetching."]
    #[serde(
        rename = "cacheOnly",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cache_only: ::std::option::Option<bool>,
    #[doc = "Remove cookie and consent banners. Default true. Set false to keep them; a banner the site adds with scripts after load is kept only when the page is rendered."]
    #[serde(
        rename = "dismissCookies",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub dismiss_cookies: ::std::option::Option<bool>,
    #[doc = "Close newsletter and promotion popups when the page is rendered. Default true. Set false to keep them."]
    #[serde(
        rename = "dismissPopups",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub dismiss_popups: ::std::option::Option<bool>,
    #[doc = "CSS selectors to strip before extraction."]
    #[serde(
        rename = "excludeTags",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub exclude_tags: ::std::vec::Vec<::std::string::String>,
    #[doc = "What to return. Omit for Markdown only. `structured` is the page's own data (no LLM, cheapest); `summary` and `json` are LLM-backed and cost more."]
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub formats: ::std::vec::Vec<ScrapeRequestDtoFormatsItem>,
    #[doc = "Extra request headers to send when fetching the page."]
    #[serde(
        default,
        skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
    )]
    pub headers: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "Keep inline links in the markdown. By default links are kept wherever the page text carries them. Set true to keep them on every page, or false for the densest prose."]
    #[serde(
        rename = "includeLinks",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub include_links: ::std::option::Option<bool>,
    #[doc = "CSS selectors to keep. When set, only matching elements are considered."]
    #[serde(
        rename = "includeTags",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub include_tags: ::std::vec::Vec<::std::string::String>,
    #[doc = "Schema and/or prompt for the `json` format. One is required when `json` is requested."]
    #[serde(
        rename = "jsonOptions",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub json_options: ::std::option::Option<JsonOptionsDto>,
    #[doc = "Fetch the page as if from this country and with these preferred languages, for sites that change prices or content by region."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub location: ::std::option::Option<LocationDto>,
    #[doc = "Serve from cache if a capture of this URL is younger than this many milliseconds. Omit for the default window, two days for a page and one hour for a feed; 0 always fetches fresh. Capped at 7 days."]
    #[serde(
        rename = "maxAge",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub max_age: ::std::option::Option<f64>,
    #[doc = "HTTP method to fetch the URL with. Use POST for endpoints that only answer a POST, such as JSON and GraphQL APIs. Defaults to GET."]
    #[serde(default = "defaults::scrape_request_dto_method")]
    pub method: ScrapeRequestDtoMethod,
    #[doc = "Render the page as a phone would see it: a phone-sized screen, touch and a mobile browser identity. Use it for sites that serve different content to phones."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub mobile: ::std::option::Option<bool>,
    #[doc = "Return only the main content, dropping nav/boilerplate. Default true."]
    #[serde(
        rename = "onlyMainContent",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub only_main_content: ::std::option::Option<bool>,
    #[doc = "Preserve document structure (headings, lists, tables) over prose density — good for marketing and service pages. Default off."]
    #[serde(
        rename = "preferStructure",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub prefer_structure: ::std::option::Option<bool>,
    #[doc = "Strip inline base64 images from the output. Default true."]
    #[serde(
        rename = "removeBase64Images",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub remove_base64_images: ::std::option::Option<bool>,
    #[doc = "Always read the page in a browser, as a visitor sees it once its scripts have run. Default false: the page is read in a browser only when its HTML is not enough. Combine with dismissCookies and dismissPopups set to false to keep what scripts add after load."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub render: ::std::option::Option<bool>,
    #[doc = "Persist the capture for later re-extraction. Default true."]
    #[serde(
        rename = "storeInCache",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub store_in_cache: ::std::option::Option<bool>,
    #[doc = "Overall time budget for the request, in milliseconds."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub timeout: ::std::option::Option<f64>,
    #[doc = "The URL to scrape. Must be http(s); a bare domain such as example.com is read over https."]
    pub url: ::std::string::String,
    #[doc = "Extra milliseconds to let the page settle before capture."]
    #[serde(
        rename = "waitFor",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub wait_for: ::std::option::Option<f64>,
    #[doc = "A CSS selector to wait for before capture. The page is rendered in a browser and read once an element matching it exists, or when the time budget runs out, in which case the result says the element never appeared."]
    #[serde(
        rename = "waitForSelector",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub wait_for_selector: ::std::option::Option<ScrapeRequestDtoWaitForSelector>,
}
#[doc = "Request body, sent verbatim. Only used when `method` is POST. Set the content type yourself via `headers`; nothing is assumed about the format."]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct ScrapeRequestDtoBody(::std::string::String);
impl ::std::ops::Deref for ScrapeRequestDtoBody {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ScrapeRequestDtoBody> for ::std::string::String {
    fn from(value: ScrapeRequestDtoBody) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for ScrapeRequestDtoBody {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() > 65536usize {
            return Err("longer than 65536 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for ScrapeRequestDtoBody {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ScrapeRequestDtoBody {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for ScrapeRequestDtoBody {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "`ScrapeRequestDtoFormatsItem`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum ScrapeRequestDtoFormatsItem {
    #[serde(rename = "markdown")]
    Markdown,
    #[serde(rename = "html")]
    Html,
    #[serde(rename = "rawHtml")]
    RawHtml,
    #[serde(rename = "links")]
    Links,
    #[serde(rename = "structured")]
    Structured,
    #[serde(rename = "summary")]
    Summary,
    #[serde(rename = "json")]
    Json,
    #[serde(rename = "brand")]
    Brand,
}
impl ::std::fmt::Display for ScrapeRequestDtoFormatsItem {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Markdown => f.write_str("markdown"),
            Self::Html => f.write_str("html"),
            Self::RawHtml => f.write_str("rawHtml"),
            Self::Links => f.write_str("links"),
            Self::Structured => f.write_str("structured"),
            Self::Summary => f.write_str("summary"),
            Self::Json => f.write_str("json"),
            Self::Brand => f.write_str("brand"),
        }
    }
}
impl ::std::str::FromStr for ScrapeRequestDtoFormatsItem {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "markdown" => Ok(Self::Markdown),
            "html" => Ok(Self::Html),
            "rawHtml" => Ok(Self::RawHtml),
            "links" => Ok(Self::Links),
            "structured" => Ok(Self::Structured),
            "summary" => Ok(Self::Summary),
            "json" => Ok(Self::Json),
            "brand" => Ok(Self::Brand),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ScrapeRequestDtoFormatsItem {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ScrapeRequestDtoFormatsItem {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "HTTP method to fetch the URL with. Use POST for endpoints that only answer a POST, such as JSON and GraphQL APIs. Defaults to GET."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum ScrapeRequestDtoMethod {
    #[serde(rename = "GET")]
    Get,
    #[serde(rename = "POST")]
    Post,
}
impl ::std::fmt::Display for ScrapeRequestDtoMethod {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Get => f.write_str("GET"),
            Self::Post => f.write_str("POST"),
        }
    }
}
impl ::std::str::FromStr for ScrapeRequestDtoMethod {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "GET" => Ok(Self::Get),
            "POST" => Ok(Self::Post),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ScrapeRequestDtoMethod {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ScrapeRequestDtoMethod {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::default::Default for ScrapeRequestDtoMethod {
    fn default() -> Self {
        ScrapeRequestDtoMethod::Get
    }
}
#[doc = "A CSS selector to wait for before capture. The page is rendered in a browser and read once an element matching it exists, or when the time budget runs out, in which case the result says the element never appeared."]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct ScrapeRequestDtoWaitForSelector(::std::string::String);
impl ::std::ops::Deref for ScrapeRequestDtoWaitForSelector {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ScrapeRequestDtoWaitForSelector> for ::std::string::String {
    fn from(value: ScrapeRequestDtoWaitForSelector) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for ScrapeRequestDtoWaitForSelector {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() > 500usize {
            return Err("longer than 500 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for ScrapeRequestDtoWaitForSelector {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ScrapeRequestDtoWaitForSelector {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for ScrapeRequestDtoWaitForSelector {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "`ScrapeResponseDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct ScrapeResponseDto {
    pub data: WebScrapeDataDto,
    pub meta: WebResponseMeta,
}
#[doc = "`ScrapeStatusResponseDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct ScrapeStatusResponseDto {
    #[doc = "Present when completed."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub data: ::std::option::Option<WebScrapeDataDto>,
    #[doc = "Present when the job failed."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    pub meta: WebResponseMeta,
    #[doc = "Job state."]
    pub status: ScrapeStatusResponseDtoStatus,
}
#[doc = "Job state."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum ScrapeStatusResponseDtoStatus {
    #[serde(rename = "waiting")]
    Waiting,
    #[serde(rename = "active")]
    Active,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "failed")]
    Failed,
}
impl ::std::fmt::Display for ScrapeStatusResponseDtoStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Waiting => f.write_str("waiting"),
            Self::Active => f.write_str("active"),
            Self::Completed => f.write_str("completed"),
            Self::Failed => f.write_str("failed"),
        }
    }
}
impl ::std::str::FromStr for ScrapeStatusResponseDtoStatus {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "waiting" => Ok(Self::Waiting),
            "active" => Ok(Self::Active),
            "completed" => Ok(Self::Completed),
            "failed" => Ok(Self::Failed),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ScrapeStatusResponseDtoStatus {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ScrapeStatusResponseDtoStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`ScreenshotRequestDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct ScreenshotRequestDto {
    #[doc = "Accept cookie and consent banners before the capture. Default true. Set false to capture them."]
    #[serde(
        rename = "dismissCookies",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub dismiss_cookies: ::std::option::Option<bool>,
    #[doc = "Clear popups and overlays covering the page before the capture. Default true. Set false to capture them."]
    #[serde(
        rename = "dismissPopups",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub dismiss_popups: ::std::option::Option<bool>,
    #[doc = "Capture the entire scrollable page instead of just the viewport. Default off."]
    #[serde(
        rename = "fullPage",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub full_page: ::std::option::Option<bool>,
    #[doc = "Reuse a stored screenshot if it is younger than this many milliseconds. Defaults to 7 days, so a repeated request returns the stored PNG with `cached: true` without re-rendering — which also means it returns immediately and does not apply `waitFor`. Pass 0 to force a fresh capture."]
    #[serde(
        rename = "maxAge",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub max_age: ::std::option::Option<u64>,
    #[doc = "Overall time budget for the request, in milliseconds."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub timeout: ::std::option::Option<i64>,
    #[doc = "The URL to screenshot. Must be http(s)."]
    pub url: ::std::string::String,
    #[doc = "Screen size to render at. Defaults to desktop (1920x1080). Ignored when width/height are given explicitly."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub viewport: ::std::option::Option<ScreenshotRequestDtoViewport>,
    #[doc = "Exact viewport height in pixels. Overrides `viewport`. With fullPage the capture still extends to the full page height."]
    #[serde(
        rename = "viewportHeight",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub viewport_height: ::std::option::Option<i64>,
    #[doc = "Exact viewport width in pixels. Overrides `viewport`."]
    #[serde(
        rename = "viewportWidth",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub viewport_width: ::std::option::Option<i64>,
    #[doc = "Extra milliseconds to let the page settle before capture."]
    #[serde(
        rename = "waitFor",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub wait_for: ::std::option::Option<i64>,
}
#[doc = "Screen size to render at. Defaults to desktop (1920x1080). Ignored when width/height are given explicitly."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum ScreenshotRequestDtoViewport {
    #[serde(rename = "desktop")]
    Desktop,
    #[serde(rename = "laptop")]
    Laptop,
    #[serde(rename = "tablet")]
    Tablet,
    #[serde(rename = "mobile")]
    Mobile,
}
impl ::std::fmt::Display for ScreenshotRequestDtoViewport {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Desktop => f.write_str("desktop"),
            Self::Laptop => f.write_str("laptop"),
            Self::Tablet => f.write_str("tablet"),
            Self::Mobile => f.write_str("mobile"),
        }
    }
}
impl ::std::str::FromStr for ScreenshotRequestDtoViewport {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "desktop" => Ok(Self::Desktop),
            "laptop" => Ok(Self::Laptop),
            "tablet" => Ok(Self::Tablet),
            "mobile" => Ok(Self::Mobile),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ScreenshotRequestDtoViewport {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ScreenshotRequestDtoViewport {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`ScreenshotResponseDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct ScreenshotResponseDto {
    pub data: WebScreenshotDataDto,
    pub meta: WebResponseMeta,
}
#[doc = "`SearchRequestDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct SearchRequestDto {
    #[doc = "ISO 3166 alpha-2 country code to bias results toward a region."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub country: ::std::option::Option<::std::string::String>,
    #[doc = "Drop results from these domains."]
    #[serde(
        rename = "excludeDomains",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub exclude_domains: ::std::vec::Vec<::std::string::String>,
    #[doc = "Only return results from these domains."]
    #[serde(
        rename = "includeDomains",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub include_domains: ::std::vec::Vec<::std::string::String>,
    #[doc = "How many ranked results to return. Omit for the default."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub limit: ::std::option::Option<::std::num::NonZeroU64>,
    #[doc = "What to search the web for."]
    pub query: SearchRequestDtoQuery,
    #[doc = "How to scrape each result when scrapeResults is on. Same options as a single scrape."]
    #[serde(
        rename = "scrapeOptions",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub scrape_options: ::std::option::Option<ScrapeOptionsDto>,
    #[doc = "When true, each result also comes back with its page fetched and returned as clean data, at 1 additional credit per page scraped. Defaults to false, which returns just the ranked title, url and snippet for the flat search credit."]
    #[serde(
        rename = "scrapeResults",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub scrape_results: ::std::option::Option<bool>,
    #[doc = "Restrict results to a recency window relative to now."]
    #[serde(
        rename = "timeRange",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub time_range: ::std::option::Option<SearchRequestDtoTimeRange>,
}
#[doc = "What to search the web for."]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct SearchRequestDtoQuery(::std::string::String);
impl ::std::ops::Deref for SearchRequestDtoQuery {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<SearchRequestDtoQuery> for ::std::string::String {
    fn from(value: SearchRequestDtoQuery) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for SearchRequestDtoQuery {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() > 500usize {
            return Err("longer than 500 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for SearchRequestDtoQuery {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for SearchRequestDtoQuery {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for SearchRequestDtoQuery {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "Restrict results to a recency window relative to now."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum SearchRequestDtoTimeRange {
    #[serde(rename = "day")]
    Day,
    #[serde(rename = "week")]
    Week,
    #[serde(rename = "month")]
    Month,
    #[serde(rename = "year")]
    Year,
}
impl ::std::fmt::Display for SearchRequestDtoTimeRange {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Day => f.write_str("day"),
            Self::Week => f.write_str("week"),
            Self::Month => f.write_str("month"),
            Self::Year => f.write_str("year"),
        }
    }
}
impl ::std::str::FromStr for SearchRequestDtoTimeRange {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "day" => Ok(Self::Day),
            "week" => Ok(Self::Week),
            "month" => Ok(Self::Month),
            "year" => Ok(Self::Year),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for SearchRequestDtoTimeRange {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for SearchRequestDtoTimeRange {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`SearchResponseDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct SearchResponseDto {
    pub data: SearchResultDto,
    pub meta: WebResponseMeta,
}
#[doc = "`SearchResultDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct SearchResultDto {
    #[doc = "The query you searched."]
    pub query: ::std::string::String,
    #[doc = "The ranked results."]
    pub results: ::std::vec::Vec<SearchResultItemDto>,
    #[doc = "Whether the search found anything: `ok` when it returned results, `no_results` when the web had no match. An empty `results` with `no_results` is a real miss — if the search cannot be completed at all, the request fails with 503 rather than returning an empty list."]
    pub status: SearchResultDtoStatus,
}
#[doc = "Whether the search found anything: `ok` when it returned results, `no_results` when the web had no match. An empty `results` with `no_results` is a real miss — if the search cannot be completed at all, the request fails with 503 rather than returning an empty list."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum SearchResultDtoStatus {
    #[serde(rename = "ok")]
    Ok,
    #[serde(rename = "no_results")]
    NoResults,
}
impl ::std::fmt::Display for SearchResultDtoStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Ok => f.write_str("ok"),
            Self::NoResults => f.write_str("no_results"),
        }
    }
}
impl ::std::str::FromStr for SearchResultDtoStatus {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "ok" => Ok(Self::Ok),
            "no_results" => Ok(Self::NoResults),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for SearchResultDtoStatus {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for SearchResultDtoStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`SearchResultItemDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct SearchResultItemDto {
    #[doc = "The scraped page for this result, or null when scraping is off or unavailable."]
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub data: ::std::option::Option<WebScrapeDataDto>,
    #[doc = "When the page was published, as the search engine dated it: exact when it gives a date, otherwise worked out from a stated age such as 2 days ago. Null when the engine gives no date."]
    #[serde(
        rename = "publishedAt",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub published_at: ::std::option::Option<::std::string::String>,
    #[doc = "The result's position in the ranked list."]
    pub rank: i64,
    #[doc = "A short snippet describing the result."]
    pub snippet: ::std::string::String,
    #[doc = "The result title."]
    pub title: ::std::string::String,
    #[doc = "The result URL."]
    pub url: ::std::string::String,
}
#[doc = "`StyleguideBandDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct StyleguideBandDto {
    pub background: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub color: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub count: ::std::option::Option<i64>,
}
#[doc = "`StyleguideButtonBorderDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct StyleguideButtonBorderDto {
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub color: ::std::option::Option<::std::string::String>,
    pub style: ::std::string::String,
    pub width: f64,
}
#[doc = "`StyleguideButtonDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct StyleguideButtonDto {
    #[doc = "The fill. Absent on an outlined button, which has only a border."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub background: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub border: ::std::option::Option<StyleguideButtonBorderDto>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub color: ::std::option::Option<::std::string::String>,
    #[doc = "The same button as CSS declarations you can paste into a rule."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub css: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "fontSize",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub font_size: ::std::option::Option<f64>,
    #[serde(
        rename = "fontWeight",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub font_weight: ::std::option::Option<::std::string::String>,
    #[doc = "Height of the sampled button as it rendered, not a minimum the site sets."]
    #[serde(
        rename = "minHeight",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub min_height: ::std::option::Option<f64>,
    #[doc = "Width of the sampled button as it rendered, not a minimum the site sets. A button centring its label with flex has no padding to report, so this is the size to copy."]
    #[serde(
        rename = "minWidth",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub min_width: ::std::option::Option<f64>,
    #[serde(
        rename = "paddingX",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub padding_x: ::std::option::Option<f64>,
    #[serde(
        rename = "paddingY",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub padding_y: ::std::option::Option<f64>,
    pub radius: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shadow: ::std::option::Option<::std::string::String>,
}
#[doc = "`StyleguideColorDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct StyleguideColorDto {
    pub hex: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[doc = "Roles rather than a ranked list, so a colour drops straight into a theme instead of leaving you to guess which one is safe behind text."]
    pub role: StyleguideColorDtoRole,
}
#[doc = "Roles rather than a ranked list, so a colour drops straight into a theme instead of leaving you to guess which one is safe behind text."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum StyleguideColorDtoRole {
    #[serde(rename = "background")]
    Background,
    #[serde(rename = "surface")]
    Surface,
    #[serde(rename = "text")]
    Text,
    #[serde(rename = "accent")]
    Accent,
}
impl ::std::fmt::Display for StyleguideColorDtoRole {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Background => f.write_str("background"),
            Self::Surface => f.write_str("surface"),
            Self::Text => f.write_str("text"),
            Self::Accent => f.write_str("accent"),
        }
    }
}
impl ::std::str::FromStr for StyleguideColorDtoRole {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "background" => Ok(Self::Background),
            "surface" => Ok(Self::Surface),
            "text" => Ok(Self::Text),
            "accent" => Ok(Self::Accent),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for StyleguideColorDtoRole {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for StyleguideColorDtoRole {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`StyleguideComponentsDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct StyleguideComponentsDto {
    #[doc = "A full-width section painted in a color far from the page, such as a dark hero band."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub band: ::std::option::Option<StyleguideBandDto>,
    #[doc = "The top navigation bar."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub header: ::std::option::Option<StyleguideHeaderDto>,
    #[doc = "Where a panel's title sits: across its top border like a fieldset legend, inside its padding, or just above it."]
    #[serde(
        rename = "headingOnPanel",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub heading_on_panel: ::std::option::Option<StyleguideComponentsDtoHeadingOnPanel>,
    #[doc = "The treatment most large boxes on the page share: cards, panels, framed sections."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub panel: ::std::option::Option<StyleguidePanelDto>,
    #[doc = "How the selected and other tabs are drawn."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tabs: ::std::option::Option<StyleguideTabsDto>,
}
#[doc = "Where a panel's title sits: across its top border like a fieldset legend, inside its padding, or just above it."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum StyleguideComponentsDtoHeadingOnPanel {
    #[serde(rename = "on-border")]
    OnBorder,
    #[serde(rename = "inside")]
    Inside,
    #[serde(rename = "above")]
    Above,
}
impl ::std::fmt::Display for StyleguideComponentsDtoHeadingOnPanel {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::OnBorder => f.write_str("on-border"),
            Self::Inside => f.write_str("inside"),
            Self::Above => f.write_str("above"),
        }
    }
}
impl ::std::str::FromStr for StyleguideComponentsDtoHeadingOnPanel {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "on-border" => Ok(Self::OnBorder),
            "inside" => Ok(Self::Inside),
            "above" => Ok(Self::Above),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for StyleguideComponentsDtoHeadingOnPanel {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for StyleguideComponentsDtoHeadingOnPanel {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`StyleguideContrastDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct StyleguideContrastDto {
    #[serde(
        rename = "accentOnBackground",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub accent_on_background: ::std::option::Option<f64>,
    #[doc = "Whether that ratio clears WCAG AA."]
    #[serde(
        rename = "meetsAA",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub meets_aa: ::std::option::Option<bool>,
    #[doc = "Contrast ratio of text against background."]
    #[serde(
        rename = "textOnBackground",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub text_on_background: ::std::option::Option<f64>,
}
#[doc = "`StyleguideDarkButtonDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct StyleguideDarkButtonDto {
    pub background: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub color: ::std::option::Option<::std::string::String>,
}
#[doc = "`StyleguideDarkDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct StyleguideDarkDto {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub button: ::std::option::Option<StyleguideDarkButtonDto>,
    pub colors: ::std::vec::Vec<StyleguideColorDto>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub contrast: ::std::option::Option<StyleguideContrastDto>,
}
#[doc = "`StyleguideDecorationDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct StyleguideDecorationDto {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub color: ::std::option::Option<::std::string::String>,
    #[doc = "The pattern's image on the site's own server. Recreate it rather than linking to it."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub image: ::std::option::Option<::std::string::String>,
    #[doc = "A layer the site draws behind or beside its panels: a patterned image, a solid block or an outline, offset to read as a shadow."]
    pub kind: StyleguideDecorationDtoKind,
    #[serde(
        rename = "offsetX",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub offset_x: ::std::option::Option<f64>,
    #[serde(
        rename = "offsetY",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub offset_y: ::std::option::Option<f64>,
}
#[doc = "A layer the site draws behind or beside its panels: a patterned image, a solid block or an outline, offset to read as a shadow."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum StyleguideDecorationDtoKind {
    #[serde(rename = "pattern")]
    Pattern,
    #[serde(rename = "fill")]
    Fill,
    #[serde(rename = "outline")]
    Outline,
}
impl ::std::fmt::Display for StyleguideDecorationDtoKind {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Pattern => f.write_str("pattern"),
            Self::Fill => f.write_str("fill"),
            Self::Outline => f.write_str("outline"),
        }
    }
}
impl ::std::str::FromStr for StyleguideDecorationDtoKind {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "pattern" => Ok(Self::Pattern),
            "fill" => Ok(Self::Fill),
            "outline" => Ok(Self::Outline),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for StyleguideDecorationDtoKind {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for StyleguideDecorationDtoKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`StyleguideFontDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct StyleguideFontDto {
    #[doc = "The rest of the declared stack, for rendering before the webfont arrives."]
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub fallbacks: ::std::vec::Vec<::std::string::String>,
    pub family: ::std::string::String,
    #[serde(
        rename = "letterSpacing",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub letter_spacing: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "lineHeight",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub line_height: ::std::option::Option<f64>,
    pub role: StyleguideFontDtoRole,
    #[doc = "Computed size in pixels."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub size: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub weight: ::std::option::Option<::std::string::String>,
}
#[doc = "`StyleguideFontDtoRole`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum StyleguideFontDtoRole {
    #[serde(rename = "h1")]
    H1,
    #[serde(rename = "h2")]
    H2,
    #[serde(rename = "h3")]
    H3,
    #[serde(rename = "h4")]
    H4,
    #[serde(rename = "body")]
    Body,
    #[serde(rename = "link")]
    Link,
}
impl ::std::fmt::Display for StyleguideFontDtoRole {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::H1 => f.write_str("h1"),
            Self::H2 => f.write_str("h2"),
            Self::H3 => f.write_str("h3"),
            Self::H4 => f.write_str("h4"),
            Self::Body => f.write_str("body"),
            Self::Link => f.write_str("link"),
        }
    }
}
impl ::std::str::FromStr for StyleguideFontDtoRole {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "h1" => Ok(Self::H1),
            "h2" => Ok(Self::H2),
            "h3" => Ok(Self::H3),
            "h4" => Ok(Self::H4),
            "body" => Ok(Self::Body),
            "link" => Ok(Self::Link),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for StyleguideFontDtoRole {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for StyleguideFontDtoRole {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`StyleguideFontUsageDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct StyleguideFontUsageDto {
    pub family: ::std::string::String,
    #[serde(rename = "percentWords")]
    pub percent_words: f64,
    pub words: i64,
}
#[doc = "`StyleguideHeaderBorderDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct StyleguideHeaderBorderDto {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub color: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub width: ::std::option::Option<f64>,
}
#[doc = "`StyleguideHeaderDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct StyleguideHeaderDto {
    pub background: ::std::string::String,
    #[serde(
        rename = "borderBottom",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub border_bottom: ::std::option::Option<StyleguideHeaderBorderDto>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub color: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub css: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub height: ::std::option::Option<f64>,
    #[doc = "Whether the bar stays pinned while the page scrolls."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub sticky: ::std::option::Option<bool>,
}
#[doc = "`StyleguidePanelBorderDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct StyleguidePanelBorderDto {
    #[doc = "A hex color, or rgba() when the border is translucent."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub color: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub style: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub width: ::std::option::Option<f64>,
}
#[doc = "`StyleguidePanelDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct StyleguidePanelDto {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub background: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub border: ::std::option::Option<StyleguidePanelBorderDto>,
    #[doc = "Text color inside the panel."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub color: ::std::option::Option<::std::string::String>,
    #[doc = "How many boxes on the page share this treatment."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub count: ::std::option::Option<i64>,
    #[doc = "The panel as CSS declarations. A patterned decoration is not included; read `decoration` for it."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub css: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub decoration: ::std::option::Option<StyleguideDecorationDto>,
    #[doc = "Vertical then horizontal padding."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub padding: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub radius: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shadow: ::std::option::Option<::std::string::String>,
}
#[doc = "`StyleguideRadiusDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct StyleguideRadiusDto {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub button: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub card: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub default: ::std::option::Option<::std::string::String>,
}
#[doc = "`StyleguideResponseDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct StyleguideResponseDto {
    #[doc = "Null when the domain could not be rendered. An unresolved domain is free."]
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub data: ::std::option::Option<WebStyleguideDataDto>,
    pub meta: WebResponseMeta,
}
#[doc = "`StyleguideTabDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct StyleguideTabDto {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub background: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub border: ::std::option::Option<StyleguideHeaderBorderDto>,
    #[doc = "Absent with `border` set means the tab is open at the bottom, joined to the panel below."]
    #[serde(
        rename = "borderBottom",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub border_bottom: ::std::option::Option<StyleguideHeaderBorderDto>,
    pub color: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub css: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "fontWeight",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub font_weight: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub radius: ::std::option::Option<::std::string::String>,
}
#[doc = "`StyleguideTabsDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct StyleguideTabsDto {
    #[doc = "The selected tab."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub active: ::std::option::Option<StyleguideTabDto>,
    #[doc = "A tab that is not selected."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub inactive: ::std::option::Option<StyleguideTabDto>,
}
#[doc = "`StyleguideWebfontDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct StyleguideWebfontDto {
    #[doc = "Weight to file URL on the site's own servers, for a family that has no public source. The files are licensed to the site, so check the licence before linking to them. Empty for a Google family: use `stylesheet` instead."]
    pub files: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "For a family published on Google Fonts, its Google stylesheet, even when the site hosts its own copy."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub stylesheet: ::std::option::Option<::std::string::String>,
    #[serde(rename = "type")]
    pub type_: StyleguideWebfontDtoType,
}
#[doc = "`StyleguideWebfontDtoType`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum StyleguideWebfontDtoType {
    #[serde(rename = "google")]
    Google,
    #[serde(rename = "custom")]
    Custom,
}
impl ::std::fmt::Display for StyleguideWebfontDtoType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Google => f.write_str("google"),
            Self::Custom => f.write_str("custom"),
        }
    }
}
impl ::std::str::FromStr for StyleguideWebfontDtoType {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "google" => Ok(Self::Google),
            "custom" => Ok(Self::Custom),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for StyleguideWebfontDtoType {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for StyleguideWebfontDtoType {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`UpdateMonitorDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct UpdateMonitorDto {
    #[doc = "Send the workspace owner a daily email listing what this monitor found. Nothing is sent on a day without changes."]
    #[serde(default = "defaults::update_monitor_dto_email")]
    pub email: UpdateMonitorDtoEmail,
    #[doc = "A name to tell this monitor apart from your others."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<UpdateMonitorDtoName>,
    #[doc = "How many days of check history to keep."]
    #[serde(
        rename = "retentionDays",
        default = "defaults::update_monitor_dto_retention_days"
    )]
    pub retention_days: f64,
    #[doc = "How often the monitor checks."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub schedule: ::std::option::Option<MonitorScheduleDto>,
    #[doc = "Pause a monitor or start it again."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub status: ::std::option::Option<UpdateMonitorDtoStatus>,
    #[doc = "What to watch, up to 10 targets: pages, a whole site, or a search."]
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub targets: ::std::vec::Vec<UpdateMonitorDtoTargetsItem>,
    #[doc = "Register a callback to be notified of changes instead of polling."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub webhook: ::std::option::Option<MonitorWebhookDto>,
}
impl ::std::default::Default for UpdateMonitorDto {
    fn default() -> Self {
        Self {
            email: defaults::update_monitor_dto_email(),
            name: Default::default(),
            retention_days: defaults::update_monitor_dto_retention_days(),
            schedule: Default::default(),
            status: Default::default(),
            targets: Default::default(),
            webhook: Default::default(),
        }
    }
}
#[doc = "Send the workspace owner a daily email listing what this monitor found. Nothing is sent on a day without changes."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum UpdateMonitorDtoEmail {
    #[serde(rename = "off")]
    Off,
    #[serde(rename = "daily")]
    Daily,
}
impl ::std::fmt::Display for UpdateMonitorDtoEmail {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Off => f.write_str("off"),
            Self::Daily => f.write_str("daily"),
        }
    }
}
impl ::std::str::FromStr for UpdateMonitorDtoEmail {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "off" => Ok(Self::Off),
            "daily" => Ok(Self::Daily),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for UpdateMonitorDtoEmail {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for UpdateMonitorDtoEmail {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::default::Default for UpdateMonitorDtoEmail {
    fn default() -> Self {
        UpdateMonitorDtoEmail::Off
    }
}
#[doc = "A name to tell this monitor apart from your others."]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct UpdateMonitorDtoName(::std::string::String);
impl ::std::ops::Deref for UpdateMonitorDtoName {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<UpdateMonitorDtoName> for ::std::string::String {
    fn from(value: UpdateMonitorDtoName) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for UpdateMonitorDtoName {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() > 200usize {
            return Err("longer than 200 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for UpdateMonitorDtoName {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for UpdateMonitorDtoName {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for UpdateMonitorDtoName {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "Pause a monitor or start it again."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum UpdateMonitorDtoStatus {
    #[serde(rename = "active")]
    Active,
    #[serde(rename = "paused")]
    Paused,
}
impl ::std::fmt::Display for UpdateMonitorDtoStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Active => f.write_str("active"),
            Self::Paused => f.write_str("paused"),
        }
    }
}
impl ::std::str::FromStr for UpdateMonitorDtoStatus {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "active" => Ok(Self::Active),
            "paused" => Ok(Self::Paused),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for UpdateMonitorDtoStatus {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for UpdateMonitorDtoStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`UpdateMonitorDtoTargetsItem`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum UpdateMonitorDtoTargetsItem {
    PagesTargetDto(MonitorPagesTargetDto),
    SiteTargetDto(MonitorSiteTargetDto),
    SearchTargetDto(MonitorSearchTargetDto),
}
impl ::std::convert::From<MonitorPagesTargetDto> for UpdateMonitorDtoTargetsItem {
    fn from(value: MonitorPagesTargetDto) -> Self {
        Self::PagesTargetDto(value)
    }
}
impl ::std::convert::From<MonitorSiteTargetDto> for UpdateMonitorDtoTargetsItem {
    fn from(value: MonitorSiteTargetDto) -> Self {
        Self::SiteTargetDto(value)
    }
}
impl ::std::convert::From<MonitorSearchTargetDto> for UpdateMonitorDtoTargetsItem {
    fn from(value: MonitorSearchTargetDto) -> Self {
        Self::SearchTargetDto(value)
    }
}
#[doc = "`WebBrandDataDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct WebBrandDataDto {
    #[doc = "The address the site publishes for the company."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub address: ::std::option::Option<BrandAddressDto>,
    #[doc = "Only when this brand is known by more than its canonical domain."]
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub aliases: ::std::vec::Vec<::std::string::String>,
    pub assets: ::std::vec::Vec<BrandAssetDto>,
    pub colors: ::std::vec::Vec<BrandColorDto>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub description: ::std::option::Option<::std::string::String>,
    #[doc = "The canonical domain for this company."]
    pub domain: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub email: ::std::option::Option<::std::string::String>,
    pub fonts: ::std::vec::Vec<BrandFontDto>,
    #[doc = "The year the site says the company was founded."]
    #[serde(
        rename = "foundedYear",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub founded_year: ::std::option::Option<f64>,
    #[serde(
        rename = "legalName",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub legal_name: ::std::option::Option<::std::string::String>,
    pub links: BrandLinksDto,
    #[doc = "The site's own meta description, word for word."]
    #[serde(
        rename = "metaDescription",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub meta_description: ::std::option::Option<::std::string::String>,
    #[doc = "Industry, as a real NAICS code rather than a phrase nobody can group on."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub naics: ::std::option::Option<BrandNaicsDto>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub name: ::std::option::Option<::std::string::String>,
    #[doc = "A phone number the site publishes for the company."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phone: ::std::option::Option<::std::string::String>,
    #[doc = "Only when you asked for a different domain that resolved here."]
    #[serde(
        rename = "queriedDomain",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub queried_domain: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "resolvedAt",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub resolved_at: ::std::option::Option<::std::string::String>,
    pub socials: ::std::vec::Vec<BrandSocialDto>,
    #[doc = "Per-field provenance, keyed by field name. Lets you tell \"their markup says this\" from \"a model guessed this\"."]
    pub sources: ::std::collections::HashMap<::std::string::String, BrandFieldProvenanceDto>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub tagline: ::std::option::Option<::std::string::String>,
}
#[doc = "`WebBrandSearchDataDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct WebBrandSearchDataDto {
    pub query: ::std::string::String,
    #[doc = "Best match first."]
    pub results: ::std::vec::Vec<BrandSearchResultDto>,
}
#[doc = "Every failure on this API returns this shape, whatever the status. Successful responses never carry it."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct WebError {
    pub error: WebErrorBody,
    pub meta: WebErrorMeta,
    pub success: bool,
}
#[doc = "`WebErrorBody`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct WebErrorBody {
    #[doc = "Stable, machine-readable reason. Branch on this rather than on the message, which may be reworded."]
    pub code: WebErrorBodyCode,
    #[doc = "Optional machine-readable context, present on validation failures."]
    #[serde(default, skip_serializing_if = "::serde_json::Map::is_empty")]
    pub details: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    #[doc = "Human-readable explanation. Safe to show a user, not to parse."]
    pub message: ::std::string::String,
}
#[doc = "Stable, machine-readable reason. Branch on this rather than on the message, which may be reworded."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum WebErrorBodyCode {
    #[serde(rename = "VALIDATION_ERROR")]
    ValidationError,
    #[serde(rename = "INVALID_INPUT")]
    InvalidInput,
    #[serde(rename = "UNAUTHORIZED")]
    Unauthorized,
    #[serde(rename = "INSUFFICIENT_CREDITS")]
    InsufficientCredits,
    #[serde(rename = "FORBIDDEN")]
    Forbidden,
    #[serde(rename = "WORKSPACE_BANNED")]
    WorkspaceBanned,
    #[serde(rename = "NOT_FOUND")]
    NotFound,
    #[serde(rename = "IDEMPOTENCY_IN_PROGRESS")]
    IdempotencyInProgress,
    #[serde(rename = "IDEMPOTENCY_KEY_REUSED")]
    IdempotencyKeyReused,
    #[serde(rename = "TOO_MANY_REQUESTS")]
    TooManyRequests,
    #[serde(rename = "UPSTREAM_UNREACHABLE")]
    UpstreamUnreachable,
    #[serde(rename = "SERVICE_UNAVAILABLE")]
    ServiceUnavailable,
    #[serde(rename = "INTERNAL_SERVER_ERROR")]
    InternalServerError,
}
impl ::std::fmt::Display for WebErrorBodyCode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::ValidationError => f.write_str("VALIDATION_ERROR"),
            Self::InvalidInput => f.write_str("INVALID_INPUT"),
            Self::Unauthorized => f.write_str("UNAUTHORIZED"),
            Self::InsufficientCredits => f.write_str("INSUFFICIENT_CREDITS"),
            Self::Forbidden => f.write_str("FORBIDDEN"),
            Self::WorkspaceBanned => f.write_str("WORKSPACE_BANNED"),
            Self::NotFound => f.write_str("NOT_FOUND"),
            Self::IdempotencyInProgress => f.write_str("IDEMPOTENCY_IN_PROGRESS"),
            Self::IdempotencyKeyReused => f.write_str("IDEMPOTENCY_KEY_REUSED"),
            Self::TooManyRequests => f.write_str("TOO_MANY_REQUESTS"),
            Self::UpstreamUnreachable => f.write_str("UPSTREAM_UNREACHABLE"),
            Self::ServiceUnavailable => f.write_str("SERVICE_UNAVAILABLE"),
            Self::InternalServerError => f.write_str("INTERNAL_SERVER_ERROR"),
        }
    }
}
impl ::std::str::FromStr for WebErrorBodyCode {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "VALIDATION_ERROR" => Ok(Self::ValidationError),
            "INVALID_INPUT" => Ok(Self::InvalidInput),
            "UNAUTHORIZED" => Ok(Self::Unauthorized),
            "INSUFFICIENT_CREDITS" => Ok(Self::InsufficientCredits),
            "FORBIDDEN" => Ok(Self::Forbidden),
            "WORKSPACE_BANNED" => Ok(Self::WorkspaceBanned),
            "NOT_FOUND" => Ok(Self::NotFound),
            "IDEMPOTENCY_IN_PROGRESS" => Ok(Self::IdempotencyInProgress),
            "IDEMPOTENCY_KEY_REUSED" => Ok(Self::IdempotencyKeyReused),
            "TOO_MANY_REQUESTS" => Ok(Self::TooManyRequests),
            "UPSTREAM_UNREACHABLE" => Ok(Self::UpstreamUnreachable),
            "SERVICE_UNAVAILABLE" => Ok(Self::ServiceUnavailable),
            "INTERNAL_SERVER_ERROR" => Ok(Self::InternalServerError),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for WebErrorBodyCode {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for WebErrorBodyCode {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`WebErrorMeta`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct WebErrorMeta {
    #[doc = "Quote this when contacting support about a specific failure."]
    #[serde(
        rename = "requestId",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub request_id: ::std::option::Option<::std::string::String>,
}
#[doc = "`WebImageDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct WebImageDto {
    #[doc = "The image alt text, if any."]
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub alt: ::std::option::Option<::std::string::String>,
    #[doc = "The image height in pixels, if declared."]
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub height: ::std::option::Option<i64>,
    #[doc = "The image URL, resolved to absolute."]
    pub src: ::std::string::String,
    #[doc = "The image width in pixels, if declared."]
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub width: ::std::option::Option<i64>,
}
#[doc = "`WebImagesDataDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct WebImagesDataDto {
    #[doc = "The final URL after any redirects."]
    #[serde(rename = "finalUrl")]
    pub final_url: ::std::string::String,
    #[doc = "Every image found on the page, with its metadata."]
    pub images: ::std::vec::Vec<WebImageDto>,
    #[doc = "The URL you requested."]
    pub url: ::std::string::String,
}
#[doc = "`WebLinksDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct WebLinksDto {
    #[doc = "Links pointing to other sites."]
    pub external: ::std::vec::Vec<::std::string::String>,
    #[doc = "Links pointing to the same site."]
    pub internal: ::std::vec::Vec<::std::string::String>,
}
#[doc = "`WebQualityDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct WebQualityDto {
    #[doc = "Whether the page appeared to be behind a challenge or bot wall."]
    pub blocked: bool,
    #[doc = "Whether the result captured the bulk of the content available on the page. False when the result looks thin or truncated."]
    pub complete: bool,
    #[doc = "How trustworthy the extraction is, from 0 to 1. High when independent checks corroborate substantial content; near zero when the page yielded almost nothing."]
    pub confidence: f64,
}
#[doc = "Every successful response carries this next to its data."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct WebResponseMeta {
    #[doc = "Credits this request charged. Work that runs on after the answer, such as a crawl or a call answered with 202, is charged when it finishes, and its result carries its own meta."]
    #[serde(rename = "creditsUsed")]
    pub credits_used: i64,
    #[doc = "The id of this request, the same as the X-Request-Id header. Quote it when contacting support."]
    #[serde(rename = "requestId")]
    pub request_id: ::std::string::String,
}
#[doc = "`WebScrapeDataDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct WebScrapeDataDto {
    #[doc = "The site's brand: logos, colours and fonts. Returned when `brand` is requested."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub brand: ::std::option::Option<WebBrandDataDto>,
    #[doc = "Whether this result was served from cache."]
    pub cached: bool,
    #[doc = "The final URL after any redirects."]
    #[serde(rename = "finalUrl")]
    pub final_url: ::std::string::String,
    #[doc = "Cleaned main-content HTML. Returned when `html` is requested."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub html: ::std::option::Option<::std::string::String>,
    #[doc = "Schema-shaped JSON. Returned when `json` is requested (LLM-backed)."]
    #[serde(default, skip_serializing_if = "::serde_json::Map::is_empty")]
    pub json: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    #[doc = "Returned when `links` is requested."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub links: ::std::option::Option<WebLinksDto>,
    #[doc = "Clean Markdown of the main content. Returned when `markdown` is requested."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub markdown: ::std::option::Option<::std::string::String>,
    pub metadata: WebScrapeMetadataDto,
    #[doc = "Per-page extraction quality signals."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub quality: ::std::option::Option<WebQualityDto>,
    #[doc = "The unmodified page HTML. Returned when `rawHtml` is requested."]
    #[serde(
        rename = "rawHtml",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub raw_html: ::std::option::Option<::std::string::String>,
    #[doc = "Whether the origin redirected: true when `finalUrl` differs from the URL you requested. Explicit so a page with no redirect is distinguishable from one whose redirect was not tracked."]
    pub redirected: bool,
    #[doc = "HTTP status of the fetched page."]
    pub status: i64,
    #[doc = "Returned when `structured` is requested."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub structured: ::std::option::Option<WebStructuredDataDto>,
    #[doc = "A concise factual summary. Returned when `summary` is requested (LLM-backed)."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub summary: ::std::option::Option<::std::string::String>,
    #[doc = "The URL you requested."]
    pub url: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub usage: ::std::option::Option<WebUsageDto>,
    #[doc = "Set when the page was returned with a caveat (e.g. partial content)."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub warning: ::std::option::Option<::std::string::String>,
}
#[doc = "`WebScrapeMetadataDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct WebScrapeMetadataDto {
    #[doc = "The declared author."]
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub author: ::std::option::Option<::std::string::String>,
    #[doc = "The page's own description (meta description / og:description)."]
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub description: ::std::option::Option<::std::string::String>,
    #[doc = "The page's lead image (og:image)."]
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub image: ::std::option::Option<::std::string::String>,
    #[doc = "The language the page declares."]
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub language: ::std::option::Option<::std::string::String>,
    #[doc = "When the page says it was last updated (ISO 8601)."]
    #[serde(
        rename = "modifiedTime",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub modified_time: ::std::option::Option<::std::string::String>,
    #[doc = "Coarse page classification (e.g. article, listing, forum, docs)."]
    #[serde(rename = "pageType")]
    pub page_type: ::std::string::String,
    #[doc = "When the page says it was published (ISO 8601)."]
    #[serde(
        rename = "publishedTime",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub published_time: ::std::option::Option<::std::string::String>,
    #[doc = "The declared site name."]
    #[serde(
        rename = "siteName",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub site_name: ::std::option::Option<::std::string::String>,
    #[doc = "Whether the content carries markdown structure (headings, lists, emphasis) or is plain prose. `plain` is not an error — the default extractor optimises for capturing every word and wins on listing and forum pages. If you need the structure, re-request with `preferStructure: true`."]
    pub structure: WebScrapeMetadataDtoStructure,
    #[doc = "The page title."]
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub title: ::std::option::Option<::std::string::String>,
    #[doc = "Word count of the extracted main content."]
    #[serde(rename = "wordCount")]
    pub word_count: i64,
}
#[doc = "Whether the content carries markdown structure (headings, lists, emphasis) or is plain prose. `plain` is not an error — the default extractor optimises for capturing every word and wins on listing and forum pages. If you need the structure, re-request with `preferStructure: true`."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum WebScrapeMetadataDtoStructure {
    #[serde(rename = "markdown")]
    Markdown,
    #[serde(rename = "plain")]
    Plain,
}
impl ::std::fmt::Display for WebScrapeMetadataDtoStructure {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Markdown => f.write_str("markdown"),
            Self::Plain => f.write_str("plain"),
        }
    }
}
impl ::std::str::FromStr for WebScrapeMetadataDtoStructure {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "markdown" => Ok(Self::Markdown),
            "plain" => Ok(Self::Plain),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for WebScrapeMetadataDtoStructure {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for WebScrapeMetadataDtoStructure {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`WebScreenshotDataDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct WebScreenshotDataDto {
    #[doc = "True when a stored screenshot was reused instead of capturing a new one."]
    pub cached: bool,
    #[doc = "The final URL after any redirects."]
    #[serde(rename = "finalUrl")]
    pub final_url: ::std::string::String,
    #[doc = "Image height in pixels."]
    pub height: i64,
    #[doc = "Public URL of the captured PNG. Stable for the same URL and options."]
    pub screenshot: ::std::string::String,
    #[doc = "Whether the capture covers the whole scrollable page or just the viewport."]
    #[serde(rename = "screenshotType")]
    pub screenshot_type: WebScreenshotDataDtoScreenshotType,
    #[doc = "HTTP status of the captured page."]
    pub status: i64,
    #[doc = "The URL you requested."]
    pub url: ::std::string::String,
    #[doc = "Image width in pixels."]
    pub width: i64,
}
#[doc = "Whether the capture covers the whole scrollable page or just the viewport."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum WebScreenshotDataDtoScreenshotType {
    #[serde(rename = "fullPage")]
    FullPage,
    #[serde(rename = "viewport")]
    Viewport,
}
impl ::std::fmt::Display for WebScreenshotDataDtoScreenshotType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::FullPage => f.write_str("fullPage"),
            Self::Viewport => f.write_str("viewport"),
        }
    }
}
impl ::std::str::FromStr for WebScreenshotDataDtoScreenshotType {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "fullPage" => Ok(Self::FullPage),
            "viewport" => Ok(Self::Viewport),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for WebScreenshotDataDtoScreenshotType {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for WebScreenshotDataDtoScreenshotType {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`WebStructuredDataDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct WebStructuredDataDto {
    #[doc = "Names of embedded framework app-state blocks detected on the page."]
    #[serde(rename = "appState")]
    pub app_state: ::std::vec::Vec<::std::string::String>,
    #[doc = "The page's own structured data, normalised into one deduplicated list of typed entities."]
    pub entities: ::std::vec::Vec<WebStructuredEntityDto>,
    #[doc = "Raw JSON-LD blocks, as found on the page."]
    #[serde(rename = "jsonLd")]
    pub json_ld: ::std::vec::Vec<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
    #[doc = "Raw microdata items."]
    pub microdata: ::std::vec::Vec<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
    #[doc = "Raw OpenGraph/Twitter-card tags."]
    pub opengraph: ::std::vec::Vec<::serde_json::Map<::std::string::String, ::serde_json::Value>>,
}
#[doc = "`WebStructuredEntityDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct WebStructuredEntityDto {
    #[doc = "The entity's properties, as published."]
    pub properties: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    #[doc = "Which structured-data syntax the entity came from."]
    pub source: WebStructuredEntityDtoSource,
    #[doc = "The schema.org type of the entity."]
    #[serde(rename = "type")]
    pub type_: ::std::string::String,
}
#[doc = "Which structured-data syntax the entity came from."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum WebStructuredEntityDtoSource {
    #[serde(rename = "json-ld")]
    JsonLd,
    #[serde(rename = "microdata")]
    Microdata,
    #[serde(rename = "opengraph")]
    Opengraph,
}
impl ::std::fmt::Display for WebStructuredEntityDtoSource {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::JsonLd => f.write_str("json-ld"),
            Self::Microdata => f.write_str("microdata"),
            Self::Opengraph => f.write_str("opengraph"),
        }
    }
}
impl ::std::str::FromStr for WebStructuredEntityDtoSource {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "json-ld" => Ok(Self::JsonLd),
            "microdata" => Ok(Self::Microdata),
            "opengraph" => Ok(Self::Opengraph),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for WebStructuredEntityDtoSource {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for WebStructuredEntityDtoSource {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`WebStyleguideDataDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct WebStyleguideDataDto {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub button: ::std::option::Option<StyleguideButtonDto>,
    pub colors: ::std::vec::Vec<StyleguideColorDto>,
    #[doc = "How the parts are drawn, beyond the tokens: panel borders and decorative shadows, the header bar, and where headings sit on panels. This is what makes a site recognisable."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub components: ::std::option::Option<StyleguideComponentsDto>,
    #[doc = "Whether you can put text on what we handed you."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub contrast: ::std::option::Option<StyleguideContrastDto>,
    #[doc = "The same design as a stylesheet you can paste in: `@font-face` rules for the webfonts and a `:root` block of CSS variables for colors, fonts, the type scale, radius, shadows and spacing. Values that are not plain colors, lengths, font names or https font files are left out."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub css: ::std::option::Option<::std::string::String>,
    #[doc = "The colors the site switches to when the visitor prefers a dark theme. Null means we checked and the site does not change, so do not invent a dark palette from it. Absent on guides read before we checked."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub dark: ::std::option::Option<StyleguideDarkDto>,
    pub domain: ::std::string::String,
    #[serde(
        rename = "fontUsage",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub font_usage: ::std::vec::Vec<StyleguideFontUsageDto>,
    #[doc = "Whether the page as first loaded is light or dark. `colors` describe this mode."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub mode: ::std::option::Option<WebStyleguideDataDtoMode>,
    #[doc = "The page that was read, when you asked for one with `url`."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub page: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub radius: ::std::option::Option<StyleguideRadiusDto>,
    #[serde(
        rename = "resolvedAt",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub resolved_at: ::std::option::Option<::std::string::String>,
    #[doc = "The second call to action, painted differently from the first, or outlined."]
    #[serde(
        rename = "secondaryButton",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub secondary_button: ::std::option::Option<StyleguideButtonDto>,
    #[doc = "The colors, radius and fonts under shadcn/ui variable names (`--background`, `--foreground`, `--primary`, `--card`, `--muted`, `--border` and the rest). Replace the `:root` block in a shadcn project's globals.css with it."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub shadcn: ::std::option::Option<::std::string::String>,
    #[doc = "Keyed by size, for example `sm`, `md`, `lg`."]
    #[serde(
        default,
        skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
    )]
    pub shadows: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "Keyed by step, for example `xs` through `xl`."]
    #[serde(
        default,
        skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
    )]
    pub spacing: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "The same tokens as a Tailwind CSS v4 stylesheet. Paste it as your main CSS file and classes such as `bg-accent`, `font-heading`, `text-h1`, `rounded-button` and `shadow-md` use the site's design."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tailwind: ::std::option::Option<::std::string::String>,
    pub typography: ::std::vec::Vec<StyleguideFontDto>,
    #[doc = "Keyed by family name."]
    #[serde(
        default,
        skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
    )]
    pub webfonts: ::std::collections::HashMap<::std::string::String, StyleguideWebfontDto>,
}
#[doc = "Whether the page as first loaded is light or dark. `colors` describe this mode."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum WebStyleguideDataDtoMode {
    #[serde(rename = "light")]
    Light,
    #[serde(rename = "dark")]
    Dark,
}
impl ::std::fmt::Display for WebStyleguideDataDtoMode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Light => f.write_str("light"),
            Self::Dark => f.write_str("dark"),
        }
    }
}
impl ::std::str::FromStr for WebStyleguideDataDtoMode {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "light" => Ok(Self::Light),
            "dark" => Ok(Self::Dark),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for WebStyleguideDataDtoMode {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for WebStyleguideDataDtoMode {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`WebUsageDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct WebUsageDto {
    #[doc = "Credits left in your workspace's balance after this call."]
    #[serde(rename = "creditsRemaining")]
    pub credits_remaining: i64,
    #[doc = "Credits this call consumed. Charged only on success."]
    #[serde(rename = "creditsUsed")]
    pub credits_used: i64,
    #[doc = "Whether the result was served from cache or freshly fetched."]
    pub freshness: WebUsageDtoFreshness,
}
#[doc = "Whether the result was served from cache or freshly fetched."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum WebUsageDtoFreshness {
    #[serde(rename = "cache")]
    Cache,
    #[serde(rename = "fresh")]
    Fresh,
}
impl ::std::fmt::Display for WebUsageDtoFreshness {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Cache => f.write_str("cache"),
            Self::Fresh => f.write_str("fresh"),
        }
    }
}
impl ::std::str::FromStr for WebUsageDtoFreshness {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "cache" => Ok(Self::Cache),
            "fresh" => Ok(Self::Fresh),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for WebUsageDtoFreshness {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for WebUsageDtoFreshness {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`WebhookDeliveriesResponseDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct WebhookDeliveriesResponseDto {
    pub deliveries: ::std::vec::Vec<WebhookDeliveryDto>,
    pub meta: WebResponseMeta,
}
#[doc = "`WebhookDeliveryDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct WebhookDeliveryDto {
    #[doc = "How many delivery attempts have been made."]
    pub attempts: i64,
    #[doc = "When the delivery was first created (ISO 8601)."]
    #[serde(rename = "createdAt")]
    pub created_at: ::std::string::String,
    #[doc = "When the delivery succeeded (ISO 8601)."]
    #[serde(
        rename = "deliveredAt",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub delivered_at: ::std::option::Option<::std::string::String>,
    #[doc = "Why the last attempt failed, if it did."]
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub error: ::std::option::Option<::std::string::String>,
    #[doc = "The event this delivery carried."]
    pub event: ::std::string::String,
    pub id: ::std::string::String,
    #[doc = "HTTP status your endpoint returned on the last attempt."]
    #[serde(
        rename = "responseStatus",
        deserialize_with = "::std::option::Option::deserialize"
    )]
    pub response_status: ::std::option::Option<i64>,
    #[doc = "pending while retries remain, success once delivered, failed once given up."]
    pub status: WebhookDeliveryDtoStatus,
}
#[doc = "pending while retries remain, success once delivered, failed once given up."]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum WebhookDeliveryDtoStatus {
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "success")]
    Success,
    #[serde(rename = "failed")]
    Failed,
}
impl ::std::fmt::Display for WebhookDeliveryDtoStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Pending => f.write_str("pending"),
            Self::Success => f.write_str("success"),
            Self::Failed => f.write_str("failed"),
        }
    }
}
impl ::std::str::FromStr for WebhookDeliveryDtoStatus {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "pending" => Ok(Self::Pending),
            "success" => Ok(Self::Success),
            "failed" => Ok(Self::Failed),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for WebhookDeliveryDtoStatus {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for WebhookDeliveryDtoStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`WebhookDto`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct WebhookDto {
    #[doc = "Which events to receive. `page` fires as each page finishes; `completed` fires once when the job ends. Defaults to both."]
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub events: ::std::vec::Vec<WebhookDtoEventsItem>,
    #[doc = "Extra headers to send with each callback, e.g. for authentication."]
    #[serde(
        default,
        skip_serializing_if = ":: std :: collections :: HashMap::is_empty"
    )]
    pub headers: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[doc = "A shared secret. When set, each callback carries an X-Hydrafetch-Signature header you can verify to prove the request came from us and is not a replay."]
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub secret: ::std::option::Option<WebhookDtoSecret>,
    #[doc = "The URL to POST events to. Must be a public http(s) URL; private, loopback, and link-local addresses are rejected."]
    pub url: ::std::string::String,
}
#[doc = "`WebhookDtoEventsItem`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum WebhookDtoEventsItem {
    #[serde(rename = "page")]
    Page,
    #[serde(rename = "completed")]
    Completed,
}
impl ::std::fmt::Display for WebhookDtoEventsItem {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Page => f.write_str("page"),
            Self::Completed => f.write_str("completed"),
        }
    }
}
impl ::std::str::FromStr for WebhookDtoEventsItem {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "page" => Ok(Self::Page),
            "completed" => Ok(Self::Completed),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for WebhookDtoEventsItem {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for WebhookDtoEventsItem {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "A shared secret. When set, each callback carries an X-Hydrafetch-Signature header you can verify to prove the request came from us and is not a replay."]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct WebhookDtoSecret(::std::string::String);
impl ::std::ops::Deref for WebhookDtoSecret {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<WebhookDtoSecret> for ::std::string::String {
    fn from(value: WebhookDtoSecret) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for WebhookDtoSecret {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() > 256usize {
            return Err("longer than 256 characters".into());
        }
        if value.chars().count() < 16usize {
            return Err("shorter than 16 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for WebhookDtoSecret {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for WebhookDtoSecret {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for WebhookDtoSecret {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = " Generation of default values for serde."]
pub mod defaults {
    pub(super) fn default_bool<const V: bool>() -> bool {
        V
    }
    pub(super) fn default_i64<T, const V: i64>() -> T
    where
        T: ::std::convert::TryFrom<i64>,
        <T as ::std::convert::TryFrom<i64>>::Error: ::std::fmt::Debug,
    {
        T::try_from(V).unwrap()
    }
    pub(super) fn default_nzu64<T, const V: u64>() -> T
    where
        T: ::std::convert::TryFrom<::std::num::NonZeroU64>,
        <T as ::std::convert::TryFrom<::std::num::NonZeroU64>>::Error: ::std::fmt::Debug,
    {
        T::try_from(::std::num::NonZeroU64::try_from(V).unwrap()).unwrap()
    }
    pub(super) fn create_monitor_dto_email() -> super::CreateMonitorDtoEmail {
        super::CreateMonitorDtoEmail::Off
    }
    pub(super) fn investor_search_request_dto_sort() -> super::InvestorSearchRequestDtoSort {
        super::InvestorSearchRequestDtoSort::Changed
    }
    pub(super) fn map_request_dto_order() -> super::MapRequestDtoOrder {
        super::MapRequestDtoOrder::Newest
    }
    pub(super) fn monitor_search_target_response_dto_limit() -> f64 {
        10_f64
    }
    pub(super) fn monitor_site_target_response_dto_limit() -> f64 {
        200_f64
    }
    pub(super) fn news_request_dto_time_range() -> super::NewsRequestDtoTimeRange {
        super::NewsRequestDtoTimeRange::Week
    }
    pub(super) fn scrape_format_request_dto_method() -> super::ScrapeFormatRequestDtoMethod {
        super::ScrapeFormatRequestDtoMethod::Get
    }
    pub(super) fn scrape_request_dto_method() -> super::ScrapeRequestDtoMethod {
        super::ScrapeRequestDtoMethod::Get
    }
    pub(super) fn update_monitor_dto_email() -> super::UpdateMonitorDtoEmail {
        super::UpdateMonitorDtoEmail::Off
    }
    pub(super) fn update_monitor_dto_retention_days() -> f64 {
        30_f64
    }
}
#[doc = " Error types."]
pub mod error {
    #[doc = r" Error from a `TryFrom` or `FromStr` implementation."]
    pub struct ConversionError(::std::borrow::Cow<'static, str>);
    impl ::std::error::Error for ConversionError {}
    impl ::std::fmt::Display for ConversionError {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> Result<(), ::std::fmt::Error> {
            ::std::fmt::Display::fmt(&self.0, f)
        }
    }
    impl ::std::fmt::Debug for ConversionError {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> Result<(), ::std::fmt::Error> {
            ::std::fmt::Debug::fmt(&self.0, f)
        }
    }
    impl From<&'static str> for ConversionError {
        fn from(value: &'static str) -> Self {
            Self(value.into())
        }
    }
    impl From<String> for ConversionError {
        fn from(value: String) -> Self {
            Self(value.into())
        }
    }
}
