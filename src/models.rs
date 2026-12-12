use std::{collections::BTreeMap, path::PathBuf};

use anyhow::Context as _;
use reqwest::Method;
use serde::{Deserialize, Deserializer, Serialize};

pub fn parse_method(method: &str) -> anyhow::Result<Method> {
    Method::from_bytes(method.trim().as_bytes()).context("Enter a valid HTTP method")
}

pub fn id() -> String {
    uuid::Uuid::new_v4().to_string()
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Request {
    pub method: String,
    pub url: String,
    pub headers: Vec<Entry>,
    pub params: Vec<Entry>,
    pub body: String,
    pub body_type: BodyType,
    pub text_subtype: TextFormat,
    pub form_subtype: FormFormat,
    pub binary_path: Option<PathBuf>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub binary_base64: Option<String>,
    pub auth_type: AuthType,
    pub credentials: BTreeMap<String, String>,
    pub timeout: u64,
    pub active_request_tab: RequestTab,
    pub active_response_tab: ResponseTab,
}

impl Default for Request {
    fn default() -> Self {
        Self {
            method: "GET".into(),
            url: String::new(),
            headers: Vec::new(),
            params: Vec::new(),
            body: String::new(),
            body_type: BodyType::default(),
            text_subtype: TextFormat::default(),
            form_subtype: FormFormat::default(),
            binary_path: None,
            binary_base64: None,
            auth_type: AuthType::default(),
            credentials: BTreeMap::new(),
            timeout: 30_000,
            active_request_tab: RequestTab::default(),
            active_response_tab: ResponseTab::default(),
        }
    }
}

impl Request {
    pub fn validated_method(value: &str) -> anyhow::Result<String> {
        let method = value.to_ascii_uppercase();
        anyhow::ensure!(method.len() <= 15, "Use at most 15 characters.");
        parse_method(&method)?;
        Ok(method)
    }

    pub fn validated_timeout(value: &str) -> anyhow::Result<u64> {
        value
            .parse::<u64>()
            .ok()
            .filter(|ms| (1..=86_400_000).contains(ms))
            .ok_or_else(|| anyhow::anyhow!("Enter between 1 and 86,400,000 milliseconds."))
    }

    pub fn credential(&self, key: &str) -> &str {
        self.credentials.get(key).map_or_else(
            || match key {
                "apiKeyName" => "X-API-Key",
                "apiKeyLocation" => "header",
                "tokenType" => "Bearer",
                _ => "",
            },
            String::as_str,
        )
    }
}

#[derive(Clone, Copy, Default, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum BodyType {
    #[default]
    None,
    Text,
    Form,
    Binary,
    Graphql,
}

#[derive(Clone, Copy, Default, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TextFormat {
    #[default]
    Raw,
    Json,
    Xml,
    Yaml,
}

#[derive(Clone, Copy, Default, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FormFormat {
    #[default]
    Urlencoded,
    Multipart,
}

#[derive(Clone, Copy, Default, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AuthType {
    #[default]
    None,
    Inherit,
    Basic,
    Bearer,
    ApiKey,
    OAuth2,
    Custom,
}

#[derive(Clone, Copy, Default, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum RequestTab {
    #[default]
    Body,
    Params,
    Headers,
    Auth,
}

#[derive(Clone, Copy, Default, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ResponseTab {
    #[default]
    Body,
    Headers,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct Entry {
    pub id: String,
    pub key: String,
    pub value: String,
    pub enabled: bool,
}

impl Entry {
    pub fn new() -> Self {
        Self {
            id: id(),
            key: String::new(),
            value: String::new(),
            enabled: true,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.key.trim().is_empty() && self.value.trim().is_empty()
    }
}

#[derive(Deserialize, Serialize)]
pub struct Response {
    pub status: u16,
    pub status_text: String,
    #[serde(deserialize_with = "response_headers")]
    pub headers: Vec<(String, String)>,
    pub body: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body_pretty: Option<String>,
    pub response_time: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub browser_url: Option<String>,
    #[serde(default)]
    pub body_size: Option<usize>,
    #[serde(default)]
    pub truncated: bool,
}

impl Response {
    pub fn content_type(&self) -> &str {
        self.headers
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case("content-type"))
            .map_or("", |(_, value)| value.as_str())
    }
}

fn response_headers<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<(String, String)>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Headers {
        Pairs(Vec<(String, String)>),
        Map(BTreeMap<String, String>),
    }

    Ok(match Headers::deserialize(deserializer)? {
        Headers::Pairs(pairs) => pairs,
        Headers::Map(headers) => headers.into_iter().collect(),
    })
}

#[derive(Debug, Deserialize, Serialize)]
pub struct RequestError {
    pub error: String,
    pub status: Option<u16>,
}
