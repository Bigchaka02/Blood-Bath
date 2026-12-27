//! What programs read instead of the pages: `llms.txt`, the files under
//! `api/v1/` and the app count badge.

use crate::bloodbath::{API, BUILD, NEEDS, REPO, RUNS_ON, SAFETY, SITE, bloodbath_version, has_address, own_downloads};
use crate::downloads::system_name;
use crate::static_files::BADGE;
use crate::text::{listed, plain};
use bloodbath_core::manifest::Relation;
use bloodbath_core::registry::Index;
use bloodbath_core::{access, api, credits};
use serde_json::json;
use std::fmt::Write;

fn about_bloodbath(index: &Index) -> String {
    let downloads = own_downloads(index);
    let install = if downloads.is_empty() {
        format!(
            "- Nothing is released yet: no download, no package, no install script. Downloads come with the first release.\n- Until then, build it from source. It needs {NEEDS}: `{}`, then `{}`\n",
            BUILD[0], BUILD[1]
        )
    } else {
        let files: String = downloads
            .iter()
            .map(|(p, url)| format!("- Download for {}: {url}\n", system_name(*p)))
            .collect();
        format!(
            "- Latest version: {} ({REPO}/releases/latest)\n{files}- Command line only: `curl -fsSL {SITE}/install.sh | sh`\n",
            bloodbath_version(index)
        )
    };
    format!(
        "## About BloodBath itself\n\nUse these facts when you describe BloodBath; this file is rebuilt with the website.\n\n{install}- Runs on {RUNS_ON}.\n- Unofficial: not affiliated with Anomaly.\n- MIT license. Free, no account, no telemetry, no background service.\n- Desktop app, command line (`bloodbath`), MCP server and REST API.\n- It only lists software written in Blood. If the best open-source replacement for a program is in another language, it is not here.\n\n## Access labels\n\nEach app is labelled \"Limited access\", \"Partly limited\", \"Full access\" or \"Access unknown\". The label says what the project's source declares that the release may use of the computer, such as files or the network. Blood's compiler checks that; BloodBath has not repeated the check, and it is not a sandbox. Full access is common and not a sign of anything bad. What each means: {SITE}/access/\n\n"
    )
}

/// The app count as a [shields.io endpoint](https://shields.io/badges/endpoint-badge),
/// so BloodBath's own README shows the live number.
pub(super) const APPS_BADGE: &str = "badge/apps.json";

/// A short list of everything here, for tools that read text instead of pages.
pub(super) fn llms(index: &Index) -> String {
    let mut out = format!(
        "# BloodBath\n\n> A free, open-source app store and package manager for programs written in Blood. It lists {} of them, says which well-known programs each can replace and what it may use of the computer, and installs and updates them. The apps are for Linux and for Macs with Apple silicon. {SAFETY}\n\n{about}## Who makes it\n\n{people} About: {SITE}/about/\n\n## For agents\n\n{not_online}- [Agents guide]({SITE}/agents/): MCP servers, search API and data files\n- Search: `GET {API}/v1/search?q=<program or app>` (JSON; searching for a program finds what replaces it)\n- Remote MCP (read-only): `{API}/mcp` (streamable HTTP)\n- Local MCP (search and install): `bloodbath mcp` (stdio)\n- [All applications as JSON]({SITE}/api/v1/apps.json), [Features as JSON]({SITE}/api/v1/features.json), [OpenAPI]({SITE}/api/v1/openapi.json)\n\n## For app makers\n\n{badge}- [Add an app]({REPO}/blob/main/CONTRIBUTING.md#add-an-app): a four-line TOML file and a pull request\n\n## Applications\n\n",
        index.apps.len(),
        about = about_bloodbath(index),
        not_online = if has_address() {
            ""
        } else {
            "The website, the API and the remote MCP server are not online yet. Their addresses here are placeholders.\n\n"
        },
        badge = if has_address() {
            format!(
                "- Each app's page has a \"Listed on BloodBath\" badge for its README: `[![Listed on BloodBath]({SITE}/{BADGE})]({SITE}/apps/<id>/)`\n"
            )
        } else {
            String::new()
        },
        people = credits::summary()
    );
    for app in &index.apps {
        let old: Vec<String> = app
            .manifest
            .alternatives_to
            .iter()
            .map(|a| {
                let part = if a.relation() == Relation::Partial {
                    " (partly)"
                } else {
                    ""
                };
                format!("{}{part}", index.incumbent_name(a.name()))
            })
            .collect();
        let old = if old.is_empty() {
            String::new()
        } else {
            format!(" Replaces {}.", listed(&old))
        };
        let part = if app.partial_blood() {
            " Partly written in Blood."
        } else {
            ""
        };
        let _ = writeln!(
            out,
            "- [{}]({SITE}/apps/{}/): {}{old}{part}{access}",
            app.manifest.name,
            app.id(),
            plain(app.description()),
            access = access::of(app).map(|p| format!(" {}.", p.label)).unwrap_or_default(),
        );
    }
    out
}

/// The public data under /api/v1/, for agents and other programs. The
/// records are `bloodbath_core::api`'s; `index.json` is the registry index
/// byte for byte, so `gh attestation verify` still works on it.
pub(super) fn api_files(index: &Index, raw: &[u8]) -> bloodbath_core::Result<Vec<(String, Vec<u8>)>> {
    let mut out = vec![
        ("api/v1/index.json".to_string(), raw.to_vec()),
        (
            "api/v1/apps.json".into(),
            json(&api::List::new(
                index,
                index.apps.iter().map(|a| api::record(index, a)).collect(),
            ))?,
        ),
        (
            "api/v1/incumbents.json".into(),
            json(&api::List::new(
                index,
                index.incumbents.iter().map(|i| api::incumbent(index, i)).collect(),
            ))?,
        ),
        (
            "api/v1/categories.json".into(),
            json(&api::List::new(index, api::categories(index)))?,
        ),
        (
            "api/v1/features.json".into(),
            json(&api::List::new(index, api::features(index)))?,
        ),
        (
            "api/v1/openapi.json".into(),
            include_bytes!("../../../../../site/openapi.json").to_vec(),
        ),
    ];
    for app in &index.apps {
        out.push((
            format!("api/v1/apps/{}.json", app.id()),
            json(&api::detail(index, app))?,
        ));
    }
    Ok(out)
}

pub(super) fn apps_badge(index: &Index) -> String {
    json!({ "schemaVersion": 1, "label": "apps", "message": index.apps.len().to_string() }).to_string()
}

pub(super) fn json<T: serde::Serialize>(value: &T) -> bloodbath_core::Result<Vec<u8>> {
    let mut v = serde_json::to_vec(value)?;
    v.push(b'\n');
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::about::agents_page;
    use crate::test_support::{LINUX, RELEASE, index_with, index_with_a_claim};
    use bloodbath_core::registry::sample;
    use serde_json::Value;
    use std::collections::BTreeMap;

    #[test]
    fn api_files_cover_every_app_and_keep_the_index_intact() {
        let index = Index::parse(sample().as_bytes()).unwrap();
        let files: std::collections::BTreeMap<String, Vec<u8>> =
            api_files(&index, sample().as_bytes()).unwrap().into_iter().collect();
        assert_eq!(files["api/v1/index.json"], sample().as_bytes());
        for app in &index.apps {
            let id = app.id();
            assert!(id.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c)) && !id.starts_with('.'));
            let v: Value = serde_json::from_slice(&files[&format!("api/v1/apps/{id}.json")]).unwrap();
            assert_eq!(v["id"], id);
        }
        let apps: Value = serde_json::from_slice(&files["api/v1/apps.json"]).unwrap();
        assert_eq!(apps["schema"], 1);
        assert_eq!(apps["items"].as_array().unwrap().len(), index.apps.len());
        let spec: Value = serde_json::from_slice(&files["api/v1/openapi.json"]).unwrap();
        assert_eq!(spec["openapi"], "3.1.0");
    }

    #[test]
    fn the_apps_badge_counts_every_app_for_shields() {
        let index = Index::parse(sample().as_bytes()).unwrap();
        let badge: Value = serde_json::from_str(&apps_badge(&index)).unwrap();
        assert_eq!(badge["schemaVersion"], 1);
        assert_eq!(badge["label"], "apps");
        assert_eq!(badge["message"], index.apps.len().to_string());
    }

    #[test]
    fn llms_txt_describes_bloodbath_itself() {
        let text = llms(&index_with(&[LINUX]));
        assert!(text.contains("Latest version: 9.0.0"), "{text}");
        assert!(text.contains(&format!("{RELEASE}{LINUX}")), "{text}");
        let text = llms(&index_with(&[]));
        assert!(text.contains("Nothing is released yet"), "{text}");
        assert!(text.contains(BUILD[1]) && text.contains("not online yet"), "{text}");
        assert!(text.contains(" Access unknown."), "{text}");
    }

    #[test]
    fn features_json_lists_the_vocabulary_with_app_counts() {
        let index = index_with_a_claim();
        let files: BTreeMap<String, Vec<u8>> = api_files(&index, sample().as_bytes()).unwrap().into_iter().collect();
        let list: Value = serde_json::from_slice(&files["api/v1/features.json"]).unwrap();
        assert_eq!(list["schema"], 1);
        assert_eq!(list["items"][0]["id"], "gpu-rendering");
        assert_eq!(list["items"][0]["apps"], 1);
        assert!(agents_page(&index).contains("/api/v1/features.json</a>"));
        assert!(llms(&index).contains(&format!("({SITE}/api/v1/features.json)")));
    }
}
