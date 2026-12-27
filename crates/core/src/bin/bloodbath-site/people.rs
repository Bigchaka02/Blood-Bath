//! The team and the contributors, with their pictures.

use crate::pictures::{ICON_SIZE, local_pictures};
use crate::text::esc;
use bloodbath_core::credits::PEOPLE;
use std::collections::BTreeSet;
use std::path::Path;

/// GitHub logins of BloodBath's contributors: the authors of merged pull
/// requests, most first, then anyone else GitHub counts commits for. The Site
/// workflow saves them to the file `BLOODBATH_CONTRIBUTORS` names, one a line.
fn own_contributors() -> String {
    file_named_by("BLOODBATH_CONTRIBUTORS")
}

/// The apps people added to the registry, newest first, as `<app id> <login>`
/// a line. The Site workflow saves them to the file `BLOODBATH_CONTRIBUTED` names.
pub(super) fn own_contributed() -> String {
    file_named_by("BLOODBATH_CONTRIBUTED")
}

fn file_named_by(var: &str) -> String {
    std::env::var_os(var)
        .and_then(|path| std::fs::read_to_string(path).ok())
        .unwrap_or_default()
}

/// Someone outside the team, not a bot, with a login GitHub could have
/// given, so it is safe in a link.
fn outside_login(login: &str) -> bool {
    !login.is_empty()
        && login.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        && !login.ends_with("-bot")
        && !PEOPLE.iter().any(|p| p.login.eq_ignore_ascii_case(login))
}

/// The people outside the team to thank, each once.
fn contributors(list: &str) -> Vec<&str> {
    let mut seen = BTreeSet::new();
    list.lines()
        .map(str::trim)
        .filter(|l| outside_login(l) && seen.insert(l.to_ascii_lowercase()))
        .collect()
}

/// The apps people outside the team added, newest first, with who added each.
pub(super) fn contributed(list: &str) -> Vec<(&str, &str)> {
    list.lines()
        .filter_map(|l| l.trim().split_once(' '))
        .map(|(id, login)| (id, login.trim()))
        .filter(|(_, login)| outside_login(login))
        .collect()
}

/// Someone on the team or outside it, with the path of the site's copy of their
/// GitHub picture when it could be fetched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Contributor {
    pub(super) login: String,
    pub(super) avatar: Option<String>,
}

/// The people the About page shows: the team, and the contributors to thank.
#[derive(Debug, Default)]
pub(super) struct Faces {
    pub(super) team: Vec<Contributor>,
    pub(super) thanks: Vec<Contributor>,
}

/// The team and the people to thank, with the site's own copies of their
/// GitHub pictures, so visitors never load one from GitHub.
pub(super) fn local_faces(out: &Path) -> Faces {
    let list = own_contributors();
    let team: Vec<&str> = PEOPLE.iter().map(|p| p.login).collect();
    let thanks = contributors(&list);
    let urls: Vec<String> = team.iter().chain(&thanks).map(|l| avatar_url(l)).collect();
    let avatars = local_pictures(&urls, out, "avatars");
    println!("fetched {} of {} pictures of people", avatars.len(), urls.len());
    let with_pictures = |logins: Vec<&str>| {
        logins
            .into_iter()
            .map(|login| Contributor {
                login: login.to_string(),
                avatar: avatars.get(&avatar_url(login)).cloned(),
            })
            .collect()
    };
    Faces {
        team: with_pictures(team),
        thanks: with_pictures(thanks),
    }
}

fn avatar_url(login: &str) -> String {
    format!("https://avatars.githubusercontent.com/{login}?size={ICON_SIZE}")
}

/// A contributor's picture, or the first letter of their login.
pub(super) fn avatar(c: &Contributor) -> String {
    match &c.avatar {
        Some(path) => format!(
            r#"<img class="avatar" src="{}" width="40" height="40" alt="" loading="lazy">"#,
            esc(path)
        ),
        None => format!(
            r#"<span class="avatar" aria-hidden="true">{}</span>"#,
            initial(&c.login)
        ),
    }
}

fn initial(login: &str) -> String {
    login.chars().take(1).flat_map(char::to_uppercase).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contributors_leave_out_the_team_and_bots() {
        let list =
            "bigchaka02\nsemantic-release-bot\ndependabot[bot]\nDamienDrash\n\nerkamyaman\n<script>\ndamiendrash\n";
        assert_eq!(contributors(list), ["DamienDrash", "erkamyaman"]);
    }

    #[test]
    fn contributed_apps_leave_out_the_team_and_bots() {
        let list =
            "cyst Squirreljetpack\nzed Bigchaka02\nfoo dependabot[bot]\nbar renovate-bot\n\nraddle ppmpreetham\n";
        assert_eq!(
            contributed(list),
            [("cyst", "Squirreljetpack"), ("raddle", "ppmpreetham")]
        );
    }
}
