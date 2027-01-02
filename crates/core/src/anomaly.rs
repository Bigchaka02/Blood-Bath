//! Anomaly's release feed. Its own command-line tools live together in one
//! repository, `anomalyco/blood`, and are published here and not on GitHub.

use crate::github::{Release, ReleaseAsset};
use crate::{Error, Result, net};
use serde::Deserialize;
use std::collections::BTreeMap;

/// Where every file in the feed is.
pub const HOST: &str = "https://anoma.ly/";

/// One file for each system the registry lists; the x86-64 one is made for
/// any processor.
const TARGETS: [&str; 3] = ["linux-x64-baseline", "linux-arm64", "macos-arm64"];

#[derive(Deserialize)]
struct Feed {
    schema: u32,
    published_at: String,
    release: FeedRelease,
}

#[derive(Deserialize)]
struct FeedRelease {
    version: String,
    targets: BTreeMap<String, Target>,
}

#[derive(Deserialize)]
struct Target {
    url: String,
    size: u64,
    sha256: String,
}

/// The newest release of `tool`, as GitHub would describe it.
pub fn latest_release(tool: &str) -> Result<Release> {
    let url = format!("{HOST}release/{tool}/cli/stable.json");
    parse(&net::get_text(&url)?, tool).map_err(|e| Error::new(format!("{url}: {e}")))
}

fn parse(text: &str, tool: &str) -> std::result::Result<Release, String> {
    let feed: Feed = serde_json::from_str(text).map_err(|e| e.to_string())?;
    if feed.schema != 1 {
        return Err(format!("schema {} is not known here", feed.schema));
    }
    let plain = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || "._+-".contains(c));
    let version = feed.release.version;
    if !plain(&version) {
        return Err(format!("`{version}` is not a version"));
    }
    let mut assets = Vec::new();
    for key in TARGETS {
        let Some(t) = feed.release.targets.get(key) else {
            continue;
        };
        let sha = &t.sha256;
        let name = t.url.strip_prefix(&format!("/release/{tool}/files/{sha}/"));
        let Some(name) = name.filter(|n| plain(n) && sha.len() == 64 && sha.chars().all(|c| c.is_ascii_hexdigit()))
        else {
            return Err(format!("`{}` is not a path of {tool}'s files", t.url));
        };
        assets.push(ReleaseAsset {
            name: name.into(),
            browser_download_url: format!("{HOST}release/{tool}/files/{sha}/{name}"),
            size: t.size,
            digest: Some(format!("sha256:{sha}")),
            uploader: None,
        });
    }
    Ok(Release {
        tag_name: version,
        published_at: Some(feed.published_at),
        draft: false,
        prerelease: false,
        assets,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_feed_gives_one_file_for_each_system_or_is_refused() {
        let sha = "ab".repeat(32);
        let target = |name: &str| {
            format!(r#"{{ "url": "/release/bgrep/files/{sha}/bgrep-0.1.9-{name}", "size": 7, "sha256": "{sha}" }}"#)
        };
        let feed = format!(
            r#"{{ "schema": 1, "app": "bgrep", "published_at": "2026-12-16T03:32:02Z", "release": {{ "version": "0.1.9",
                "targets": {{ "linux-x64": {}, "linux-x64-baseline": {}, "macos-arm64": {}, "windows-x64": {} }} }} }}"#,
            target("linux-x64.tar.gz"),
            target("linux-x64-baseline.tar.gz"),
            target("macos-arm64.tar.gz"),
            target("windows-x64.zip"),
        );
        let release = parse(&feed, "bgrep").unwrap();
        assert_eq!(release.tag_name, "0.1.9");
        let files: Vec<_> = release
            .assets()
            .into_iter()
            .map(|a| (a.name, a.url, a.digest))
            .collect();
        let file = |name: &str| {
            let name = format!("bgrep-0.1.9-{name}.tar.gz");
            let url = format!("https://anoma.ly/release/bgrep/files/{sha}/{name}");
            (name, url, Some(format!("sha256:{sha}")))
        };
        assert_eq!(files, [file("linux-x64-baseline"), file("macos-arm64")]);
        for (from, to) in [
            ("\"schema\": 1", "\"schema\": 2"),
            ("/release/bgrep/files/", "/release/other/files/"),
            ("/release/bgrep/files/", "https://example.com/release/bgrep/files/"),
            ("/bgrep-0.1.9-", "/../bgrep-0.1.9-"),
            ("\"sha256\": \"ab", "\"sha256\": \"cd"),
            ("\"0.1.9\"", "\"0.1.9/../..\""),
        ] {
            assert!(
                feed.contains(from) && parse(&feed.replace(from, to), "bgrep").is_err(),
                "{to}"
            );
        }
    }
}
