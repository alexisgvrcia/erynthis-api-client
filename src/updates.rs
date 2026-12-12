use std::{io::Read, time::Duration};

use anyhow::Result;

use crate::http;

pub const RELEASES: &str = "https://github.com/alexisgvrcia/erynthis-api-client/releases/latest";

pub fn latest_release() -> Result<Option<String>> {
    const URL: &str =
        "https://api.github.com/repos/alexisgvrcia/erynthis-api-client/releases/latest";
    #[derive(serde::Deserialize)]
    struct Release {
        tag_name: String,
    }

    let response = http::client()?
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
