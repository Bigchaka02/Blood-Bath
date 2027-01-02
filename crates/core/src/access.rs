//! What an app may use of the computer, as its `package.blood` declares it.
//! Blood's compiler refuses code that reaches the files, the network or other
//! programs without being granted them (`caps`). A package that sets no
//! `caps` has no limit. The registry reads the file at the release's tag.
//! BloodBath does not repeat the compiler's check, it is not a sandbox, and
//! the wording here never says otherwise.

use crate::assets::Asset;
use crate::blood::Kind;
use crate::features::{Claim, Source, State};
use crate::manifest;
use crate::platform::Platform;
use crate::receipts::Receipt;
use crate::registry::App;
use crate::version;
use crate::wording::and_list;
use serde::{Deserialize, Serialize};

/// The feature in `registry/features.toml` that this answers. No claim may.
pub const FEATURE: &str = "limited-access";

/// Blood's capabilities, as `package.blood` and as people call them.
const CAPS: [(&str, &str); 10] = [
    ("Fs", "files"),
    ("Net", "the network"),
    ("Process", "other programs"),
    ("Env", "environment variables"),
    ("Stdio", "the terminal"),
    ("Tty", "the terminal"),
    ("Clock", "the clock"),
    ("Random", "random numbers"),
    ("Db", "databases"),
    ("Scheduler", "background tasks"),
];

/// What the `package.blood` of the package that makes the program says.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Declared {
    /// The names in `caps`. `None`: it sets no limit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caps: Option<Vec<String>>,
    /// It links code that is not Blood's, or lets a dependency do so.
    pub native: bool,
    /// It uses other packages of the project. Blood limits those by what they
    /// declare themselves, and they may have native code without this one
    /// saying so.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub own_packages: bool,
    /// The file, at the release's tag.
    pub link: String,
}

impl Declared {
    /// `None` when `text` does not hold exactly one `Package { … }`, or says
    /// something of `caps` or `deps` that this does not understand: then
    /// nobody knows.
    pub fn read(text: &str, link: String) -> Option<Declared> {
        let tokens = tokens(text)?;
        let package = Block::only(&tokens, "Package")?;
        let caps = match package.field("caps").ok()? {
            Some(value) => Some(caps(value)?),
            None => None,
        };
        let own_packages = match package.field("deps").ok()? {
            // Without a limit there is nothing they could go past.
            Some(deps) if caps.is_some() => own_packages(deps)?,
            _ => false,
        };
        Some(Declared {
            caps,
            native: package.allows_native() || package.field("ffi").ok()?.is_some(),
            own_packages,
            link,
        })
    }

    /// It sets a limit, and names nothing that goes past it.
    pub fn is_limited(&self) -> bool {
        self.caps.is_some() && !self.native && !self.own_packages && !self.may("Process")
    }

    fn may(&self, cap: &str) -> bool {
        self.caps.as_ref().is_none_or(|all| all.iter().any(|c| c == cap))
    }

    /// "files, the network and the clock". Empty when it may use nothing.
    fn uses(&self) -> String {
        let mut uses: Vec<&str> = CAPS.iter().filter(|(cap, _)| self.may(cap)).map(|(_, u)| *u).collect();
        uses.dedup();
        and_list(uses)
    }
}

/// Whether the one `block { … }` in `text`, a `Workspace` or a `Package`, lets
/// a dependency link native code. `None` when it is not understood.
pub fn allows_native(text: &str, block: &str) -> Option<bool> {
    let tokens = tokens(text)?;
    Some(Block::only(&tokens, block)?.allows_native())
}

/// What is between the braces of `Name { … }`.
struct Block<'a> {
    inside: &'a [&'a str],
    /// Where each of its own fields starts.
    fields: Vec<usize>,
}

impl<'a> Block<'a> {
    /// The block whose `{` is right before `tokens`.
    fn at(tokens: &'a [&'a str]) -> Option<Block<'a>> {
        let (mut depth, mut end, mut fields) = (1, 0, Vec::new());
        while depth > 0 {
            match *tokens.get(end)? {
                "{" | "[" | "(" => depth += 1,
                "}" | "]" | ")" => depth -= 1,
                _ if depth == 1 && tokens.get(end + 1) == Some(&":") => fields.push(end),
                _ => {}
            }
            end += 1;
        }
        Some(Block {
            inside: &tokens[..end - 1],
            fields,
        })
    }

    /// `None` when there is not exactly one `name { … }`.
    fn only(tokens: &'a [&'a str], name: &str) -> Option<Block<'a>> {
        let mut starts = tokens.windows(2).enumerate().filter(|(_, w)| *w == [name, "{"]);
        let (Some((start, _)), None) = (starts.next(), starts.next()) else {
            return None;
        };
        Block::at(&tokens[start + 2..])
    }

    /// The value of its field `name`, if it has one that is not `.None`. An
    /// error when it is there twice.
    fn field(&self, name: &str) -> Result<Option<&'a [&'a str]>, ()> {
        let mut found = self
            .fields
            .iter()
            .enumerate()
            .filter(|(_, at)| self.inside[**at] == name);
        let Some((i, at)) = found.next() else {
            return Ok(None);
        };
        if found.next().is_some() {
            return Err(());
        }
        let end = self.fields.get(i + 1).copied().unwrap_or(self.inside.len());
        let value = &self.inside[at + 2..end];
        let value = value.strip_suffix(&[","]).unwrap_or(value);
        Ok((value != [".", "None"]).then_some(value))
    }

    fn allows_native(&self) -> bool {
        self.inside
            .windows(3)
            .any(|w| w[..2] == ["allow_ffi", ":"] && w[2] != "false")
    }
}

/// Whether one of `[Dep { … }, …]` is a package of the same project: only
/// `.Blood` and `.Git` name one that is fetched.
fn own_packages(deps: &[&str]) -> Option<bool> {
    let mut rest = deps.strip_prefix(&["["])?.strip_suffix(&["]"])?;
    let mut own = false;
    while !rest.is_empty() {
        let dep = Block::at(rest.strip_prefix(&["Dep", "{"])?)?;
        own |= !matches!(dep.field("source").ok()?, Some([".", "Blood" | "Git", ..]));
        rest = &rest[dep.inside.len() + 3..];
        rest = rest.strip_prefix(&[","]).unwrap_or(rest);
    }
    Some(own)
}

/// `[.Fs, .Net]`, also inside `.Some { value: … }`, with names Blood has.
fn caps(value: &[&str]) -> Option<Vec<String>> {
    let inner = value
        .strip_prefix(&[".", "Some", "{", "value", ":"])
        .and_then(|v| v.strip_suffix(&["}"]));
    let list = inner.unwrap_or(value).strip_prefix(&["["])?.strip_suffix(&["]"])?;
    let list: Vec<&str> = list.iter().copied().filter(|t| *t != ",").collect();
    list.chunks(2)
        .map(|item| match item {
            [".", cap] if CAPS.iter().any(|(known, _)| known == cap) => Some(cap.to_string()),
            _ => None,
        })
        .collect()
}

/// The most text that is read. Real files have a few KB.
const MAX_BYTES: usize = 1024 * 1024;

/// The words and signs of Blood code, without its comments. A string is one
/// `"`. `None` for what this does not read as Blood does: raw strings and
/// names (`r"…"`, `r#…`), `"""` blocks, characters (`'"'`), and a line that
/// ends in `\r` alone.
fn tokens(text: &str) -> Option<Vec<&str>> {
    let lone_cr = text.replace("\r\n", "").contains('\r');
    if text.len() > MAX_BYTES || lone_cr {
        return None;
    }
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let word = |c: char| c.is_alphanumeric() || c == '_';
        let len = if rest.starts_with("//") {
            rest.find('\n').unwrap_or(rest.len())
        } else if c == '\'' || rest.starts_with("\"\"\"") {
            return None;
        } else if c == '"' {
            let mut escaped = false;
            let end = rest[1..].find(|c| {
                let ends = c == '"' && !escaped;
                escaped = c == '\\' && !escaped;
                ends
            });
            out.push(&rest[..1]);
            end.map_or(rest.len(), |end| end + 2)
        } else {
            let len = rest.find(|c| !word(c)).unwrap_or(rest.len()).max(c.len_utf8());
            if &rest[..len] == "r" && rest[len..].starts_with(['"', '#']) {
                return None;
            }
            if !c.is_whitespace() {
                out.push(&rest[..len]);
            }
            len
        };
        rest = &rest[len..];
    }
    Some(out)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Limited,
    Partly,
    Full,
    Unknown,
}

impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Status::Limited => "Limited access",
            Status::Partly => "Partly limited",
            Status::Full => "Full access",
            Status::Unknown => "Access unknown",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Access {
    pub status: Status,
    pub label: String,
    pub note: String,
    /// The project's `package.blood` that says so.
    pub evidence: Option<String>,
}

impl Access {
    /// "Full access: The project …", for a line of text.
    pub fn line(&self) -> String {
        format!("{}: {}", self.label, self.note)
    }
}

/// What the release on offer may use. `None` for anything but an
/// application: there is no program to speak of.
pub fn of(app: &App) -> Option<Access> {
    let status = status(app)?;
    let declared = app.meta.access.as_ref();
    Some(Access {
        status,
        label: status.label().into(),
        note: note(status, declared, app.blood()),
        evidence: declared.map(|d| d.link.clone()),
    })
}

/// Whether the app has the label "Limited access".
pub fn is_limited(app: &App) -> bool {
    status(app) == Some(Status::Limited)
}

fn status(app: &App) -> Option<Status> {
    if app.manifest.kind != manifest::Kind::Application {
        return None;
    }
    Some(match (&app.meta.access, app.blood()) {
        (None, _) => Status::Unknown,
        (Some(d), _) if d.caps.is_none() => Status::Full,
        (Some(d), kind) if !d.is_limited() || kind == Some(Kind::Partly) => Status::Partly,
        (Some(_), None) => Status::Unknown,
        (Some(_), Some(_)) => Status::Limited,
    })
}

fn note(status: Status, declared: Option<&Declared>, kind: Option<Kind>) -> String {
    let d = match (status, declared) {
        (Status::Unknown, Some(_)) => {
            return "The project limits what the app may use, but BloodBath has not looked at this release's programs \
                    yet."
                .into();
        }
        (Status::Full, _) => {
            return "The project sets no limit, so the app may use everything your account can. That is common, and \
                    not a sign of anything bad."
                .into();
        }
        (_, None) => return "BloodBath has not read what the project says this app may use.".into(),
        (_, Some(d)) => d,
    };
    let uses = match d.uses() {
        none if none.is_empty() => "nothing outside itself".into(),
        uses => uses,
    };
    let gaps = [
        (
            d.may("Process"),
            "it can start other programs, which have no such limit",
        ),
        (d.native, "it has native code, which Blood does not check"),
        (
            d.own_packages,
            "it uses other packages of the project, which can allow more",
        ),
        (kind == Some(Kind::Partly), "some of its programs are not Blood's"),
    ];
    let gaps: Vec<&str> = gaps.into_iter().filter_map(|(is, gap)| is.then_some(gap)).collect();
    let but = match gaps.join("; ") {
        none if none.is_empty() => none,
        gaps => format!(", but {gaps}"),
    };
    format!(
        "The project's source limits it to {uses}{but}. Blood's compiler checks that limit; BloodBath has not repeated \
         the check. It is not a sandbox."
    )
}

/// [`of`] as someone on `platform` sees it on the app, with its label. `None`
/// on a system that runs none of its programs. For another file than the one
/// `installed` came from, the label names the release: "Limited access in
/// 0.3.0".
pub fn shown(app: &App, platform: Platform, installed: Option<&Receipt>) -> Option<(String, Access)> {
    let access = of(app).filter(|_| platform.runs_what_blood_makes())?;
    let label = match (installed, app.meta.latest_version.as_deref()) {
        (Some(r), Some(v)) if !came_from_it(app, r) => format!("{} in {}", access.label, version::display(v)),
        _ => access.label.clone(),
    };
    Some((label, access))
}

/// Whether `r` was installed from a file the registry looked at.
fn came_from_it(app: &App, r: &Receipt) -> bool {
    let offered = app.meta.latest_version.as_deref().unwrap_or_default();
    let looked_at = |a: &&Asset| app.meta.blood.iter().any(|f| f.file == a.name);
    let mut digests = app
        .meta
        .assets
        .iter()
        .filter(looked_at)
        .filter_map(|a| a.digest.as_deref()?.strip_prefix("sha256:"));
    version::display(&r.version) == version::display(offered)
        && r.sha256
            .as_deref()
            .is_some_and(|sha| digests.any(|d| d.eq_ignore_ascii_case(sha)))
}

/// [`status`] as the state of [`FEATURE`], for search, filters and comparisons.
pub fn state(app: &App) -> Option<State> {
    match status(app)? {
        Status::Limited => Some(State::Yes),
        Status::Partly => Some(State::Partial),
        Status::Full => Some(State::No),
        Status::Unknown => None,
    }
}

/// [`state`] as a claim, with where it comes from.
pub(crate) fn claim(app: &App) -> Option<Claim> {
    Some(Claim {
        feature: FEATURE.into(),
        state: state(app)?,
        source: Source::Upstream,
        evidence: app.meta.access.as_ref()?.link.clone(),
        quote: None,
        checked: None,
        note: None,
        os: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::state_of;
    use crate::platform::{Arch, Os};
    use crate::registry::{Index, sample};

    #[test]
    fn a_package_file_is_read_as_blood_reads_it() {
        let read = |text: &str| {
            Declared::read(text, String::new()).map(|d| (d.caps.map(|c| c.join(" ")), d.native, d.own_packages))
        };
        let limited = |caps: &str, native| Some((Some(caps.to_string()), native, false));
        let beside_others = |caps: &str| Some((Some(caps.to_string()), false, true));
        for (text, says) in [
            // hemo: its dependencies' limits are not its own.
            (
                "/// Terminal installer for the Blood toolchain.\nPackage {\n    name: \"installer\"\n    \
                 // Only `src` is walked. caps: [.Fs]\n    src: \"src\"\n    ffi: Ffi {}\n    deps: [\n        \
                 Dep { name: \"tar\", source: .Blood }\n        \
                 Dep { name: \"tui\", source: .Blood, caps: [.Env], allow_ffi: true }\n    ]\n}\n",
                Some((None, true, false)),
            ),
            // bloodshot's tools: nothing but limits.
            (
                "Package {\n    name: \"tools\"\n    caps: [.Fs, .Process, .Clock, .Env, .Stdio]\n}\n",
                limited("Fs Process Clock Env Stdio", false),
            ),
            // thorn: on one line, and native in two ways.
            (
                "Package {\n    deps: [Dep { name: \"casket\", source: .Blood, allow_ffi: true }, Dep { name: \"psychoscript\", source: .Git { url: \"x\" } }]\n    \
                 caps: [.Fs, .Tty]\n    ffi: .Some { value: Ffi { symbols:[\"thorn_*\"] } }\n}\n",
                limited("Fs Tty", true),
            ),
            // batuin: a dependency's native code, and other fields that end in `caps`.
            (
                "Package {\n    caps: [\n        .Net\n        .Env\n    ]\n    test_caps: [.Process]\n    deps: [\n        \
                 Dep { name: \"terminal\", source: .Blood, caps: [.Env], allow_ffi: true }\n    ]\n    \
                 grants: [Grant { via: [\"http\", \"tls\"], caps: [.Fs] }]\n}\n",
                limited("Net Env", true),
            ),
            (
                "Package { caps: [], ffi: .None, deps: [Dep { source: .Blood, allow_ffi: false }] }",
                limited("", false),
            ),
            (
                "Package { name: \"a } caps: [.Fs] \\\" {\", caps: .Some { value: [.Fs] } }",
                limited("Fs", false),
            ),
            ("Package { name: \"a\" }", Some((None, false, false))),
            // Packages of the same project, but not those for its tests only.
            (
                "Package { caps: [.Fs], deps: [Dep { name: \"a\", source: .Blood }, Dep { name: \"b\", caps: [.Fs] }] }",
                beside_others("Fs"),
            ),
            (
                "Package { caps: [.Fs], deps: [Dep { source: .Path { path: \"../b\" } }], }",
                beside_others("Fs"),
            ),
            (
                "Package { caps: [.Fs], deps: [], test_deps: [Dep { name: \"b\" }] }",
                limited("Fs", false),
            ),
            (
                "Package {\r\n    // it's r\"raw\"\r\n    caps: [.Fs]\r\n    name: \"tar\"\r\n}",
                limited("Fs", false),
            ),
            // Not understood, so not known.
            ("Package { caps: ALL }", None),
            ("Package { caps: [], deps: SHARED }", None),
            ("Package { caps: [], name: r\"a\" }", None),
            ("Package { caps: [], name: r#\"a\"# }", None),
            ("Package { caps: [], name: \"\"\"a\"\"\" }", None),
            ("Package { caps: [], at: '\"' }", None),
            ("Package { caps: [] // one line\r ffi: Ffi {}\n }", None),
            (&format!("Package {{ caps: [] }}{}", " ".repeat(MAX_BYTES)), None),
            ("Package { caps: [.Fs, .Everything] }", None),
            ("Package { caps: [], caps: [.Fs] }", None),
            ("Package { caps: [] } Package { name: \"b\" }", None),
            ("Package { caps: []", None),
            ("Package { name: \"a, caps: [] }", None),
            ("", None),
        ] {
            assert_eq!(read(text), says, "{}", &text[..text.len().min(300)]);
        }
    }

    #[test]
    fn a_workspace_can_let_native_code_in() {
        for (text, says) in [
            ("Workspace { members: [\"apps/*\"] }", Some(false)),
            (
                "Workspace { grants: [Grant { via: [\"ui\", \"objc\"], allow_ffi: true }] }",
                Some(true),
            ),
            ("Workspace { grants: [Grant { allow_ffi: false }] }", Some(false)),
            ("<html>", None),
        ] {
            assert_eq!(allows_native(text, "Workspace"), says, "{text}");
        }
    }

    fn app(caps: Option<&[&str]>, native: bool, kind: Option<Kind>) -> App {
        let mut app = Index::parse(sample().as_bytes()).unwrap().apps.remove(0);
        app.meta.latest_version = Some("v0.3.0".into());
        app.meta.platforms = vec![Os::Linux];
        app.meta.blood = kind.map(crate::blood::example).unwrap_or_default();
        app.meta.access = Some(Declared {
            caps: caps.map(|c| c.iter().map(|c| c.to_string()).collect()),
            native,
            own_packages: false,
            link: "https://github.com/a/b/blob/v0.3.0/package.blood".into(),
        });
        app
    }

    #[test]
    fn each_label_says_what_is_declared_and_no_more() {
        let all = Some(Kind::All);
        let few: &[&str] = &["Stdio", "Net", "Tty", "Fs"];
        for (caps, native, kind, status, words) in [
            (
                Some(few),
                false,
                all,
                Status::Limited,
                "limits it to files, the network and the terminal. ",
            ),
            (
                Some(&[][..]),
                false,
                all,
                Status::Limited,
                "limits it to nothing outside itself. ",
            ),
            (
                Some(&["Process"][..]),
                false,
                all,
                Status::Partly,
                "but it can start other programs",
            ),
            (Some(few), true, all, Status::Partly, "but it has native code"),
            (
                Some(few),
                false,
                Some(Kind::Partly),
                Status::Partly,
                "but some of its programs are not Blood's",
            ),
            (Some(few), false, None, Status::Unknown, "has not looked at"),
            (None, false, all, Status::Full, "everything your account can"),
        ] {
            let app = app(caps, native, kind);
            let a = of(&app).unwrap();
            assert_eq!((a.status, a.label.as_str()), (status, status.label()), "{}", a.note);
            assert!(a.note.contains(words), "{}", a.note);
            assert!(a.evidence.is_some());
            let limits = matches!(status, Status::Limited | Status::Partly);
            assert_eq!(
                a.note
                    .contains("BloodBath has not repeated the check. It is not a sandbox"),
                limits
            );
            let state = match status {
                Status::Limited => Some(State::Yes),
                Status::Partly => Some(State::Partial),
                Status::Full => Some(State::No),
                Status::Unknown => None,
            };
            assert_eq!(state_of(&app, FEATURE, Some(Os::Linux)), state);
        }
        let mut beside_others = app(Some(few), true, all);
        beside_others.meta.access.as_mut().unwrap().own_packages = true;
        let a = of(&beside_others).unwrap();
        assert_eq!(a.status, Status::Partly);
        assert!(
            a.note.contains(
                "but it has native code, which Blood does not check; it uses other packages of the project, which can \
                 allow more. "
            ),
            "{}",
            a.note
        );
        let mut unread = app(None, false, all);
        unread.meta.access = None;
        assert_eq!(of(&unread).unwrap().status, Status::Unknown);
        assert_eq!(state_of(&unread, FEATURE, None), None);
    }

    const LINUX: Platform = Platform {
        os: Os::Linux,
        arch: Arch::X86_64,
    };

    #[test]
    fn it_is_shown_where_the_app_runs_and_for_programs_only() {
        let app = app(None, false, Some(Kind::All));
        let windows = Platform {
            os: Os::Windows,
            ..LINUX
        };
        assert!(shown(&app, LINUX, None).is_some() && shown(&app, windows, None).is_none());
        let mut library = app.clone();
        library.manifest.kind = manifest::Kind::Library;
        assert_eq!((of(&library), claim(&library)), (None, None), "no program");
    }

    #[test]
    fn an_installed_app_has_the_status_of_its_own_file() {
        let mut app = app(Some(&["Fs"]), false, Some(Kind::All));
        let file = app.meta.blood[0].file.clone();
        app.meta.assets = vec![crate::assets::Asset {
            url: format!("https://github.com/a/b/releases/download/v0.3.0/{file}"),
            name: file,
            size: 1,
            digest: Some(format!("sha256:{}", "a".repeat(64))),
        }];
        let receipt = |version: &str, sha: &str| Receipt {
            id: app.id().into(),
            name: "Tool".into(),
            version: version.into(),
            method: crate::receipts::Method::Managed {
                format: crate::assets::Format::TarGz,
            },
            source: String::new(),
            verification: crate::receipts::Verification::GithubDigest,
            installed_at: 1,
            files: Vec::new(),
            executables: Vec::new(),
            launch: None,
            gui: false,
            replaces: Vec::new(),
            copies: Default::default(),
            sha256: Some(sha.repeat(64)),
        };
        let label = |r: Receipt| shown(&app, LINUX, Some(&r)).unwrap().0;
        assert_eq!(label(receipt("0.3.0", "a")), "Limited access");
        assert_eq!(label(receipt("0.2.0", "a")), "Limited access in 0.3.0");
        assert_eq!(label(receipt("0.3.0", "b")), "Limited access in 0.3.0");
    }

    #[test]
    fn a_partly_limited_app_is_not_found_by_who_needs_limited_access() {
        assert!(crate::features::meets(FEATURE, State::Yes));
        assert!(!crate::features::meets(FEATURE, State::Partial));
        assert!(crate::features::meets("splits", State::Partial));
    }
}
