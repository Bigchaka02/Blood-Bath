//! Facts about BloodBath itself: its addresses, its newest release and its
//! stars.

use bloodbath_core::platform::{Arch, Os, Platform};
use bloodbath_core::registry::Index;
use bloodbath_core::self_update;

pub(super) const SITE: &str = "https://bloodbath.example";
/// The Cloudflare Worker with the search API and the remote MCP server (`worker/`).
pub(super) const API: &str = "https://api.bloodbath.example";
pub(super) const REPO: &str = "https://github.com/Bigchaka02/Blood-Bath";
/// Every page sends no referrer. Links to BloodBath's repository send the
/// origin alone, never the page, so GitHub's traffic page can count the site.
pub(super) const TO_REPO: &str = r#"referrerpolicy="origin""#;
pub(super) const SAFETY: &str = "BloodBath checks where software comes from, not what it does. Being open source or written in Blood does not make software safe.";
pub(super) const PRIVACY: &str =
    "No accounts, cookies or tracking. Search runs in your browser and nothing you type leaves it.";
/// The systems BloodBath and its apps run on.
pub(super) const RUNS_ON: &str = "Linux on x86-64; on Windows, inside WSL2";

/// How to build BloodBath, for as long as it has no release: what the window
/// needs on Debian and Ubuntu, then BloodBath.
pub(super) const BUILD: [&str; 2] = [
    "sudo apt install libxkbcommon-dev libwayland-dev",
    "cargo install --locked --git https://github.com/Bigchaka02/Blood-Bath bloodbath",
];
pub(super) const NEEDS: &str = "Linux on x86-64 and Rust 1.89 or later";

/// Whether the site has an address of its own yet: `.example` is a
/// placeholder that leads nowhere, so nothing asks people to copy it.
pub(super) fn has_address() -> bool {
    !SITE.ends_with(".example")
}

/// BloodBath's own file for Linux, from its newest release in the index.
/// `None` until there is one.
pub(super) fn own_download(index: &Index) -> Option<&str> {
    let linux = Platform {
        os: Os::Linux,
        arch: Arch::X86_64,
    };
    let release = index.bloodbath.as_ref()?;
    self_update::own_download(&release.assets, linux).map(|a| a.url.as_str())
}

pub(super) fn bloodbath_version(index: &Index) -> &str {
    index
        .bloodbath
        .as_ref()
        .map_or(env!("CARGO_PKG_VERSION"), |r| r.version.trim_start_matches('v'))
}

/// BloodBath's own stars, counted by the Site workflow when it builds the pages.
/// The visitor's browser never asks GitHub.
pub(super) fn own_stars() -> Option<u64> {
    std::env::var("BLOODBATH_STARS").ok()?.trim().parse().ok()
}
