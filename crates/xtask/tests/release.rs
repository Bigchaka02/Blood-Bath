//! .github/workflows/release.yml, with a stand-in for `cargo`: the files it
//! packs are the ones that site/install.sh and the self-updater look for.

#![cfg(all(target_os = "linux", target_arch = "x86_64"))]

use bloodbath_core::assets::Asset;
use bloodbath_core::platform::Platform;
use bloodbath_core::self_update;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// `cargo build` makes a program that says which build it is; `cargo xtask
/// packages` a package of each kind.
const CARGO: &str = r#"#!/usr/bin/env bash
case "$*" in
  *" --no-default-features --target $COMMANDS_TARGET "*) out=target/cli/$COMMANDS_TARGET/release edition=commands ;;
  build*" --target $TARGET") out=target/$TARGET/release edition=window ;;
  "xtask packages v1.2.3 $TARGET "*" dist") touch dist/bloodbath.deb dist/bloodbath.rpm; exit ;;
  *) echo "unexpected: $*" >&2; exit 9 ;;
esac
mkdir -p "$out"
printf '#!/bin/sh\n# %s\necho "bloodbath 1.2.3"\n' "$edition" > "$out/bloodbath"
chmod +x "$out/bloodbath"
"#;

/// Hands out the files in `$DIST` as those of the release v1.2.3.
const CURL: &str = r#"#!/usr/bin/env bash
base=https://github.com/Bigchaka02/Blood-Bath/releases/download/v1.2.3/
for a in "$@"; do case "$a" in "$base"*) name=${a#"$base"} ;; esac; out=$a; done
cp "$DIST/$name" "$out"
"#;

/// Answers for the computer `$TARGET` names.
const UNAME: &str = r#"#!/bin/sh
case "$1 $TARGET" in
  "-s "*darwin) echo Darwin ;;
  "-s "*) echo Linux ;;
  "-m aarch64-apple"*) echo arm64 ;;
  *) echo "${TARGET%%-*}" ;;
esac
"#;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

struct Folder(PathBuf);

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

impl Folder {
    fn new(tag: &str) -> Folder {
        let dir = std::env::temp_dir().join(format!("bloodbath-release-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("bin")).unwrap();
        for (name, text) in [
            ("cargo", CARGO),
            ("curl", CURL),
            ("uname", UNAME),
            ("gh", "#!/bin/sh\nexit 1\n"),
        ] {
            let program = dir.join("bin").join(name);
            std::fs::write(&program, text).unwrap();
            std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        Folder(dir)
    }

    fn run(&self, shell: &str, script: &Path, env: &[(&str, &str)]) -> Output {
        Command::new(shell)
            .arg("-e")
            .arg(script)
            .current_dir(&self.0)
            .env(
                "PATH",
                format!("{}:{}", self.0.join("bin").display(), std::env::var("PATH").unwrap()),
            )
            .env("DIST", self.0.join("dist"))
            .env("GITHUB_OUTPUT", self.0.join("output"))
            .env("GITHUB_ENV", self.0.join("env"))
            .env("GITHUB_REPOSITORY", "owner/repo")
            .env("RUNNER_TEMP", &self.0)
            .envs(env.iter().copied())
            .output()
            .unwrap()
    }

    fn step(&self, name: &str, env: &[(&str, &str)]) -> Output {
        let file = std::fs::read_to_string(root().join(".github/workflows/release.yml")).unwrap();
        let code = file.split(&format!("- name: {name}\n")).nth(1).expect(name);
        let code: String = code
            .split("run: |\n")
            .nth(1)
            .expect("a script")
            .lines()
            .take_while(|l| l.is_empty() || l.starts_with("          "))
            .map(|l| format!("{}\n", l.strip_prefix("          ").unwrap_or(l)))
            .collect();
        let script = self.0.join("step.sh");
        std::fs::write(&script, code).unwrap();
        self.run("bash", &script, env)
    }
}

fn said(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

/// The targets of each build in the matrix: of the app, and of the commands.
fn builds() -> Vec<(String, String)> {
    let file = std::fs::read_to_string(root().join(".github/workflows/release.yml")).unwrap();
    let field = |line: &str, key: &str| {
        let rest = line.split_once(key)?.1;
        Some(rest.split([',', ' ']).next()?.to_string())
    };
    file.lines()
        .filter(|l| l.trim_start().starts_with("- { os: "))
        .map(|l| (field(l, " target: ").unwrap(), field(l, " commands: ").unwrap()))
        .collect()
}

#[test]
fn the_install_script_and_the_updater_find_the_files_of_a_release() {
    let mut names: Vec<String> = Vec::new();
    for (target, commands) in builds() {
        let dir = Folder::new(&target);
        for name in ["README.md", "LICENSE", "NOTICE.md"] {
            std::fs::write(dir.0.join(name), "x\n").unwrap();
        }
        let machine = [("TARGET", target.as_str()), ("COMMANDS_TARGET", &commands)];
        for step in ["Build", "Package"] {
            let out = dir.step(step, &[&machine[..], &[("TAG", "v1.2.3")]].concat());
            assert!(out.status.success(), "{target}, {step}: {}", said(&out));
        }

        // The program with only the commands.
        let home = dir.0.join("home");
        let env = [
            ("HOME", home.to_str().unwrap()),
            ("BLOODBATH_VERSION", "1.2.3"),
            ("BLOODBATH_NO_MODIFY_PATH", "1"),
            ("BLOODBATH_HOME", ""),
        ];
        let out = dir.run("sh", &root().join("site/install.sh"), &[&machine[..], &env].concat());
        assert!(out.status.success(), "{target}: {}", said(&out));
        let installed = std::fs::read_to_string(home.join(".local/bin/bloodbath")).unwrap();
        assert!(installed.contains("# commands"), "{installed}");

        let dist = std::fs::read_dir(dir.0.join("dist")).unwrap();
        names.extend(dist.map(|e| e.unwrap().file_name().into_string().unwrap()));
    }

    // The app with its window.
    let assets: Vec<Asset> = names
        .into_iter()
        .map(|name| Asset {
            url: format!("https://github.com/Bigchaka02/Blood-Bath/releases/download/v1.2.3/{name}"),
            name,
            size: 1,
            digest: None,
        })
        .collect();
    for platform in Platform::TARGETS {
        let app = self_update::own_download(&assets, platform).map(|a| a.name.as_str());
        let expected = match platform.key().as_str() {
            "linux-x86_64" => Some("bloodbath-v1.2.3-x86_64-unknown-linux-gnu.tar.gz"),
            "linux-aarch64" => Some("bloodbath-v1.2.3-aarch64-unknown-linux-gnu.tar.gz"),
            "macos-aarch64" => Some("bloodbath-v1.2.3-aarch64-apple-darwin.tar.gz"),
            _ => None,
        };
        assert_eq!(app, expected, "{platform}");
        assert_eq!(app.is_some(), platform.runs_what_blood_makes(), "{platform}");
    }
    let cli = assets.iter().filter(|a| self_update::is_cli_download(&a.name));
    assert_eq!(cli.count(), 6, "a download and its checksum for each system");
}

/// Nothing in the committed index was ever scanned, so it never goes into a
/// program that people download.
#[test]
fn a_release_stops_without_a_published_index() {
    let dir = Folder::new("index");
    let stops = |why: &str| {
        let out = dir.step("Fetch the published index", &[("PRIVATE", "false")]);
        assert!(!out.status.success());
        assert!(said(&out).contains(why), "{}", said(&out));
        assert!(!dir.0.join("env").exists(), "no index is named for the build");
    };
    stops("No index is published. Run the Registry workflow first.");

    // Published, but not by the Registry workflow on main.
    std::fs::create_dir(dir.0.join(".github")).unwrap();
    std::fs::write(dir.0.join(".github/registry-file.sh"), "echo x > \"$2\"\n").unwrap();
    std::fs::write(dir.0.join("bin/gh"), "#!/bin/sh\n[ \"$1\" = release ]\n").unwrap();
    stops("not attested by the Registry workflow on main");

    let private = dir.step("Fetch the published index", &[("PRIVATE", "true")]);
    assert!(
        private.status.success(),
        "GitHub attests nothing there: {}",
        said(&private)
    );
    let env = std::fs::read_to_string(dir.0.join("env")).unwrap();
    assert!(
        env.starts_with("BLOODBATH_INDEX=/") && env.ends_with("/index.json\n"),
        "{env}"
    );
}

#[test]
fn a_tag_must_be_the_version_in_cargo_toml() {
    let dir = Folder::new("tag");
    std::fs::copy(root().join("Cargo.toml"), dir.0.join("Cargo.toml")).unwrap();
    let check = |kind, name| {
        dir.step(
            "Check the version",
            &[("GITHUB_REF_TYPE", kind), ("GITHUB_REF_NAME", name)],
        )
    };

    assert!(check("branch", "main").status.success());
    let output = std::fs::read_to_string(dir.0.join("output")).unwrap();
    let tag = output.trim().strip_prefix("tag=").unwrap().to_string();
    let cargo = std::fs::read_to_string(root().join("Cargo.toml")).unwrap();
    assert!(
        cargo.contains(&format!("[workspace.package]\nversion = \"{}\"\n", &tag[1..])),
        "{tag}"
    );

    assert!(check("tag", &tag).status.success());
    let wrong = check("tag", "v99.0.0");
    assert!(!wrong.status.success());
    assert!(
        said(&wrong).contains("is not the version in Cargo.toml"),
        "{}",
        said(&wrong)
    );
}
