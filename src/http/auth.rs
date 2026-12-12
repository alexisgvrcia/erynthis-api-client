use anyhow::{Result, ensure};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use reqwest::{
    Url,
    header::{AUTHORIZATION, HeaderMap},
};

use super::header;
use crate::models::{AuthType, Request};

pub(super) fn apply_auth(
    request: &Request,
    resolve: impl Fn(&str) -> String,
    url: &mut Url,
    headers: &mut HeaderMap,
) -> Result<()> {
    if let Some((key, value)) = auth_pair(request, |key| resolve(request.credential(key)))? {
        if uses_query_auth(request) {
            let key = key.trim();
            if url.query_pairs().any(|(name, _)| name == key) {
                let pairs: Vec<_> = url
                    .query_pairs()
                    .filter(|(name, _)| name != key)
                    .map(|(name, value)| (name.into_owned(), value.into_owned()))
                    .collect();
                url.query_pairs_mut().clear().extend_pairs(pairs);
            }
            url.query_pairs_mut().append_pair(key, &value);
        } else {
            let (name, mut value) = header(&key, &value)?;
            value.set_sensitive(true);
            headers.insert(name, value);
        }
    }
    Ok(())
}

pub(super) fn uses_query_auth(request: &Request) -> bool {
    request.auth_type == AuthType::ApiKey && request.credential("apiKeyLocation") == "query"
}

fn auth_pair(
    request: &Request,
    credential: impl Fn(&str) -> String,
) -> Result<Option<(String, String)>> {
    Ok(match request.auth_type {
        AuthType::None | AuthType::Inherit => None,
        AuthType::Basic => {
            let username = credential("username");
            ensure!(!username.is_empty(), "Enter a username in the Auth tab");
            ensure!(
                !username.contains(':'),
                "A Basic auth username cannot contain a colon"
            );
            let value = STANDARD.encode(format!("{username}:{}", credential("password")));
            Some((AUTHORIZATION.to_string(), format!("Basic {value}")))
        }
        AuthType::Bearer | AuthType::OAuth2 => {
            let token = credential(if request.auth_type == AuthType::Bearer {
                "token"
            } else {
                "accessToken"
            });
            ensure!(!token.trim().is_empty(), "Enter a token in the Auth tab");
            Some((
                AUTHORIZATION.to_string(),
                format!("{} {}", credential("tokenType").trim(), token.trim()),
            ))
        }
        AuthType::ApiKey => {
            let name = credential("apiKeyName");
            let value = credential("apiKey");
            ensure!(
                !name.trim().is_empty() && !value.is_empty(),
                "Enter an API key name and value in the Auth tab"
            );
            Some((name, value))
        }
        AuthType::Custom => {
            let name = credential("customKey");
            ensure!(
                !name.trim().is_empty(),
                "Enter a header name in the Auth tab"
            );
            Some((name, credential("customValue")))
        }
    })
}
