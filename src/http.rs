use std::{
    collections::BTreeMap,
    fs::File,
    io::{BufRead, BufReader, Read},
    sync::OnceLock,
    time::{Duration, Instant},
};

use anyhow::{Context as _, Result, bail, ensure};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use reqwest::{
    Method, Url,
    blocking::{Body, Client, RequestBuilder, multipart},
    header::{AUTHORIZATION, CONTENT_TYPE, HeaderMap, HeaderName, HeaderValue},
};

use crate::workspace::{
    AuthType, BodyType, FormFormat, Request, RequestError, Response, TextFormat,
};

fn client() -> Result<&'static Client> {
    static CLIENT: OnceLock<Result<Client, reqwest::Error>> = OnceLock::new();
    CLIENT
        .get_or_init(|| {
            Client::builder()
                .redirect(reqwest::redirect::Policy::custom(|redirect| {
                    if redirect.previous().len() >= 10
                        || redirect
                            .previous()
                            .first()
                            .is_some_and(|url| url.origin() != redirect.url().origin())
                    {
                        redirect.stop()
                    } else {
                        redirect.follow()
                    }
                }))
                .build()
        })
        .as_ref()
        .map_err(|error| anyhow::anyhow!("Could not start the HTTP client: {error}"))
}

pub fn latest_release() -> Result<Option<String>> {
    const URL: &str =
        "https://api.github.com/repos/alexisgvrcia/erynthis-api-client/releases/latest";
    #[derive(serde::Deserialize)]
    struct Release {
        tag_name: String,
    }

    let response = client()?
        .get(URL)
        .header(
            "User-Agent",
            concat!("Erynthis/", env!("CARGO_PKG_VERSION")),
        )
        .header("Accept", "application/vnd.github+json")
        .timeout(Duration::from_secs(8))
        .send()?
        .error_for_status()?;
    let release: Release = serde_json::from_reader(response.take(256 * 1024))?;
    let latest = semver::Version::parse(release.tag_name.trim_start_matches('v'))?;
    let installed = semver::Version::parse(env!("CARGO_PKG_VERSION"))?;
    Ok((latest > installed).then(|| latest.to_string()))
}

pub fn execute(
    request: Request,
    variables: BTreeMap<String, String>,
) -> Result<Response, RequestError> {
    let start = Instant::now();
    let (url, headers) = address_and_headers(&request, &variables).map_err(failure)?;
    let method = parse_method(&request.method).map_err(failure)?;
    let browser_navigation = method == Method::GET && !uses_query_auth(&request);
    let builder = client()
        .map_err(failure)?
        .request(method, url)
        .timeout(Duration::from_millis(request.timeout.max(1)));
    let mut response = with_body(builder, &request, &variables, headers)
        .map_err(failure)?
        .send()
        .map_err(|error| failure(error.without_url().into()))?;

    let status = response.status();
    let browser_url = browser_navigation.then(|| {
        let mut url = response.url().clone();
        let _ = url.set_password(None);
        let _ = url.set_username("");
        url.to_string()
    });
    let content_type = response
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<mime::Mime>().ok());
    let mut headers: Vec<_> = response
        .headers()
        .iter()
        .map(|(name, value)| {
            (
                name.to_string(),
                String::from_utf8_lossy(value.as_bytes()).into_owned(),
            )
        })
        .collect();
    headers.sort_by(|left, right| left.0.cmp(&right.0));

    let mut bytes = Vec::new();
    response
        .read_to_end(&mut bytes)
        .map_err(|error| RequestError {
            error: format!("Could not read the response body: {error}"),
            status: Some(status.as_u16()),
        })?;
    let response_time = start.elapsed().as_millis() as u64;
    let body_size = Some(bytes.len());
    let encoding = content_type
        .as_ref()
        .and_then(|content_type| content_type.get_param(mime::CHARSET))
        .and_then(|charset| encoding_rs::Encoding::for_label(charset.as_str().as_bytes()))
        .unwrap_or(encoding_rs::UTF_8);
    let (text, _, _) = encoding.decode(&bytes);
    let body = text.into_owned();
    let body_pretty = serde_json::from_str::<serde_json::Value>(&body)
        .ok()
        .and_then(|value| serde_json::to_string_pretty(&value).ok())
        .filter(|pretty| pretty != &body);

    Ok(Response {
        status: status.as_u16(),
        status_text: status.canonical_reason().unwrap_or("").into(),
        headers,
        body,
        body_pretty,
        response_time,
        browser_url,
        body_size,
        truncated: false,
    })
}

fn failure(error: anyhow::Error) -> RequestError {
    RequestError {
        error: format!("{error:#}"),
        status: None,
    }
}

pub fn parse_method(method: &str) -> Result<Method> {
    Method::from_bytes(method.trim().as_bytes()).context("Enter a valid HTTP method")
}

fn resolve(text: &str, variables: &BTreeMap<String, String>) -> String {
    let mut result = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((prefix, tail)) = rest.split_once("{{") {
        let Some((key, remaining)) = tail.split_once("}}") else {
            break;
        };
        result.push_str(prefix);
        if let Some(value) = variables.get(key.trim()) {
            result.push_str(value);
        } else {
            result.push_str("{{");
            result.push_str(key);
            result.push_str("}}");
        }
        rest = remaining;
    }
    result.push_str(rest);
    result
}

pub fn url_with_params(request: &Request, resolve: impl Fn(&str) -> String) -> String {
    let address = resolve(&request.url);
    let address = address.trim();
    if address.is_empty() {
        return String::new();
    }
    let params = request.params.iter().filter_map(|row| {
        if !row.enabled {
            return None;
        }
        let key = resolve(&row.key);
        (!key.trim().is_empty()).then(|| (key, resolve(&row.value)))
    });
    let encoded = url::form_urlencoded::Serializer::new(String::new())
        .extend_pairs(params)
        .finish();
    if encoded.is_empty() {
        return address.to_owned();
    }
    let (base, fragment) = address.split_at(address.find('#').unwrap_or(address.len()));
    let separator = if !base.contains('?') {
        "?"
    } else if base.ends_with('?') || base.ends_with('&') {
        ""
    } else {
        "&"
    };
    format!("{base}{separator}{encoded}{fragment}")
}

fn address_and_headers(
    request: &Request,
    variables: &BTreeMap<String, String>,
) -> Result<(Url, HeaderMap)> {
    let resolve = |text: &str| resolve(text, variables);
    let address = url_with_params(request, resolve);
    let mut url = Url::parse(&address).context("Enter a valid HTTP or HTTPS URL")?;
    ensure!(
        matches!(url.scheme(), "http" | "https"),
        "Use an HTTP or HTTPS URL"
    );
    let mut headers = HeaderMap::new();
    for row in request.headers.iter().filter(|row| row.enabled) {
        let key = resolve(&row.key);
        if !key.trim().is_empty() {
            let (name, value) = header(&key, &resolve(&row.value))?;
            headers.append(name, value);
        }
    }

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
    Ok((url, headers))
}

fn uses_query_auth(request: &Request) -> bool {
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

#[cfg(target_os = "macos")]
pub fn remove_legacy_auth_copy(request: &mut Request) {
    if !uses_query_auth(request)
        && let Ok(Some((name, value))) = auth_pair(request, |key| request.credential(key).into())
    {
        request
            .headers
            .retain(|row| !row.key.trim().eq_ignore_ascii_case(&name) || row.value != value);
    }
}

fn header(key: &str, value: &str) -> Result<(HeaderName, HeaderValue)> {
    let name = HeaderName::from_bytes(key.trim().as_bytes())
        .context("A request header has an invalid name")?;
    let value = HeaderValue::from_str(value)
        .with_context(|| format!("Header {name} has an invalid value"))?;
    Ok((name, value))
}

fn with_body(
    builder: RequestBuilder,
    request: &Request,
    variables: &BTreeMap<String, String>,
    mut headers: HeaderMap,
) -> Result<RequestBuilder> {
    let mut content_type = None;
    let builder = match request.body_type {
        BodyType::None => builder,
        BodyType::Text => {
            content_type = Some(match request.text_subtype {
                TextFormat::Raw => "text/plain; charset=utf-8",
                TextFormat::Json => "application/json",
                TextFormat::Xml => "application/xml",
                TextFormat::Yaml => "application/yaml",
            });
            builder.body(resolve(&request.body, variables))
        }
        BodyType::Graphql => {
            let query = resolve(&request.body, variables);
            let encode_as_json = !headers.get(CONTENT_TYPE).is_some_and(|value| {
                value
                    .to_str()
                    .is_ok_and(|value| value.starts_with("application/graphql"))
            });
            if encode_as_json {
                content_type = Some("application/json");
            }
            let body = if encode_as_json
                && !serde_json::from_str::<serde_json::Value>(&query)
                    .is_ok_and(|value| value.get("query").is_some())
            {
                serde_json::json!({ "query": query }).to_string()
            } else {
                query
            };
            builder.body(body)
        }
        BodyType::Form if request.form_subtype == FormFormat::Multipart => {
            let text = resolve(&request.body, variables);
            let mut form = multipart::Form::new();
            for (index, line) in text.lines().enumerate() {
                if line.trim().is_empty() {
                    continue;
                }
                let (key, value) = line
                    .split_once('=')
                    .filter(|(key, _)| !key.trim().is_empty())
                    .with_context(|| {
                        format!("Multipart line {} needs a name=value pair", index + 1)
                    })?;
                form = form.text(key.trim().to_owned(), value.to_owned());
            }
            headers.remove(CONTENT_TYPE);
            builder.multipart(form)
        }
        BodyType::Form => {
            content_type = Some("application/x-www-form-urlencoded");
            let text = resolve(&request.body, variables);
            let encoded: String = url::form_urlencoded::Serializer::new(String::new())
                .extend_pairs(url::form_urlencoded::parse(text.as_bytes()))
                .finish();
            builder.body(encoded)
        }
        BodyType::Binary => {
            if let Some(path) = &request.binary_path {
                let metadata =
                    std::fs::metadata(path).context("Could not open the selected binary file")?;
                ensure!(
                    metadata.is_file(),
                    "Choose a regular file for the binary body"
                );
                let mut file = BufReader::new(
                    File::open(path).context("Could not open the selected binary file")?,
                );
                content_type = Some(detect_binary_type(
                    file.fill_buf()
                        .context("Could not read the selected binary file")?,
                ));
                builder.body(Body::sized(file, metadata.len()))
            } else if let Some(data) = &request.binary_base64 {
                let bytes = STANDARD
                    .decode(data.trim())
                    .context("Invalid saved binary body; select the file again")?;
                content_type = Some(detect_binary_type(&bytes));
                builder.body(bytes)
            } else {
                bail!("Choose a file for the binary body");
            }
        }
    };
    Ok(builder.headers(with_content_type(headers, content_type)))
}

fn detect_binary_type(bytes: &[u8]) -> &'static str {
    match bytes {
        [0xff, 0xd8, 0xff, ..] => "image/jpeg",
        [0x89, b'P', b'N', b'G', ..] => "image/png",
        [b'G', b'I', b'F', b'8', ..] => "image/gif",
        [b'%', b'P', b'D', b'F', ..] => "application/pdf",
        [b'P', b'K', 3, 4, ..] | [b'P', b'K', 5, 6, ..] | [b'P', b'K', 7, 8, ..] => {
            "application/zip"
        }
        bytes
            if !bytes.is_empty()
                && bytes
                    .iter()
                    .all(|byte| byte.is_ascii_graphic() || byte.is_ascii_whitespace()) =>
        {
            "text/plain"
        }
        _ => "application/octet-stream",
    }
}

fn with_content_type(mut headers: HeaderMap, content_type: Option<&'static str>) -> HeaderMap {
    if let Some(content_type) = content_type {
        headers
            .entry(CONTENT_TYPE)
            .or_insert(HeaderValue::from_static(content_type));
    }
    headers
}

#[cfg(test)]
mod tests {
    use std::{
        io::{BufRead, BufReader, Write},
        net::TcpListener,
        thread,
    };

    use super::*;
    use crate::workspace::Entry;

    #[test]
    fn generated_url_preserves_templates_and_existing_query_before_the_fragment() {
        let request = Request {
            url: "{{ api }}/users?existing=a%20b#section".into(),
            params: vec![
                Entry {
                    key: "names[]".into(),
                    value: "José + Ada".into(),
                    ..Entry::new()
                },
                Entry {
                    key: "flag".into(),
                    ..Entry::new()
                },
                Entry {
                    key: "hidden".into(),
                    enabled: false,
                    ..Entry::new()
                },
            ],
            ..Request::default()
        };
        assert_eq!(
            url_with_params(&request, str::to_owned),
            "{{ api }}/users?existing=a%20b&names%5B%5D=Jos%C3%A9+%2B+Ada&flag=#section"
        );
    }

    #[test]
    fn keeps_the_full_body_past_the_editor_preview_limit() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let body_len = 2 * 1024 * 1024 + 1;
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            for line in BufReader::new(&stream).lines() {
                if line.unwrap().is_empty() {
                    break;
                }
            }
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {body_len}\r\nConnection: close\r\n\r\n"
            )
            .unwrap();
            stream.write_all(&vec![b'x'; body_len]).unwrap();
        });
        let request = Request {
            url: format!("http://{address}/"),
            timeout: 5_000,
            ..Request::default()
        };
        let response = execute(request, BTreeMap::new()).unwrap();
        server.join().unwrap();
        assert_eq!(response.body.len(), body_len);
        assert_eq!(response.body_size, Some(body_len));
        assert_eq!(response.browser_url, Some(format!("http://{address}/")));
        assert!(!response.truncated);
    }

    #[test]
    fn sends_query_auth_and_encoded_form_and_preserves_duplicate_response_headers() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut reader = BufReader::new(&mut stream);
            let mut request = String::new();
            reader.read_line(&mut request).unwrap();
            assert_eq!(
                request,
                "POST /test?existing=a%20b&flag=&key=a%2Bb%24 HTTP/1.1\r\n"
            );
            let mut headers = String::new();
            loop {
                let mut line = String::new();
                assert_ne!(reader.read_line(&mut line).unwrap(), 0);
                if line == "\r\n" {
                    break;
                }
                headers.push_str(&line);
            }
            assert!(headers.contains("content-type: application/x-www-form-urlencoded"));
            let expected = b"a=one+two&b=%2B%21";
            let mut body = [0; 18];
            reader.read_exact(&mut body).unwrap();
            assert_eq!(&body, expected);
            stream
                .write_all(b"HTTP/1.1 201 Created\r\nContent-Length: 7\r\nSet-Cookie: a=1\r\nSet-Cookie: b=2\r\n\r\n{\"a\":1}")
                .unwrap();
        });
        let request = Request {
            method: "POST".into(),
            url: "http://{{ address }}/test?existing=a%20b#fragment".into(),
            params: vec![Entry {
                key: "flag".into(),
                ..Entry::new()
            }],
            auth_type: AuthType::ApiKey,
            credentials: [
                ("apiKey".into(), "{{ key.with.dot }}".into()),
                ("apiKeyName".into(), "key".into()),
                ("apiKeyLocation".into(), "query".into()),
            ]
            .into(),
            body_type: BodyType::Form,
            body: "a=one+two&b=%2B%21".into(),
            timeout: 5_000,
            ..Request::default()
        };
        let response = execute(
            request,
            [
                ("address".into(), address.to_string()),
                ("key.with.dot".into(), "a+b$".into()),
            ]
            .into(),
        )
        .unwrap();
        server.join().unwrap();
        assert_eq!(response.status, 201);
        assert!(response.browser_url.is_none());
        assert_eq!(response.body_pretty.as_deref(), Some("{\n  \"a\": 1\n}"));
        assert_eq!(
            response
                .headers
                .iter()
                .filter(|(key, _)| key == "set-cookie")
                .count(),
            2
        );
    }
}
