//! The Windows setup.exe: how bloodbath knows it runs as its own installer,
//! which asset the website's Download button links to, and that
//! `bloodbath self update` keeps taking the zip.

use bloodbath_core::assets::{self, Asset, Filter, Resolution};
use bloodbath_core::platform::{Arch, Os, Platform};
use bloodbath_core::self_install::is_setup_program;
use bloodbath_core::self_update::{own_download, own_portable_download};
use std::path::Path;

const BASE: &str = "https://github.com/Bigchaka02/Blood-Bath/releases/download/v0.21.0";
const TAG: &str = "v0.21.0";

fn asset(name: &str) -> Asset {
    Asset {
        name: name.to_string(),
        url: format!("{BASE}/{name}"),
        size: 1,
        digest: None,
    }
}

fn foreign(name: &str) -> Asset {
    Asset {
        name: name.to_string(),
        url: format!("https://github.com/someone-else/bloodbath/releases/download/{TAG}/{name}"),
        size: 1,
        digest: None,
    }
}

fn win(arch: Arch) -> Platform {
    Platform { os: Os::Windows, arch }
}

/// A full release: for each Windows arch the zip, the setup.exe and both
/// `.sha256` files (sha256 files listed first to catch "first match" picks),
/// plus the Linux and macOS assets.
fn full_release() -> Vec<Asset> {
    let mut v = Vec::new();
    for t in ["x86_64-pc-windows-msvc", "aarch64-pc-windows-msvc"] {
        v.push(asset(&format!("bloodbath-{TAG}-{t}-setup.exe.sha256")));
        v.push(asset(&format!("bloodbath-{TAG}-{t}.zip.sha256")));
        v.push(asset(&format!("bloodbath-{TAG}-{t}.zip")));
        v.push(asset(&format!("bloodbath-{TAG}-{t}-setup.exe")));
    }
    for t in ["x86_64-unknown-linux-musl", "aarch64-unknown-linux-musl"] {
        v.push(asset(&format!(
            "bloodbath-cli-{TAG}-{}.tar.gz",
            t.replace("-gnu", "-static")
        )));
        v.push(asset(&format!("bloodbath-{TAG}-{t}.tar.gz.sha256")));
        v.push(asset(&format!("bloodbath-{TAG}-{t}.tar.gz")));
    }
    v.push(asset(&format!("bloodbath-{TAG}-aarch64-apple-darwin.tar.gz.sha256")));
    v.push(asset(&format!("bloodbath-{TAG}-aarch64-apple-darwin.tar.gz")));
    v
}

/// The same release before setup.exe was published.
fn zip_only_release() -> Vec<Asset> {
    full_release()
        .into_iter()
        .filter(|a| !a.name.contains("setup"))
        .collect()
}

fn name(a: Option<&Asset>) -> Option<&str> {
    a.map(|a| a.name.as_str())
}

// ---- 1. is_setup_program ----

#[test]
fn setup_names_are_setup_programs() {
    for n in [
        "bloodbath-v0.21.0-x86_64-pc-windows-msvc-setup.exe",
        "bloodbath-v0.21.0-x86_64-pc-windows-msvc-setup (1).exe",
        "BloodBath-Setup.EXE",
        "setup.exe",
        "bloodbath-v0.21.0-aarch64-pc-windows-msvc-setup.exe",
    ] {
        assert!(is_setup_program(Path::new(n)), "{n} should be a setup program");
        let in_dir = std::env::temp_dir().join("Downloads").join(n);
        assert!(
            is_setup_program(&in_dir),
            "{} should be a setup program",
            in_dir.display()
        );
    }
}

#[test]
fn other_names_are_not_setup_programs() {
    for n in [
        "bloodbath.exe",
        "bloodbath",
        "bloodbath-v0.21.0-x86_64-pc-windows-msvc.exe",
        "bloodbathsetup.exe",
        "bloodbath-setups.exe",
        "setupbloodbath.exe",
    ] {
        assert!(!is_setup_program(Path::new(n)), "{n} should not be a setup program");
    }
}

#[test]
fn a_setup_directory_does_not_make_a_setup_program() {
    // A backslash is a path separator only on Windows.
    #[cfg(windows)]
    assert!(!is_setup_program(Path::new(r"C:\setup\bloodbath.exe")));
    assert!(!is_setup_program(Path::new("/tmp/setup/bloodbath")));
    assert!(!is_setup_program(&Path::new("setup").join("bloodbath.exe")));
}

// ---- 2. own_download ----

#[test]
fn windows_download_is_the_setup_exe_of_that_arch() {
    let assets = full_release();
    assert_eq!(
        name(own_download(&assets, win(Arch::X86_64))),
        Some("bloodbath-v0.21.0-x86_64-pc-windows-msvc-setup.exe")
    );
    assert_eq!(
        name(own_download(&assets, win(Arch::Aarch64))),
        Some("bloodbath-v0.21.0-aarch64-pc-windows-msvc-setup.exe")
    );
}

#[test]
fn windows_download_falls_back_to_the_zip_without_a_setup_exe() {
    let assets = zip_only_release();
    assert_eq!(
        name(own_download(&assets, win(Arch::X86_64))),
        Some("bloodbath-v0.21.0-x86_64-pc-windows-msvc.zip")
    );
    assert_eq!(
        name(own_download(&assets, win(Arch::Aarch64))),
        Some("bloodbath-v0.21.0-aarch64-pc-windows-msvc.zip")
    );
}

#[test]
fn windows_download_never_takes_the_other_arch() {
    // Only the x86_64 assets are published.
    let assets: Vec<Asset> = full_release()
        .into_iter()
        .filter(|a| !a.name.contains("aarch64"))
        .collect();
    assert_eq!(own_download(&assets, win(Arch::Aarch64)), None);
    let assets: Vec<Asset> = full_release()
        .into_iter()
        .filter(|a| !a.name.contains("x86_64"))
        .collect();
    assert_eq!(own_download(&assets, win(Arch::X86_64)), None);
}

#[test]
fn windows_download_never_takes_a_checksum() {
    // Only checksums for x86_64 Windows.
    let assets = vec![
        asset("bloodbath-v0.21.0-x86_64-pc-windows-msvc-setup.exe.sha256"),
        asset("bloodbath-v0.21.0-x86_64-pc-windows-msvc.zip.sha256"),
    ];
    assert_eq!(own_download(&assets, win(Arch::X86_64)), None);
}

#[test]
fn macos_download_is_for_apple_silicon_only() {
    let assets = full_release();
    let mac = |arch| own_download(&assets, Platform { os: Os::Macos, arch }).map(|a| a.name.as_str());
    assert_eq!(
        mac(Arch::Aarch64),
        Some("bloodbath-v0.21.0-aarch64-apple-darwin.tar.gz")
    );
    assert_eq!(mac(Arch::X86_64), None);
}

#[test]
fn linux_download_is_that_arch_and_not_a_checksum() {
    let assets = full_release();
    assert_eq!(
        name(own_download(
            &assets,
            Platform {
                os: Os::Linux,
                arch: Arch::X86_64
            }
        )),
        Some("bloodbath-v0.21.0-x86_64-unknown-linux-musl.tar.gz")
    );
    assert_eq!(
        name(own_download(
            &assets,
            Platform {
                os: Os::Linux,
                arch: Arch::Aarch64
            }
        )),
        Some("bloodbath-v0.21.0-aarch64-unknown-linux-musl.tar.gz")
    );
}

#[test]
fn download_only_from_bloodbaths_own_repository() {
    let assets: Vec<Asset> = full_release().iter().map(|a| foreign(&a.name)).collect();
    for p in [
        win(Arch::X86_64),
        win(Arch::Aarch64),
        Platform {
            os: Os::Macos,
            arch: Arch::Aarch64,
        },
        Platform {
            os: Os::Linux,
            arch: Arch::X86_64,
        },
    ] {
        assert_eq!(own_download(&assets, p), None, "{p:?}");
        assert_eq!(own_portable_download(&assets, p), None, "{p:?}");
    }
    // A foreign setup.exe next to our zip: the zip wins.
    let mut mixed = zip_only_release();
    mixed.insert(0, foreign("bloodbath-v0.21.0-x86_64-pc-windows-msvc-setup.exe"));
    assert_eq!(
        name(own_download(&mixed, win(Arch::X86_64))),
        Some("bloodbath-v0.21.0-x86_64-pc-windows-msvc.zip")
    );
}

#[test]
fn download_is_none_for_an_empty_release() {
    for p in [
        win(Arch::X86_64),
        Platform {
            os: Os::Macos,
            arch: Arch::X86_64,
        },
        Platform {
            os: Os::Linux,
            arch: Arch::Aarch64,
        },
    ] {
        assert_eq!(own_download(&[], p), None);
        assert_eq!(own_portable_download(&[], p), None);
    }
}

// ---- 3. own_portable_download ----

#[test]
fn windows_portable_download_is_the_zip_of_that_arch() {
    let assets = full_release();
    assert_eq!(
        name(own_portable_download(&assets, win(Arch::X86_64))),
        Some("bloodbath-v0.21.0-x86_64-pc-windows-msvc.zip")
    );
    assert_eq!(
        name(own_portable_download(&assets, win(Arch::Aarch64))),
        Some("bloodbath-v0.21.0-aarch64-pc-windows-msvc.zip")
    );
}

#[test]
fn portable_download_is_only_for_windows() {
    let assets = full_release();
    for os in [Os::Macos, Os::Linux] {
        for arch in [Arch::X86_64, Arch::Aarch64] {
            assert_eq!(
                own_portable_download(&assets, Platform { os, arch }),
                None,
                "{os:?} {arch:?}"
            );
        }
    }
}

// ---- 4. self update keeps the zip ----

#[test]
fn self_update_resolves_the_zip_not_the_setup_exe() {
    let assets = full_release();
    for arch in [Arch::X86_64, Arch::Aarch64] {
        match assets::resolve(&assets, win(arch), Filter::default()) {
            Resolution::Selected { asset, format, .. } => {
                assert!(asset.name.ends_with(".zip"), "{arch:?}: {}", asset.name);
                assert!(!asset.name.contains("setup"), "{arch:?}: {}", asset.name);
                assert!(format.is_archive(), "{arch:?}: {format:?}");
            }
            other => panic!("{arch:?}: {other:?}"),
        }
    }
}

// ---- 5. version-less setup.exe for releases/latest/download ----

/// `full_release` plus, for each Windows arch, the version-less setup.exe
/// and its `.sha256` (listed first to catch "first match" picks).
fn release_with_latest_setup() -> Vec<Asset> {
    let mut v = Vec::new();
    for t in ["x86_64-pc-windows-msvc", "aarch64-pc-windows-msvc"] {
        v.push(asset(&format!("bloodbath-{t}-setup.exe.sha256")));
        v.push(asset(&format!("bloodbath-{t}-setup.exe")));
    }
    v.extend(full_release());
    v
}

#[test]
fn version_less_setup_names_are_setup_programs() {
    for n in [
        "bloodbath-x86_64-pc-windows-msvc-setup.exe",
        "bloodbath-aarch64-pc-windows-msvc-setup.exe",
    ] {
        assert!(is_setup_program(Path::new(n)), "{n} should be a setup program");
    }
}

#[test]
fn self_update_keeps_the_versioned_zip_next_to_a_version_less_setup() {
    let assets = release_with_latest_setup();
    for (arch, t) in [
        (Arch::X86_64, "x86_64-pc-windows-msvc"),
        (Arch::Aarch64, "aarch64-pc-windows-msvc"),
    ] {
        match assets::resolve(&assets, win(arch), Filter::default()) {
            Resolution::Selected { asset, format, .. } => {
                assert_eq!(asset.name, format!("bloodbath-{TAG}-{t}.zip"), "{arch:?}");
                assert!(format.is_archive(), "{arch:?}: {format:?}");
            }
            other => panic!("{arch:?}: {other:?}"),
        }
    }
}

#[test]
fn windows_download_with_a_version_less_setup_is_a_setup_exe_of_that_arch() {
    let assets = release_with_latest_setup();
    for (arch, t, other) in [
        (Arch::X86_64, "x86_64-pc-windows-msvc", "aarch64"),
        (Arch::Aarch64, "aarch64-pc-windows-msvc", "x86_64"),
    ] {
        let got = name(own_download(&assets, win(arch))).expect("a Windows download");
        assert!(
            got == format!("bloodbath-{TAG}-{t}-setup.exe") || got == format!("bloodbath-{t}-setup.exe"),
            "{arch:?}: {got}"
        );
        assert!(!got.ends_with(".sha256"), "{arch:?}: {got}");
        assert!(!got.contains(other), "{arch:?}: {got}");
    }
}
