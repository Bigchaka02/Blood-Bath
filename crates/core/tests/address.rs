//! The website and its API can move to another address with one change, to
//! `SITE` in `src/api.rs`.

use bloodbath_core::api::{API, SITE, base};
use bloodbath_core::registry::sample;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

fn repo(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(path)
}

/// Every file below `dir`, by its path from there.
fn files(dir: &Path, from: &str, out: &mut BTreeMap<String, Vec<u8>>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name = format!("{from}{}", path.file_name().unwrap().to_str().unwrap());
        if path.is_dir() {
            files(&path, &format!("{name}/"), out);
        } else {
            out.insert(name, std::fs::read(&path).unwrap());
        }
    }
}

#[test]
fn no_link_on_the_website_leaves_its_path() {
    let dir = std::env::temp_dir().join(format!("bloodbath-address-{}", std::process::id()));
    let (web, out) = (dir.join("web"), dir.join("out"));
    std::fs::create_dir_all(&web).unwrap();
    for name in ["site", "home"] {
        std::fs::write(web.join(format!("{name}.js")), "export { __wbg_init as default };").unwrap();
        std::fs::write(web.join(format!("{name}_bg.wasm")), name).unwrap();
    }
    std::fs::write(dir.join("index.json"), sample()).unwrap();
    let run = Command::new(env!("CARGO_BIN_EXE_bloodbath-site"))
        .env("BLOODBATH_PICTURES", "skip")
        .args([&dir.join("index.json"), &out, &web])
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let mut site = BTreeMap::new();
    files(&out, "", &mut site);
    std::fs::remove_dir_all(&dir).unwrap();

    let root = format!("{SITE}/");
    let mut links = 0;
    for (name, bytes) in &site {
        // Data, and the installer, which has paths on the visitor's computer.
        if [".json", ".png", ".ico", ".wasm", ".woff2", "install.sh"]
            .iter()
            .any(|end| name.ends_with(end))
        {
            continue;
        }
        let text = std::str::from_utf8(bytes).unwrap();
        let local = ["\"/", "'/", "url(/"]
            .iter()
            .flat_map(|start| text.split(start).skip(1));
        // The end of a tag, as in `<path d=""/>`.
        let local = local.filter(|l| !l.starts_with('>'));
        let whole = text.split(&root).skip(1).map(|l| (true, l));
        for (whole, link) in local.map(|l| (false, l)).chain(whole) {
            let link = link
                .split(['"', '\'', ')', '<', '>', ' ', '`', '\n', '&', '?', '#'])
                .next()
                .unwrap();
            let path = if whole {
                link
            } else {
                let under = format!("/{link}");
                let path = under.strip_prefix(&format!("{}/", base()));
                let path = path.unwrap_or_else(|| panic!("{name} links to /{link}"));
                &path.to_string()
            };
            // What the Worker answers, and the examples with an id left open.
            let answered = [
                "api/v1/search",
                "api/v1/alternatives/",
                "api/v1/apps/",
                "api/mcp",
                "apps/",
            ];
            let file = if path.is_empty() || path.ends_with('/') {
                format!("{path}index.html")
            } else {
                path.to_string()
            };
            assert!(
                site.contains_key(&file) || whole && answered.iter().any(|a| path.starts_with(a)),
                "{name} links to {path}"
            );
            links += 1;
        }
    }
    assert!(links > 1000, "{links}");
    let headers = String::from_utf8(site["_headers"].clone()).unwrap();
    assert!(headers.starts_with(&format!(
        "{}/v1/*\n",
        API.trim_start_matches(&SITE[..SITE.len() - base().len()])
    )));
}

#[test]
fn files_that_cannot_read_the_address_agree_with_it() {
    let host = SITE.trim_start_matches("https://").split('/').next().unwrap();
    for file in [
        "packaging/nfpm.yaml",
        "site/install.ps1",
        "site/install.sh",
        "site/openapi.json",
        "site/programs/NOTICES.txt",
    ] {
        let text = std::fs::read_to_string(repo(file)).unwrap();
        assert!(text.contains(SITE), "{file} does not name {SITE}");
        assert_eq!(text.matches(host).count(), text.matches(SITE).count(), "{file}");
    }
    let spec = std::fs::read_to_string(repo("site/openapi.json")).unwrap();
    assert!(spec.contains(&format!(r#""servers": [{{ "url": "{API}" }}]"#)));

    let worker = std::fs::read_to_string(repo("worker/wrangler.jsonc")).unwrap();
    for end in ["", "/*"] {
        let route = format!(r#"{{ "pattern": "{host}{}{end}", "zone_name": "{host}" }}"#, base());
        assert!(worker.contains(&route), "no route {route}");
    }
    assert_eq!(worker.matches("\"pattern\"").count(), 2);
    assert!(worker.contains(&format!(r#""base_path": "{}""#, base())));
}
