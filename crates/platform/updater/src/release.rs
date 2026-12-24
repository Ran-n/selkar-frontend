/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:25.799670
+ Revised: 	2026/12/24 17:23:35.592788
*/

//! A release as the forges describe it, and their JSON answers turned into one.

use selkar_network::HttpError;
use semver::Version;
use serde_json::Value;
use thiserror::Error;

/// A file attached to a release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asset {
    /// The file's name.
    pub name: String,
    /// The address the file is downloaded from.
    pub url: String,
}

/// A release as a forge describes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    /// The release's version.
    pub version: Version,
    /// The release's web page, for a manual download.
    pub page: String,
    /// The files attached to the release.
    pub assets: Vec<Asset>,
}

impl Release {
    /// The attached file with exactly this name, if the release has one.
    #[must_use]
    pub fn asset(&self, name: &str) -> Option<&Asset> {
        self.assets.iter().find(|asset| asset.name == name)
    }
}

/// Why a source gave no release.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ReleaseError {
    /// The request for the release failed.
    #[error("{0}")]
    Http(#[from] HttpError),
    /// The answer could not be read as JSON.
    #[error("the answer wasn't readable")]
    Unparsable,
    /// A field the answer must have is missing; the name says which.
    #[error("the answer has no {0}")]
    MissingField(&'static str),
    /// The release's tag is not a version number.
    #[error("the tag {0:?} isn't a version")]
    BadTag(String),
    /// The source's check stopped without an answer, by a panic or a thread that could not start.
    #[error("the check stopped unexpectedly")]
    Crashed,
}

/// A tag such as `v1.2.3` or `1.2.3`.
///
/// # Errors
/// When the tag, without a leading `v`, is not a version number.
pub fn parse_tag(tag: &str) -> Result<Version, ReleaseError> {
    let bare = tag.strip_prefix('v').unwrap_or(tag);
    Version::parse(bare).map_err(|_| ReleaseError::BadTag(tag.to_owned()))
}

fn text<'a>(value: &'a Value, field: &'static str) -> Result<&'a str, ReleaseError> {
    value
        .get(field)
        .and_then(Value::as_str)
        .ok_or(ReleaseError::MissingField(field))
}

fn root(bytes: &[u8]) -> Result<Value, ReleaseError> {
    serde_json::from_slice(bytes).map_err(|_| ReleaseError::Unparsable)
}

/// GitHub's `releases/latest`: `tag_name`, `html_url`, `assets[].name` + `browser_download_url`.
///
/// # Errors
/// When the answer is not JSON, or lacks the tag, the page or the assets list.
pub fn parse_github(bytes: &[u8]) -> Result<Release, ReleaseError> {
    let json = root(bytes)?;
    let version = parse_tag(text(&json, "tag_name")?)?;
    let page = text(&json, "html_url")?.to_owned();
    let assets = json
        .get("assets")
        .and_then(Value::as_array)
        .ok_or(ReleaseError::MissingField("assets"))?
        .iter()
        .filter_map(|asset| keep_asset(github_asset(asset)))
        .collect();
    Ok(Release { version, page, assets })
}

fn github_asset(asset: &Value) -> Result<Asset, ReleaseError> {
    Ok(Asset {
        name: text(asset, "name")?.to_owned(),
        url: text(asset, "browser_download_url")?.to_owned(),
    })
}

/// One malformed asset is logged and skipped, so the release's other files still count.
fn keep_asset(read: Result<Asset, ReleaseError>) -> Option<Asset> {
    read.inspect_err(
        |error| tracing::warn!(target: "selkar::update", %error, "a release asset was malformed and skipped"),
    )
    .ok()
}

/// GitLab's `releases/permalink/latest`: `tag_name`, `_links.self`, `assets.links[].name` +
/// `direct_asset_url` (else `url`).
///
/// # Errors
/// When the answer is not JSON, or lacks the tag, the page or the assets list.
pub fn parse_gitlab(bytes: &[u8]) -> Result<Release, ReleaseError> {
    let json = root(bytes)?;
    let version = parse_tag(text(&json, "tag_name")?)?;
    let page = json
        .get("_links")
        .and_then(|links| links.get("self"))
        .and_then(Value::as_str)
        .ok_or(ReleaseError::MissingField("_links.self"))?
        .to_owned();
    let assets = json
        .get("assets")
        .and_then(|assets| assets.get("links"))
        .and_then(Value::as_array)
        .ok_or(ReleaseError::MissingField("assets.links"))?
        .iter()
        .filter_map(|link| keep_asset(gitlab_asset(link)))
        .collect();
    Ok(Release { version, page, assets })
}

fn gitlab_asset(link: &Value) -> Result<Asset, ReleaseError> {
    let url = text(link, "direct_asset_url").or_else(|_| text(link, "url"))?;
    Ok(Asset {
        name: text(link, "name")?.to_owned(),
        url: url.to_owned(),
    })
}

#[cfg(test)]
mod tests;
