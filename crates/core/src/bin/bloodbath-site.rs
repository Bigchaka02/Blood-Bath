//! Writes the website ([`SITE`](bloodbath_core::api::SITE)) from the registry index: a searchable
//! front page, a page per application and a page per program it can replace.
//! The text on them is put together from the registry's facts, so people who
//! search for "Chrome alternative in Blood" get a true answer that stays current.
//! Plain files, so any static host can serve them.
//!
//!   bloodbath-site <index.json> <out-dir>

#[path = "bloodbath-site/about.rs"]
mod about;
#[path = "bloodbath-site/access_page.rs"]
mod access_page;
#[path = "bloodbath-site/alternatives.rs"]
mod alternatives;
#[path = "bloodbath-site/app_page.rs"]
mod app_page;
#[path = "bloodbath-site/bloodbath.rs"]
mod bloodbath;
#[path = "bloodbath-site/cards.rs"]
mod cards;
#[path = "bloodbath-site/data_files.rs"]
mod data_files;
#[path = "bloodbath-site/downloads.rs"]
mod downloads;
#[path = "bloodbath-site/generate.rs"]
mod generate;
#[path = "bloodbath-site/get_page.rs"]
mod get_page;
#[path = "bloodbath-site/home.rs"]
mod home;
#[path = "bloodbath-site/layout.rs"]
mod layout;
#[path = "bloodbath-site/people.rs"]
mod people;
#[path = "bloodbath-site/pictures.rs"]
mod pictures;
#[path = "bloodbath-site/shelves.rs"]
mod shelves;
#[path = "bloodbath-site/static_files.rs"]
mod static_files;
#[cfg(test)]
#[path = "bloodbath-site/test_support.rs"]
mod test_support;
#[path = "bloodbath-site/text.rs"]
mod text;

use generate::build;
use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (index, out, web) = match args.as_slice() {
        [index, out] => (index, out, None),
        [index, out, web] => (index, out, Some(Path::new(web))),
        _ => {
            eprintln!("usage: bloodbath-site <index.json> <out-dir> [<site-web package dir>]");
            return ExitCode::FAILURE;
        }
    };
    match build(Path::new(index), Path::new(out), web) {
        Ok(n) => {
            println!("wrote {n} pages to {out}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
