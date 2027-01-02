//! Whether Blood compiled what an app installs. The registry lists Blood
//! programs only, and only the file itself tells (see `blood`), so the file
//! of each system is downloaded and its programs are read. None is ever run.
//! VirusTotal is asked about the same files, so that no release is offered
//! before it was scanned, or when Microsoft Defender or more than two other
//! engines flag it (`Scan::clean`, as for a new app): most Blood apps are
//! young, and their files were often uploaded by hand. A file that was looked
//! at before is neither downloaded nor asked about again.

use super::audit::{Check, Outcome, plain};
use super::reconcile::{accept_with, release_blocked};
use super::release_files::{Download, downloads, with_checks};
use super::resolve::Resolved;
use super::review::Scanner;
use bloodbath_core::api::clean;
use bloodbath_core::archive;
use bloodbath_core::assets::Format;
use bloodbath_core::blood::{self, Program};
use bloodbath_core::install::programs_in;
use bloodbath_core::manifest::{Kind, is_valid_binary};
use bloodbath_core::platform::Platform;
use bloodbath_core::policy::Policy;
use bloodbath_core::registry::App;
use bloodbath_core::virustotal::Lookup;
use bloodbath_core::{net, virustotal};
use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

pub const COMPILED: &str = "Compiled by Blood";

pub const NO_DOWNLOAD: &str = "no download for Linux x86-64, Linux ARM64 or macOS ARM64, the systems BloodBath lists Blood \
                               programs for";

/// Why an app has no answer.
#[derive(Debug, Clone, PartialEq)]
pub enum Why {
    /// It is not something the registry lists.
    Refused(String),
    /// Nobody can tell now, such as when a download breaks off.
    Unknown(String),
    /// VirusTotal is not done with it. A later build asks again.
    Waiting(String),
}

type Get<'a> = &'a mut dyn FnMut(&str) -> Result<Vec<u8>, String>;

/// A release file, up to the size the other checks download.
pub fn get(url: &str) -> Result<Vec<u8>, String> {
    virustotal::download(url).map_err(|e| e.to_string())
}

/// VirusTotal, and how many more requests this build may make of it.
pub struct Scans<'a> {
    pub vt: &'a mut dyn Scanner,
    pub budget: &'a mut u32,
}

impl Scans<'_> {
    /// Takes a request from the budget, if one is left.
    fn may_ask(&mut self) -> bool {
        let left = self.budget.checked_sub(1);
        *self.budget = left.unwrap_or_default();
        left.is_some()
    }
}

/// What [`mark`] made of the looked-up apps.
#[derive(Default)]
pub struct Marked {
    pub resolved: Vec<Resolved>,
    /// Those without an answer: their id and why.
    pub failed: Vec<(String, String)>,
    /// The previous entries of those whose new file VirusTotal is not done
    /// with. Nothing is wrong with them, so no issue is opened. A new app
    /// has none.
    pub kept: Vec<App>,
    /// What each of those waits for, for the workflow's summary.
    pub waiting: Vec<String>,
}

/// Sets `blood` on each looked-up app and keeps only its good files. A file
/// that `before` offers too keeps the answer it had. Without `scans`,
/// VirusTotal is not asked.
pub fn mark(
    resolved: Vec<Resolved>,
    before: &BTreeMap<String, App>,
    policy: &Policy,
    get: Get<'_>,
    mut scans: Option<Scans<'_>>,
) -> Marked {
    let mut out = Marked::default();
    for mut r in resolved {
        if r.app.manifest.kind != Kind::Application {
            out.resolved.push(r);
            continue;
        }
        let id = r.app.id().to_string();
        let prev = before.get(&id);
        match look(&mut r.app, prev, policy, get, scans.as_mut()) {
            Ok(left_out) => {
                println!("{id}: {}", said(&r.app.meta.blood));
                for why in left_out {
                    println!("{id}: left out: {why}");
                }
                out.resolved.push(r);
            }
            Err(Why::Refused(why) | Why::Unknown(why)) => out.failed.push((id.clone(), format!("{id}: {why}"))),
            Err(Why::Waiting(why)) => {
                println!("{id}: {why}");
                out.waiting.push(format!("{id}: {why}"));
                out.kept
                    .extend(prev.filter(|prev| !release_blocked(prev, policy)).cloned());
            }
        }
    }
    out
}

/// Reads and scans the file `app` downloads on each system. Those in which
/// Blood compiled nothing, or that cannot be read, are left out of the app:
/// returns why. An error when no file is left, or when one of them cannot be
/// offered yet, so that no system gets a release the others have to wait for.
pub fn look(
    app: &mut App,
    prev: Option<&App>,
    policy: &Policy,
    get: Get<'_>,
    mut scans: Option<&mut Scans<'_>>,
) -> Result<Vec<String>, Why> {
    let (mut good, mut left_out, mut waiting) = (Vec::new(), Vec::new(), Vec::new());
    let mut refused = Vec::new();
    let files = downloads(&app.manifest, &app.meta.assets);
    if files.is_empty() {
        return Err(Why::Refused(NO_DOWNLOAD.into()));
    }
    for file in files {
        if let Some(known) = prev.and_then(|prev| known(prev, app, &file)) {
            good.push(known);
            continue;
        }
        // Not worth a download that this build cannot have scanned.
        if scans.as_ref().is_some_and(|s| *s.budget == 0) {
            waiting.push(waits(app, &file.name));
            continue;
        }
        let looked = fetch(&file, get).and_then(|file| Ok((read(app, &file)?, file)));
        let (found, file) = match looked {
            Ok(looked) => looked,
            Err(Why::Refused(why)) => {
                refused.push(file.name);
                left_out.push(why);
                continue;
            }
            Err(why) => return Err(why),
        };
        good.push(found);
        if let Some(scans) = &mut scans {
            match scan(app, &file, policy, scans) {
                Err(Why::Waiting(why)) => waiting.push(why),
                scanned => scanned?,
            }
        }
    }
    if !waiting.is_empty() {
        return Err(Why::Waiting(waiting.join("; ")));
    }
    if good.is_empty() {
        return Err(Why::Refused(left_out.join("; ")));
    }
    let names: Vec<String> = good.iter().map(|f| f.file.clone()).collect();
    // The manifest picks it for a system it is not for, and would go on doing so.
    if refused.iter().any(|name| names.contains(name)) {
        return Err(Why::Refused(format!(
            "{}. Name the processors its files are for with `arches` in the manifest",
            left_out.join("; ")
        )));
    }
    app.meta.assets = with_checks(&app.meta.assets, &names);
    app.meta.platforms = downloads(&app.manifest, &app.meta.assets)
        .iter()
        .map(|d| d.platform.os)
        .collect();
    app.meta.platforms.dedup();
    app.meta.blood = good;
    Ok(left_out)
}

/// What `prev` says of `file`, when `app` offers the very same one and puts
/// the same programs of it on PATH.
/// shortcut: a file left out of `prev` is downloaded again by each build that
/// looks the app up; remember it once that takes too long.
fn known(prev: &App, app: &App, file: &Download) -> Option<blood::Download> {
    let same = file.sha256.is_some()
        && prev.manifest.binaries == app.manifest.binaries
        && downloads(&prev.manifest, &prev.meta.assets).contains(file);
    let mut found = prev.meta.blood.iter().filter(|_| same);
    found.find(|f| f.file == file.name).cloned()
}

fn waits(app: &App, file: &str) -> String {
    let version = app.meta.latest_version.as_deref().unwrap_or_default();
    format!("{version} waits until VirusTotal has scanned {file}")
}

/// Whether VirusTotal lets this build offer `file`. One that it has never
/// seen is uploaded, for a later build to ask about.
fn scan(app: &App, file: &Fetched, policy: &Policy, scans: &mut Scans<'_>) -> Result<(), Why> {
    let (id, name) = (app.id(), &file.name);
    let version = app.meta.latest_version.as_deref().unwrap_or_default();
    let waiting = Err(Why::Waiting(waits(app, name)));
    let failed = |e: String| Why::Unknown(format!("VirusTotal did not answer about {version}'s {name}: {e}"));
    if !scans.may_ask() {
        return waiting;
    }
    match scans.vt.lookup(&file.sha256).map_err(failed)? {
        Lookup::Done(scan) if scan.clean() => Ok(()),
        Lookup::Done(scan) => {
            let flags = format!(
                "VirusTotal flags {version}'s {name} ({} of {} engines)",
                scan.flagged, scan.engines
            );
            if policy.accepts_sha256(id, &file.sha256) {
                println!("{id}: {flags}, and security.toml accepts the file");
                return Ok(());
            }
            Err(Why::Refused(format!(
                "{flags}. If that is a mistake, {}",
                accept_with(id, &format!("sha256 = [\"{}\"]", file.sha256))
            )))
        }
        Lookup::Unknown if scans.may_ask() => {
            let bytes = fs::read(&file.path).map_err(|e| failed(e.to_string()))?;
            scans.vt.upload(name, &bytes).map_err(failed)?;
            waiting
        }
        Lookup::Unknown | Lookup::Pending => waiting,
    }
}

/// The most an archive may unpack to here, and the most of one program that
/// is read. Blood's programs are about 1 MB.
const MAX_UNPACKED: u64 = 1024 * 1024 * 1024;
const MAX_PROGRAM: u64 = 256 * 1024 * 1024;

fn read_program(path: &Path) -> Result<Vec<u8>, String> {
    let size = fs::metadata(path).map_err(|e| e.to_string())?.len();
    if size > MAX_PROGRAM {
        return Err(format!("a program in it is larger than {} MB", MAX_PROGRAM >> 20));
    }
    fs::read(path).map_err(|e| e.to_string())
}

/// A downloaded file, in a folder of its own that goes with it.
struct Fetched {
    name: String,
    platform: Platform,
    format: Format,
    sha256: String,
    path: PathBuf,
    work: Work,
}

fn fetch(file: &Download, get: Get<'_>) -> Result<Fetched, Why> {
    if !file.format.is_archive() && file.format != Format::Binary {
        return Err(Why::Refused(format!(
            "its {} download, {}, is a {}, which BloodBath cannot look into yet: publish a .tar.gz, a .zip or the \
             program itself",
            file.platform,
            file.name,
            file.format.label()
        )));
    }
    let unknown = |e: String| not_looked_at(&file.name, e);
    let bytes = get(&file.url).map_err(unknown)?;
    let actual = net::sha256(&bytes);
    if file
        .sha256
        .as_ref()
        .is_some_and(|published| !published.eq_ignore_ascii_case(&actual))
    {
        return Err(unknown("it does not match its published SHA-256".into()));
    }
    let work = Work::new().map_err(unknown)?;
    let path = work.0.join("download");
    fs::write(&path, bytes).map_err(|e| unknown(e.to_string()))?;
    Ok(Fetched {
        name: file.name.clone(),
        platform: file.platform,
        format: file.format,
        sha256: actual,
        path,
        work,
    })
}

fn not_looked_at(file: &str, why: String) -> Why {
    Why::Unknown(format!("{file} was not looked at: {why}"))
}

/// Which programs that `app` puts on PATH from `file` are Blood's, and the
/// other programs beside them that are not.
fn read(app: &App, file: &Fetched) -> Result<blood::Download, Why> {
    let unknown = |e: String| not_looked_at(&file.name, e);
    let content = file.work.0.join("content");
    // An archive that does not open now will not open for people either.
    let opened = programs_in(app, &file.path, file.format, file.platform.os, &content, MAX_UNPACKED).map_err(|e| {
        match e.is_too_big() {
            true => unknown(e.to_string()),
            // Its message can name a file in the archive.
            false => Why::Refused(format!(
                "{} could not be opened: {}",
                file.name,
                clean(&e.to_string(), 200)
            )),
        }
    })?;
    if opened.is_empty() {
        return Err(Why::Refused(format!("no program was found in {}", file.name)));
    }
    let placed: Vec<PathBuf> = opened.iter().map(|(_, path)| path.clone()).collect();
    let mut programs = Vec::new();
    for (name, path) in opened {
        // Only programs for PATH need a name that is easy to type.
        let in_bundle = path.parent().is_some_and(|p| p.ends_with("Contents/MacOS"));
        if !is_valid_binary(&if in_bundle {
            name.replace(' ', "-")
        } else {
            name.clone()
        }) {
            return Err(Why::Refused(format!(
                "a program in {} has a name BloodBath does not accept: {}",
                file.name,
                clean(&name, 64)
            )));
        }
        programs.push(Program::read(
            name,
            &read_program(&path).map_err(unknown)?,
            file.platform,
        ));
    }
    let found = [blood::Download {
        file: file.name.clone(),
        programs,
    }];
    if blood::kind(&found).is_none() {
        return Err(Why::Refused(format!(
            "none of its programs was compiled by Blood for {}: {} in {}. A tool for Blood that is written in another \
             language does not belong here",
            file.platform,
            blood::names(&found, false),
            file.name
        )));
    }
    let [mut found] = found;
    if file.format.is_archive() {
        let mut beside = Vec::new();
        others(&content, &placed, &mut beside).map_err(unknown)?;
        found.programs.extend(beside);
    }
    Ok(found)
}

/// The most programs beside those on PATH that the index names of one file.
const MOST_OTHERS: usize = 20;

/// Adds the programs below `dir` that are neither `placed` on PATH nor Blood's,
/// up to [`MOST_OTHERS`].
/// shortcut: one larger than `MAX_PROGRAM` is not named, because that is
/// nearly always data.
fn others(dir: &Path, placed: &[PathBuf], found: &mut Vec<Program>) -> Result<(), String> {
    let mut entries: Vec<_> = fs::read_dir(dir)
        .and_then(Iterator::collect)
        .map_err(|e| e.to_string())?;
    entries.sort_by_key(fs::DirEntry::path);
    for entry in entries {
        if found.len() == MOST_OTHERS {
            break;
        }
        let (path, kind) = (entry.path(), entry.file_type().map_err(|e| e.to_string())?);
        if kind.is_dir() {
            others(&path, placed, found)?;
        } else if kind.is_file() && !placed.contains(&path) && entry.metadata().is_ok_and(|m| m.len() <= MAX_PROGRAM) {
            let name = clean(&entry.file_name().to_string_lossy(), 64);
            found.extend(program(name, &path)?.filter(|p| !p.blood));
        }
    }
    Ok(())
}

/// "tool-linux.tar.gz: tool (compiled by Blood)" for each file, for the log.
fn said(files: &[blood::Download]) -> String {
    let programs = |f: &blood::Download| -> Vec<String> {
        let said = f.programs.iter().map(|p| format!("{} ({})", p.name, how(p.blood)));
        said.collect()
    };
    let files: Vec<String> = files
        .iter()
        .map(|f| format!("{}: {}", f.file, programs(f).join(", ")))
        .collect();
    files.join("; ")
}

fn how(blood: bool) -> &'static str {
    if blood {
        "compiled by Blood"
    } else {
        "not compiled by Blood"
    }
}

/// The New app check's row for what [`look`] made of `files`.
pub fn check(looked: &Result<Vec<String>, Why>, files: &[blood::Download]) -> Check {
    let new = |outcome, detail: String| Check::new(COMPILED, outcome, detail);
    let left_out = match looked {
        Ok(left_out) => left_out,
        Err(Why::Refused(why)) => return new(Outcome::Fail, format!("Refused: {}.", plain(why))),
        Err(Why::Unknown(why) | Why::Waiting(why)) => {
            return new(Outcome::Human, format!("Not known: {}.", plain(why)));
        }
    };
    let names: Vec<&str> = files.iter().map(|f| f.file.as_str()).collect();
    let bloods = format!(
        "Blood compiled {} in {}",
        plain(&blood::names(files, true)),
        plain(&names.join(", "))
    );
    let mut row = match blood::kind(files) {
        Some(blood::Kind::All) => new(Outcome::Pass, format!("{bloods}.")),
        _ => new(
            Outcome::Human,
            format!("{bloods}, but not {}.", plain(&blood::names(files, false))),
        ),
    };
    let by_text: Vec<&str> = files
        .iter()
        .flat_map(|f| &f.programs)
        .filter(|p| p.by_text)
        .map(|p| p.name.as_str())
        .collect();
    if !by_text.is_empty() {
        row.outcome = row.outcome.max(Outcome::Human);
        row.detail.push_str(&format!(
            " Only the text of Blood's runtime shows that of {}, not the section its compiler adds. A program that holds \
             another Blood program, or looks for that text, has it too: check how the release is built.",
            plain(&by_text.join(", "))
        ));
    }
    if !left_out.is_empty() {
        row.outcome = row.outcome.max(Outcome::Noted);
        row.detail
            .push_str(&format!(" Not offered: {}.", plain(&left_out.join("; "))));
    }
    row
}

/// `inspect`: what a program or archive on this computer is, for someone who
/// wants to submit it. Fails when Blood compiled nothing in it.
pub fn inspect(file: &Path) -> Result<(), Vec<String>> {
    let at = |e: String| vec![format!("{}: {e}", file.display())];
    let programs = programs_of(file).map_err(at)?;
    if programs.is_empty() {
        return Err(at("no Linux or Mac program in it".into()));
    }
    for p in &programs {
        println!("{}: {}", p.name, how(p.blood));
    }
    if !programs.iter().any(|p| p.blood) {
        return Err(at("none of its programs was compiled by Blood".into()));
    }
    Ok(())
}

/// Every program for Linux or a Mac in `file`, whatever the file is called.
fn programs_of(file: &Path) -> Result<Vec<Program>, String> {
    let mut start = Vec::new();
    fs::File::open(file)
        .and_then(|f| f.take(6).read_to_end(&mut start))
        .map_err(|e| e.to_string())?;
    let format = match start.as_slice() {
        [0x1f, 0x8b, ..] => Format::TarGz,
        [b'P', b'K', ..] => Format::Zip,
        [0xfd, b'7', b'z', b'X', b'Z', 0] => Format::TarXz,
        _ => {
            let name = file.file_name().unwrap_or_default().to_string_lossy().into_owned();
            return Ok(program(name, file)?.into_iter().collect());
        }
    };
    let work = Work::new()?;
    let content = work.0.join("content");
    let mut files = archive::extract_up_to(MAX_UNPACKED, file, format, &content).map_err(|e| e.to_string())?;
    files.sort_by(|a, b| a.path.cmp(&b.path));
    let mut found = Vec::new();
    for f in files {
        found.extend(program(
            clean(&f.path.display().to_string(), 200),
            &content.join(&f.path),
        )?);
    }
    Ok(found)
}

/// `path` when it is a program for a system that BloodBath lists programs for.
fn program(name: String, path: &Path) -> Result<Option<Program>, String> {
    let bytes = read_program(path)?;
    // An ELF program can look like a library: only the name tells.
    let library = name.contains(".so.") || name.ends_with(".so") || name.ends_with(".node");
    Ok((blood::is_program(&bytes) && !library).then(|| Program {
        name,
        blood: blood::detect(&bytes).is_some(),
        size: bytes.len() as u64,
        by_text: false,
    }))
}

/// A folder of its own, removed when done.
struct Work(PathBuf);

impl Work {
    fn new() -> Result<Work, String> {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("bloodbath-compiled-{}-{n}", std::process::id()));
        fs::create_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        Ok(Work(dir))
    }
}

impl Drop for Work {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{app, pasted};

    const NAME: &str = "tool-x86_64-linux";

    fn elf(name: &str) -> Vec<u8> {
        fs::read(format!("{}/tests/data/elf/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap()
    }

    fn resolved(version: &str, bytes: &[u8]) -> Resolved {
        let digest = format!("sha256:{}", net::sha256(bytes));
        let mut app = app(version, None, None, &[(NAME, &digest)]);
        app.meta.assets[0].url = format!("https://example.com/{version}/{NAME}");
        Resolved {
            app,
            report: Vec::new(),
            warn: Vec::new(),
            funding_unknown: false,
            by_actions: Vec::new(),
            default_branch: "main".into(),
        }
    }

    type Before = BTreeMap<String, App>;

    /// [`mark`] for one app, without VirusTotal.
    fn mark_one(r: Resolved, before: &Before, get: Get<'_>) -> Marked {
        mark(vec![r], before, &Policy::default(), get, None)
    }

    fn look_once(app: &mut App, get: Get<'_>) -> Result<Vec<String>, Why> {
        look(app, None, &Policy::default(), get, None)
    }

    #[test]
    fn a_release_is_downloaded_once() {
        let bloods = elf("blood");
        let mut downloads = 0;
        let mut get = |_: &str| {
            downloads += 1;
            Ok(bloods.clone())
        };
        let first = mark_one(resolved("v1", &bloods), &Before::new(), &mut get);
        assert!(first.failed.is_empty(), "{:?}", first.failed);
        let first = &first.resolved[0].app;
        assert_eq!(first.blood(), Some(blood::Kind::All));
        let before = Before::from([("tool".to_string(), first.clone())]);
        let again = mark_one(resolved("v1", &bloods), &before, &mut get);
        assert_eq!(again.resolved[0].app.meta.blood, first.meta.blood);
        mark_one(resolved("v2", &bloods), &before, &mut get);
        let mut other_program = resolved("v1", &bloods);
        other_program.app.manifest.binaries = vec!["helper".into()];
        mark_one(other_program, &before, &mut get);
        assert_eq!(downloads, 3, "the first release, the new one and the changed manifest");
    }

    /// Gives every lookup the same answer, and counts what it was asked.
    struct FakeVt {
        answer: Result<Lookup, String>,
        lookups: u32,
        uploads: u32,
    }

    impl Scanner for FakeVt {
        fn lookup(&mut self, sha256: &str) -> Result<Lookup, String> {
            assert_eq!(sha256, net::sha256(&elf("blood")), "the hash of the file itself");
            self.lookups += 1;
            self.answer.clone()
        }
        fn download(&mut self, url: &str) -> Result<Vec<u8>, String> {
            panic!("{url} was downloaded already")
        }
        fn upload(&mut self, _: &str, bytes: &[u8]) -> Result<(), String> {
            assert_eq!(bytes, elf("blood"));
            self.uploads += 1;
            Ok(())
        }
        fn wait(&mut self) {
            panic!("no build waits for a scan")
        }
    }

    fn flagged(engines: u32) -> Result<Lookup, String> {
        Ok(Lookup::Done(virustotal::Scan {
            sha256: String::new(),
            flagged: engines,
            engines: 60,
            defender: false,
            flagged_by: Vec::new(),
        }))
    }

    /// The entry of v1, looked at before.
    fn listed() -> Before {
        let first = mark_one(resolved("v1", &elf("blood")), &Before::new(), &mut |_| Ok(elf("blood")));
        Before::from([("tool".to_string(), first.resolved[0].app.clone())])
    }

    /// What becomes of `version` when VirusTotal gives `answer`, and the
    /// lookups and uploads that took.
    fn scanned(
        version: &str,
        before: &Before,
        policy: &Policy,
        answer: Result<Lookup, String>,
        mut budget: u32,
    ) -> (Marked, [u32; 2]) {
        let may_ask = budget > 0;
        let mut vt = FakeVt {
            answer,
            lookups: 0,
            uploads: 0,
        };
        let scans = Scans {
            vt: &mut vt,
            budget: &mut budget,
        };
        let new = vec![resolved(version, &elf("blood"))];
        let mut get = |_: &str| {
            assert!(may_ask, "downloaded for no scan");
            Ok(elf("blood"))
        };
        let marked = mark(new, before, policy, &mut get, Some(scans));
        (marked, [vt.lookups, vt.uploads])
    }

    #[test]
    fn a_new_release_is_offered_once_its_scan_is_clean() {
        let (before, none) = (listed(), Policy::default());
        // One or two engines are often wrong, so clean allows for them.
        for engines in [0, 2] {
            let (m, _) = scanned("v2", &before, &none, flagged(engines), 9);
            assert_eq!(m.resolved[0].app.meta.latest_version.as_deref(), Some("v2"));
        }

        let (m, _) = scanned("v2", &before, &none, flagged(3), 9);
        assert!(m.resolved.is_empty() && m.kept.is_empty());
        assert!(
            m.failed[0].1.contains("(3 of 60 engines)") && m.failed[0].1.contains("sha256 = [\""),
            "{:?}",
            m.failed
        );
        let (m, _) = scanned("v2", &before, &none, Err("HTTP 401".into()), 9);
        assert!(
            m.failed[0].1.ends_with("HTTP 401"),
            "a maintainer hears of it: {:?}",
            m.failed
        );
    }

    #[test]
    fn the_previous_release_stays_until_the_scan_is_done() {
        let (before, none) = (listed(), Policy::default());
        // Never seen, still being scanned, and past what one build may ask.
        for (answer, budget, asked) in [
            (Lookup::Unknown, 9, [1, 1]),
            (Lookup::Pending, 9, [1, 0]),
            (Lookup::Unknown, 1, [1, 0]),
            (Lookup::Unknown, 0, [0, 0]),
        ] {
            let (m, did) = scanned("v2", &before, &none, Ok(answer.clone()), budget);
            assert_eq!(did, asked, "{answer:?} with {budget}");
            assert!(m.resolved.is_empty() && m.failed.is_empty(), "nobody is alarmed");
            assert_eq!(m.kept, [before["tool"].clone()]);
            assert_eq!(
                m.waiting,
                ["tool: v2 waits until VirusTotal has scanned tool-x86_64-linux"]
            );

            let (m, _) = scanned("v1", &Before::new(), &none, Ok(answer), budget);
            assert!(
                m.resolved.is_empty() && m.failed.is_empty() && m.kept.is_empty(),
                "a new app waits"
            );
            assert_eq!(m.waiting.len(), 1);
        }
        let pulled =
            Policy::parse("[[block]]\napp = \"tool\"\nversions = [\"v1\"]\nreason = \"x\"\ndate = \"2026-12-17\"\n");
        let (m, _) = scanned("v2", &before, &pulled.unwrap(), Ok(Lookup::Pending), 9);
        assert!(m.kept.is_empty(), "a pulled release does not come back");
    }

    #[test]
    fn a_release_seen_before_is_not_asked_about() {
        let (m, asked) = scanned("v1", &listed(), &Policy::default(), flagged(9), 9);
        assert_eq!((m.resolved.len(), asked), (1, [0, 0]));
    }

    #[test]
    fn a_flagged_file_is_accepted_by_its_hash_only() {
        let version = Policy::parse("[[accept]]\napp = \"tool\"\nversion = \"v2\"\n").unwrap();
        let (m, _) = scanned("v2", &listed(), &version, flagged(9), 9);
        assert_eq!(
            m.resolved.len(),
            0,
            "yes to a file made by hand is not yes to its flags"
        );
        let (m, _) = scanned("v2", &listed(), &pasted(&m.failed[0].1), flagged(9), 9);
        assert_eq!(m.resolved.len(), 1);
    }

    #[test]
    fn what_blood_did_not_compile_is_refused() {
        let other = elf("other");
        let Marked {
            resolved: kept, failed, ..
        } = mark_one(resolved("v1", &other), &Before::new(), &mut |_| Ok(other.clone()));
        assert!(kept.is_empty());
        assert!(
            failed[0]
                .1
                .contains("none of its programs was compiled by Blood for Linux x86-64: "),
            "{failed:?}"
        );

        let mut windows_only = resolved("v1", &other).app;
        windows_only.meta.assets[0].name = "tool-x86_64-windows.zip".into();
        let found = look_once(&mut windows_only, &mut |_| panic!("nothing to download"));
        assert_eq!(found, Err(Why::Refused(NO_DOWNLOAD.into())));
        assert_eq!(check(&found, &[]).outcome, Outcome::Fail);

        let changed = look_once(&mut resolved("v1", &other).app, &mut |_| Ok(elf("blood")));
        assert_eq!(check(&changed, &[]).outcome, Outcome::Human, "{changed:?}");
    }

    /// An archive with these programs, each one of `tests/data/elf`.
    fn tar_gz(files: &[(String, &str)]) -> Vec<u8> {
        let mut tar = tar::Builder::new(flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast()));
        for (path, program) in files {
            let bytes = elf(program);
            let mut header = tar::Header::new_gnu();
            header.set_size(bytes.len() as u64);
            header.set_mode(0o755);
            tar.append_data(&mut header, path, &bytes[..]).unwrap();
        }
        tar.into_inner().unwrap().finish().unwrap()
    }

    /// What [`look`] says of `tool` from an archive.
    fn packed(archive: &[u8]) -> App {
        let mut app = resolved("v1", archive).app;
        app.manifest.binaries = vec!["tool".into()];
        app.meta.assets[0].name = "tool-x86_64-linux.tar.gz".into();
        look_once(&mut app, &mut |_| Ok(archive.to_vec())).unwrap();
        app
    }

    #[test]
    fn a_program_beside_it_that_is_not_bloods_is_named() {
        let files = [
            ("tool", "blood"),
            ("bin/helper", "other"),
            ("bin/own", "blood"),
            ("lib/c.so", "other"),
            ("lib/addon.node", "other"),
        ];
        let app = packed(&tar_gz(&files.map(|(path, program)| (path.into(), program))));
        assert_eq!(app.blood(), Some(blood::Kind::Partly));
        assert_eq!(blood::names(&app.meta.blood, true), "tool");
        assert_eq!(blood::names(&app.meta.blood, false), "helper");
    }

    #[test]
    fn an_archive_full_of_programs_does_not_fill_the_index() {
        let mut files = vec![("tool".to_string(), "blood")];
        files.extend((10..40).map(|n| (format!("bin/{n}{}", "x".repeat(80)), "other")));
        let app = packed(&tar_gz(&files));
        let programs = &app.meta.blood[0].programs;
        assert_eq!(programs.len(), 1 + MOST_OTHERS);
        assert!(programs.iter().all(|p| p.name.chars().count() <= 64));
        assert!(blood::names(&app.meta.blood, false).ends_with(" and 14 more"));
    }

    #[test]
    fn a_maintainer_looks_at_a_program_that_only_has_the_text() {
        let mut program = elf("other");
        program.extend(b"blood trap: %s in %.*s");
        let mut app = resolved("v1", &program).app;
        let looked = look_once(&mut app, &mut |_| Ok(program.clone()));
        assert_eq!(app.blood(), Some(blood::Kind::All));
        let row = check(&looked, &app.meta.blood);
        assert_eq!(row.outcome, Outcome::Human);
        assert!(
            row.detail.contains("Only the text of Blood's runtime"),
            "{}",
            row.detail
        );
    }

    /// `blood`, marked as a program for ARM64.
    fn arm64() -> Vec<u8> {
        let mut program = elf("blood");
        program[18] = 183;
        program
    }

    #[test]
    fn a_file_is_offered_only_on_the_system_it_is_for() {
        let mut any = resolved("v1", &elf("blood")).app;
        any.meta.assets[0].name = "tool-linux".into();
        let install = |more: &str| {
            let route = "[linux]\ntype = \"binary\"\nasset_pattern = \"tool-linux\"\n";
            toml::from_str(&format!("{route}{more}")).unwrap()
        };
        any.manifest.install = install("");
        let found = look_once(&mut any, &mut |_| Ok(elf("blood")));
        assert!(
            matches!(&found, Err(Why::Refused(why)) if why.contains("for Linux ARM64") && why.contains("`arches`")),
            "{found:?}"
        );
        any.manifest.install = install("arches = [\"x86_64\"]\n");
        assert_eq!(look_once(&mut any, &mut |_| Ok(elf("blood"))), Ok(Vec::new()));
    }

    /// An app with a file for each system: `blood` for Linux, and `mac`.
    fn on_each_system(version: &str, mac: &[u8]) -> Resolved {
        let mut r = resolved(version, &elf("blood"));
        let linux = r.app.meta.assets[0].clone();
        let file = |name: &str, bytes: &[u8]| bloodbath_core::assets::Asset {
            name: name.into(),
            url: format!("https://example.com/{version}/{name}"),
            digest: Some(format!("sha256:{}", net::sha256(bytes))),
            ..linux.clone()
        };
        r.app.meta.assets = vec![
            file(NAME, &elf("blood")),
            file("tool-aarch64-linux", &arm64()),
            file("tool-macos-arm64", mac),
            file("tool-macos-arm64.sha256", b""),
        ];
        r
    }

    #[test]
    fn only_the_files_that_are_bloods_are_offered() {
        let mut asked = Vec::new();
        let mut get = |url: &str| {
            asked.push(url.to_string());
            Ok(match url {
                url if url.contains("macos") => elf("other"),
                url if url.contains("aarch64") => arm64(),
                _ => elf("blood"),
            })
        };
        let first = mark_one(on_each_system("v1", &elf("other")), &Before::new(), &mut get);
        let app = &first.resolved[0].app;
        let names: Vec<&str> = app.meta.assets.iter().map(|a| a.name.as_str()).collect();
        assert_eq!(
            names,
            [NAME, "tool-aarch64-linux"],
            "neither the Mac file nor its checksum"
        );
        assert_eq!(app.meta.platforms, [bloodbath_core::platform::Os::Linux]);
        assert_eq!(app.meta.blood.len(), 2);

        // One file that cannot be read now holds the whole release back.
        let mut broken = |url: &str| match url.contains("macos") {
            true => Err("cut off".to_string()),
            false => Ok(elf("blood")),
        };
        let next = mark_one(on_each_system("v2", &elf("blood")), &Before::new(), &mut broken);
        assert!(next.resolved.is_empty() && next.failed[0].1.ends_with("cut off"));

        let before = Before::from([("tool".to_string(), app.clone())]);
        let count = asked.len();
        mark_one(on_each_system("v1", &elf("other")), &before, &mut |url| {
            asked.push(url.to_string());
            Ok(elf("other"))
        });
        assert_eq!(
            asked[count..],
            ["https://example.com/v1/tool-macos-arm64"],
            "the rest is known"
        );
    }

    #[test]
    fn a_program_with_a_name_to_deceive_is_refused() {
        let mut tar = tar::Builder::new(flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast()));
        let bytes = elf("blood");
        let mut header = tar::Header::new_gnu();
        header.set_size(bytes.len() as u64);
        header.set_mode(0o755);
        tar.append_data(&mut header, "tool\n\u{202e}checked", bytes.as_slice())
            .unwrap();
        let archive = tar.into_inner().unwrap().finish().unwrap();
        let mut app = resolved("v1", &archive).app;
        app.meta.assets[0].name.push_str(".tar.gz");
        app.manifest.binaries.clear();
        match look_once(&mut app, &mut |_| Ok(archive.clone())) {
            Err(Why::Refused(why)) => assert!(
                why.contains("does not accept") && !why.contains(['\n', '\u{202e}']),
                "{why}"
            ),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn the_check_names_what_is_not_bloods() {
        let row = |kind, left_out: &[String]| check(&Ok(left_out.to_vec()), &blood::example(kind));
        assert_eq!(row(blood::Kind::All, &[]).outcome, Outcome::Pass);
        let partly = row(blood::Kind::Partly, &[]);
        assert_eq!(partly.outcome, Outcome::Human);
        assert!(partly.detail.ends_with("but not helper."), "{}", partly.detail);
        let fewer = row(blood::Kind::All, &["a Mac file".into()]);
        assert_eq!(fewer.outcome, Outcome::Noted);
        assert!(fewer.detail.ends_with("Not offered: a Mac file."), "{}", fewer.detail);
    }
}
