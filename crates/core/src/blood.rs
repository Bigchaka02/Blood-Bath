//! Whether a program was compiled by Blood, read from the file itself.
//! GitHub does not know the language, so nothing else tells for sure. Blood's
//! compiler leaves two signs in Linux and macOS programs, and one is enough:
//! its table of source places, in a section of its own, and the text its
//! runtime prints when a program stops itself. `strip` leaves both there, but
//! a build without source places (`--strip-blame`) has only the text. Windows
//! programs are not looked at. Nothing here runs a program, and any bytes at
//! all are a valid question.

use crate::platform::{Arch, Os, Platform};
use serde::{Deserialize, Serialize};

/// The section Blood's compiler adds; Mach-O has it as `__blood_blame`.
const ELF_MARK: &[u8] = b".blood_blame";
const MACHO_MARK: &[u8; 16] = b"__blood_blame\0\0\0";
/// What Blood's runtime prints with when a program stops itself.
const TRAP_TEXT: &[u8] = b"blood trap: %s in %.*s";

/// What Blood compiled `program` for: Linux on x86-64 or ARM64, or a Mac with
/// ARM64, also inside a universal file. `None` when Blood did not compile it.
/// Code in other languages that is linked into it cannot be told from the file.
pub fn detect(program: &[u8]) -> Option<Platform> {
    signs(program).map(|(platform, _)| platform)
}

/// What [`detect`] found, and whether only the text shows it.
fn signs(program: &[u8]) -> Option<(Platform, bool)> {
    let found = |marked: Option<bool>, program: &[u8], os, arch| match marked {
        Some(true) => Some((Platform { os, arch }, false)),
        _ => has_trap_text(program).then_some((Platform { os, arch }, true)),
    };
    if let Some(arch) = elf_arch(program) {
        return found(has_elf_mark(program), program, Os::Linux, arch);
    }
    let mac = mac_program(program)?;
    found(has_macho_mark(mac), mac, Os::Macos, Arch::Aarch64)
}

/// A program for a system [`detect`] knows, whatever compiled it. An ELF
/// library counts too: it has the same form.
pub fn is_program(file: &[u8]) -> bool {
    elf_arch(file).is_some() || mac_program(file).is_some()
}

/// The Mac program for ARM64 that `file` is, or has in it.
fn mac_program(file: &[u8]) -> Option<&[u8]> {
    [Some(file), universal_arm64(file)]
        .into_iter()
        .flatten()
        .find(|p| is_mac_program(p) == Some(true))
}

fn has_trap_text(program: &[u8]) -> bool {
    program.windows(TRAP_TEXT.len()).any(|w| w == TRAP_TEXT)
}

const X86_64: u16 = 62;
const AARCH64: u16 = 183;

/// `None` when this is not an ELF program or library.
/// Object files, which are not programs yet, do not count.
fn elf_arch(elf: &[u8]) -> Option<Arch> {
    if elf.get(..6)? != b"\x7fELF\x02\x01" || !matches!(u16_at(elf, 16)?, 2 | 3) {
        return None;
    }
    match u16_at(elf, 18)? {
        X86_64 => Some(Arch::X86_64),
        AARCH64 => Some(Arch::Aarch64),
        _ => None,
    }
}

/// `None` when its section table is missing or broken.
fn has_elf_mark(elf: &[u8]) -> Option<bool> {
    let size = usize::from(u16_at(elf, 58)?);
    if size < 64 {
        return None;
    }
    let table = usize::try_from(u64_at(elf, 40)?).ok()?;
    let count = usize::from(u16_at(elf, 60)?);
    let section = |i: usize| table.checked_add(i.checked_mul(size)?);
    let names = section(usize::from(u16_at(elf, 62)?))?;
    let from = usize::try_from(u64_at(elf, names.checked_add(24)?)?).ok()?;
    let len = usize::try_from(u64_at(elf, names.checked_add(32)?)?).ok()?;
    let names = elf.get(from..from.checked_add(len)?)?;
    Some((0..count).map_while(section).any(|at| {
        u32_at(elf, at)
            .and_then(|start| names.get(start as usize..))
            .and_then(|rest| rest.strip_prefix(ELF_MARK))
            .is_some_and(|rest| rest.first() == Some(&0))
    }))
}

const MACHO_ARM64: u32 = 0x0100_000c;

/// A Mac program for ARM64.
fn is_mac_program(macho: &[u8]) -> Option<bool> {
    const EXECUTE: u32 = 2;
    Some(macho.get(..4)? == b"\xcf\xfa\xed\xfe" && u32_at(macho, 4)? == MACHO_ARM64 && u32_at(macho, 12)? == EXECUTE)
}

/// `None` when its list of segments is broken.
fn has_macho_mark(macho: &[u8]) -> Option<bool> {
    const SEGMENT_64: u32 = 0x19;
    const SECTIONS_AT: usize = 72;
    const SECTION_SIZE: usize = 80;
    let mut at = 32usize;
    for _ in 0..u32_at(macho, 16)? {
        let size = u32_at(macho, at.checked_add(4)?)? as usize;
        let command = macho.get(at..at.checked_add(size)?)?;
        // Smaller than its own header, it would be read again and again.
        if size < 8 {
            return None;
        }
        if u32_at(command, 0)? == SEGMENT_64
            && command
                .get(SECTIONS_AT..)?
                .as_chunks::<SECTION_SIZE>()
                .0
                .iter()
                .take(u32_at(command, 64)? as usize)
                .any(|section| section.starts_with(MACHO_MARK) && section[16..].starts_with(b"__TEXT\0"))
        {
            return Some(true);
        }
        at += size;
    }
    Some(false)
}

/// The ARM64 program in a universal file, whose own header is big endian.
fn universal_arm64(file: &[u8]) -> Option<&[u8]> {
    if file.get(..4)? != b"\xca\xfe\xba\xbe" {
        return None;
    }
    let u32_be = |at| bytes_at(file, at).map(u32::from_be_bytes);
    // A Java class file starts the same way, with a version here.
    let count = u32_be(4)?.min(16) as usize;
    (0..count).map(|i| 8 + i * 20).find_map(|entry| {
        let (from, len) = (u32_be(entry + 8)? as usize, u32_be(entry + 12)? as usize);
        (u32_be(entry)? == MACHO_ARM64).then(|| file.get(from..from.checked_add(len)?))?
    })
}

fn bytes_at<const N: usize>(bytes: &[u8], at: usize) -> Option<[u8; N]> {
    bytes.get(at..at.checked_add(N)?)?.try_into().ok()
}

fn u16_at(bytes: &[u8], at: usize) -> Option<u16> {
    bytes_at(bytes, at).map(u16::from_le_bytes)
}

fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    bytes_at(bytes, at).map(u32::from_le_bytes)
}

fn u64_at(bytes: &[u8], at: usize) -> Option<u64> {
    bytes_at(bytes, at).map(u64::from_le_bytes)
}

/// One program in a download.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Program {
    pub name: String,
    /// Compiled by Blood, for the system its file is offered on.
    pub blood: bool,
    /// In bytes. 0: not recorded.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub size: u64,
    /// Only the runtime's text shows that it is Blood's, which a program that
    /// holds another one, or looks for that text, has too. Not in the index.
    #[serde(skip)]
    pub by_text: bool,
}

fn is_zero(n: &u64) -> bool {
    *n == 0
}

impl Program {
    /// The program `name`, whose file holds `bytes` and is for `platform`.
    pub fn read(name: String, bytes: &[u8], platform: Platform) -> Program {
        let signs = signs(bytes).filter(|(made_for, _)| *made_for == platform);
        Program {
            name,
            blood: signs.is_some(),
            size: bytes.len() as u64,
            by_text: signs.is_some_and(|(_, by_text)| by_text),
        }
    }
}

/// What the registry builder found in one file an app offers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Download {
    pub file: String,
    /// The programs it puts on PATH, and those beside them that Blood did not
    /// compile.
    pub programs: Vec<Program>,
}

/// All files of an app, in one word.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Blood compiled every program.
    All,
    /// Some programs are not Blood's.
    Partly,
}

impl Kind {
    /// How the app was built, for a fact on its page.
    pub fn label(self) -> &'static str {
        match self {
            Kind::All => "Blood only",
            Kind::Partly => "Partly Blood",
        }
    }
}

/// `None` when no program in `files` is Blood's; the registry refuses those.
pub fn kind(files: &[Download]) -> Option<Kind> {
    let is = |blood| files.iter().flat_map(|f| &f.programs).any(|p| p.blood == blood);
    is(true).then(|| if is(false) { Kind::Partly } else { Kind::All })
}

/// The programs in `files` that are Blood's, or are not, by name: "a, b and c",
/// or the first six and how many more.
pub fn names(files: &[Download], blood: bool) -> String {
    let mut names: Vec<String> = Vec::new();
    for p in files.iter().flat_map(|f| &f.programs).filter(|p| p.blood == blood) {
        // From the app's archive, by way of an index.
        let name = crate::api::clean(&p.name, 64);
        if !names.contains(&name) {
            names.push(name);
        }
    }
    if names.len() > 7 {
        let more = names.split_off(6).len();
        names.push(format!("{more} more"));
    }
    crate::wording::and_list(names.iter().map(String::as_str))
}

/// The files of an app of this kind, for tests.
#[doc(hidden)]
pub fn example(kind: Kind) -> Vec<Download> {
    let program = |name: &str, blood| Program {
        name: name.into(),
        blood,
        size: 0,
        by_text: false,
    };
    let mut programs = vec![program("tool", true)];
    if kind == Kind::Partly {
        programs.push(program("helper", false));
    }
    vec![Download {
        file: "tool-x86_64-linux.tar.gz".into(),
        programs,
    }]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Real programs cut down to their headers and section table.
    const BLOOD: &[u8] = include_bytes!("../tests/data/elf/blood");
    const OTHER: &[u8] = include_bytes!("../tests/data/elf/other");

    fn elf(kind: u16, machine: u16, section: &str) -> Vec<u8> {
        let names = format!("\0{section}\0");
        let mut out = vec![0; 64];
        out[..6].copy_from_slice(b"\x7fELF\x02\x01");
        out[16..18].copy_from_slice(&kind.to_le_bytes());
        out[18..20].copy_from_slice(&machine.to_le_bytes());
        out[40] = 64;
        (out[58], out[60]) = (64, 1);
        let mut header = [0; 64];
        header[0] = 1;
        header[24] = 128;
        header[32] = names.len() as u8;
        out.extend(header);
        out.extend(names.bytes());
        out
    }

    /// A Mac program with these sections, in one segment each.
    fn macho(processor: u32, sections: &[(&str, &str)]) -> Vec<u8> {
        let name = |s: &str| {
            let mut n = [0; 16];
            n[..s.len()].copy_from_slice(s.as_bytes());
            n
        };
        let mut out = vec![0; 32];
        out[..4].copy_from_slice(b"\xcf\xfa\xed\xfe");
        out[4..8].copy_from_slice(&processor.to_le_bytes());
        out[12] = 2;
        out[16] = sections.len() as u8;
        for (segment, section) in sections {
            let mut command = [0; 152];
            (command[0], command[4], command[64]) = (0x19, 152, 1);
            command[72..88].copy_from_slice(&name(section));
            command[88..104].copy_from_slice(&name(segment));
            out.extend(command);
        }
        out
    }

    fn universal(programs: &[(u32, Vec<u8>)]) -> Vec<u8> {
        let mut out = b"\xca\xfe\xba\xbe".to_vec();
        out.extend((programs.len() as u32).to_be_bytes());
        let mut from = 8 + programs.len() * 20;
        for (processor, bytes) in programs {
            for n in [*processor, 0, from as u32, bytes.len() as u32, 0] {
                out.extend(n.to_be_bytes());
            }
            from += bytes.len();
        }
        out.extend(programs.iter().flat_map(|(_, b)| b));
        out
    }

    #[test]
    fn programs_are_told_apart_on_each_system() {
        const X86_64_MAC: u32 = 0x0100_0007;
        let marked = &[("__PAGEZERO", ""), ("__TEXT", "__blood_blame")];
        let mac = macho(MACHO_ARM64, marked);
        let intel = macho(X86_64_MAC, marked);
        let with_text = |mut program: Vec<u8>| {
            program.extend(TRAP_TEXT);
            program
        };
        for (program, made_for, what) in [
            (BLOOD.to_vec(), "linux-x86_64", "a real Linux program"),
            (OTHER.to_vec(), "", "a real C program"),
            (elf(2, 183, ".blood_blame"), "linux-aarch64", "Linux ARM64"),
            (elf(3, 62, ".blood_blame2"), "", "another section"),
            (with_text(OTHER.to_vec()), "linux-x86_64", "built without source places"),
            (with_text(elf(1, 62, ".text")), "", "an object file with the text"),
            (
                with_text(macho(MACHO_ARM64, &[("__TEXT", "__text")])),
                "macos-aarch64",
                "a Mac program built without source places",
            ),
            (TRAP_TEXT.to_vec(), "", "the text alone"),
            (elf(3, 40, ".blood_blame"), "", "32-bit ARM"),
            (elf(1, 62, ".blood_blame"), "", "an object file"),
            (mac.clone(), "macos-aarch64", "a Mac program"),
            (macho(MACHO_ARM64, &[("__TEXT", "__text")]), "", "a C Mac program"),
            (
                macho(MACHO_ARM64, &[("__DATA", "__blood_blame")]),
                "",
                "another segment",
            ),
            (intel.clone(), "", "a program for Intel Macs"),
            (
                universal(&[(X86_64_MAC, intel.clone()), (MACHO_ARM64, mac.clone())]),
                "macos-aarch64",
                "a universal Mac program",
            ),
            (universal(&[(X86_64_MAC, intel)]), "", "a universal one for Intel only"),
            (b"#!/bin/sh\n".to_vec(), "", "a script"),
            (Vec::new(), "", "nothing"),
        ] {
            assert_eq!(
                detect(&program).map(Platform::key).unwrap_or_default(),
                made_for,
                "{what}"
            );
        }
    }

    #[test]
    fn broken_files_never_panic() {
        let mac = macho(MACHO_ARM64, &[("__TEXT", "__text"), ("__TEXT", "__blood_blame")]);
        for good in [BLOOD.to_vec(), mac.clone(), universal(&[(MACHO_ARM64, mac)])] {
            for len in 0..good.len() {
                detect(&good[..len]);
            }
            for at in 0..good.len() {
                for byte in [0, 0x7f, 0xff] {
                    let mut bad = good.clone();
                    bad[at] = byte;
                    detect(&bad);
                    let end = (at + 8).min(bad.len());
                    bad[at..end].fill(byte);
                    detect(&bad);
                }
            }
        }
    }

    #[test]
    fn an_app_is_as_good_as_its_programs() {
        for k in [Kind::All, Kind::Partly] {
            assert_eq!(kind(&example(k)), Some(k));
        }
        let mut files = example(Kind::All);
        files.extend(example(Kind::Partly));
        assert_eq!(kind(&files), Some(Kind::Partly), "one of its files is enough");
        assert_eq!(names(&files, true), "tool");
        assert_eq!(names(&files, false), "helper");
        files[0].programs[0].blood = false;
        assert_eq!(names(&files, false), "tool and helper");
        files[1].programs[0].blood = false;
        assert_eq!(kind(&files), None);
        assert_eq!(kind(&[]), None);
    }
}
