//! What the four access labels mean, and what a limit does and does not tell.

use crate::cards::access_class;
use crate::layout::{breadcrumbs, json_ld, layout, pixel};
use crate::text::{app_count, esc};
use bloodbath_core::access::{self, Status};
use bloodbath_core::registry::Index;

pub(super) const PATH: &str = "access/";

pub(super) fn access_page(index: &Index) -> String {
    let count = |status| {
        let known = index.apps.iter().filter_map(access::of);
        app_count(known.filter(|p| p.status == status).count())
    };
    let labels: String = [
        (
            Status::Limited,
            "The project limits what the app may use, and every program in it is Blood’s. The app’s page names what that is: files, the network, environment variables, the terminal, the clock and so on.",
        ),
        (
            Status::Partly,
            "The project sets a limit, but something in the app can go past it: it can start other programs, it has native code such as C, or one of its programs is not Blood’s.",
        ),
        (
            Status::Full,
            "The project sets no limit, so the app may use everything your account can, like most programs on your computer. That is common, and not a sign of anything bad.",
        ),
        (
            Status::Unknown,
            "BloodBath did not find or could not read what the project declares for this release.",
        ),
    ]
    .map(|(status, meaning)| {
        format!(
            "<li><div class=\"row\"><span class=\"state {}\">{}</span><span class=\"n\">{}</span></div><p>{meaning}</p></li>\n",
            access_class(status),
            status.label(),
            count(status),
        )
    })
    .concat();
    let mut body = format!(
        r#"<header class="page-head"><h1>What the access labels mean</h1>
<p class="intro">A project written in Blood can declare what its app may use of your computer. Each app here has a label for what its project declares.</p></header>
<ul class="claims labels">
{labels}</ul>
<div class="doc">
<h2>{px_yes}What a limit tells you</h2>
<p>A Blood project lists what a package may use in a file named <code>package.blood</code>. Blood’s compiler refuses to build code that uses something else.</p>
<h2>{px_no}What it does not tell you</h2>
<ul>
<li>That the app is locked in. The limit is checked when the app is built. It is not a sandbox, and nothing holds the app back while it runs.</li>
<li>That the app means no harm. An app that may use your files can also delete them.</li>
<li>What the rest of the project may do. The label is about the package that makes the program; other packages in the same project may allow more.</li>
</ul>
<h2>{px_who}Who checked</h2>
<p>Blood’s compiler checks the limit when a project builds its app. BloodBath has not repeated that check. It reads the project’s <code>package.blood</code> at the release’s tag, and each app’s page links to it. It also looks at the finished programs, to see which of them Blood compiled.</p>
<p>Blood is young, and its checks have gaps. Its makers write: “<a href="https://github.com/anomalyco/blood#readme" rel="noopener">Blood is early pre-alpha and will change a lot, with no backward compatibility before 1.0.</a>”</p>
</div>
"#,
        px_yes = pixel("verified"),
        px_no = pixel("bubble"),
        px_who = pixel("search"),
    );
    body.push_str(&json_ld(vec![breadcrumbs(&[
        ("BloodBath", ""),
        ("What the access labels mean", PATH),
    ])]));
    layout(
        "Access labels: what “Limited access” means on BloodBath",
        "What the labels Limited access, Partly limited, Full access and Access unknown mean for an app written in Blood, and what a limit does not tell you.",
        PATH,
        &body,
    )
}

/// An access label that leads to this page.
pub(super) fn access_link(app: &bloodbath_core::registry::App) -> String {
    let Some(access) = access::of(app) else {
        return String::new();
    };
    format!(
        r#"<a class="state {}" href="/{PATH}" title="What this label means">{}</a>"#,
        access_class(access.status),
        esc(&access.label)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use bloodbath_core::registry::sample;

    #[test]
    fn the_page_explains_every_label_and_who_checked() {
        let html = access_page(&Index::parse(sample().as_bytes()).unwrap());
        for status in [Status::Limited, Status::Partly, Status::Full, Status::Unknown] {
            assert!(html.contains(&format!(">{}</span>", status.label())), "{status:?}");
        }
        assert!(html.contains("BloodBath has not repeated that check."));
        assert!(html.contains("It is not a sandbox"));
    }
}
