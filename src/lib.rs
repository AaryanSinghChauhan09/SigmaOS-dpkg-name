#![forbid(unsafe_code)]
//! dpkg-name library — renames .deb/.udeb files to the
//! `<package>_<version>_<architecture>.<package_type>` underscores
//! convention, mirroring the reference implementation's semantics:
//! control fields via the .deb `control.tar` member, epoch-stripped
//! versions, `Package-Type` extension, `-s/--subdir` pool layout,
//! `-k` symlink mode, `-o` overwrite, `-c` create-dir, and the
//! info/warning/error diagnostic taxonomy.

use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

use sigmaos_dpkg_architecture::native_arch;
use sigmaos_dpkg_scan::{deb_control, get_field};

/// Program name used in diagnostics.
pub const PROG: &str = "dpkg-name";

/// Options mirroring the reference tool's `%options` hash.
#[derive(Debug, Default, Clone)]
pub struct Options {
    pub subdir: bool,
    pub destdir: Option<String>,
    pub createdir: bool,
    pub overwrite: bool,
    pub symlink: bool,
    pub architecture: bool,
}

impl Options {
    pub fn new() -> Self {
        Self {
            architecture: true,
            ..Self::default()
        }
    }
}

/// Diagnostic severity, in the reference tool's taxonomy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Info,
    Warning,
    Error,
}

/// One diagnostic line (without the `dpkg-name: <level>:` prefix).
#[derive(Debug)]
pub struct Event {
    pub level: Level,
    pub msg: String,
}

/// Accumulated diagnostics in execution order.
#[derive(Debug, Default)]
pub struct Outcome {
    pub events: Vec<Event>,
}

impl Outcome {
    fn push(&mut self, level: Level, msg: String) {
        // error() is fatal in the reference: later diagnostics in the
        // same invocation are never emitted.
        if self.first_error().is_some() {
            return;
        }
        self.events.push(Event { level, msg });
    }
    pub fn info(&mut self, msg: String) {
        self.push(Level::Info, msg);
    }
    pub fn warning(&mut self, msg: String) {
        self.push(Level::Warning, msg);
    }
    pub fn error(&mut self, msg: String) {
        self.push(Level::Error, msg);
    }
    pub fn error_msg(&self) -> Option<&str> {
        self.events
            .iter()
            .find(|e| e.level == Level::Error)
            .map(|e| e.msg.as_str())
    }
    /// The first error, used by the fatal check.
    fn first_error(&self) -> Option<&Event> {
        self.events.iter().find(|e| e.level == Level::Error)
    }
    pub fn failed(&self) -> bool {
        self.first_error().is_some()
    }
}

/// Debian pool sections that keep the `<section>/binary-<arch>` layout;
/// every other section goes under `unstable/binary-<arch>/<section>`.
const FLAT_SECTIONS: [&str; 3] = ["no-section", "contrib", "non-free"];

/// `dpkg-deb: error:` passthrough line.
fn dpkg_deb_error(msg: &str) {
    eprintln!("dpkg-deb: error: {msg}");
}

/// Parse the .deb control fields. Returns None after emitting the
/// same diagnostics `dpkg-deb -f` would produce on a corrupt archive.
fn get_fields(filename: &str) -> Option<sigmaos_dpkg_scan::Deb822> {
    let mut head = [0u8; 8];
    let n = fs::File::open(filename)
        .and_then(|mut f| std::io::Read::read(&mut f, &mut head))
        .unwrap_or(0);
    if n == 0 {
        dpkg_deb_error(&format!(
            "unexpected end of file in archive magic version number in {filename}"
        ));
        return None;
    }
    if head[..n.min(8)] != b"!<arch>\n"[..n.min(8)] || n < 8 {
        dpkg_deb_error(&format!("'{filename}' is not a Debian format archive"));
        return None;
    }
    match deb_control(Path::new(filename)) {
        Ok(f) => Some(f),
        Err(e) => {
            dpkg_deb_error(&format!("{e}"));
            None
        }
    }
}

/// `-f` test: must be a plain file (symlinks to files count).
fn file_exists(filename: &str) -> bool {
    fs::metadata(filename).map(|m| m.is_file()).unwrap_or(false)
}

/// Same device + inode check (`filesame` in the reference).
fn files_same(a: &Path, b: &Path) -> bool {
    match (fs::metadata(a), fs::metadata(b)) {
        (Ok(x), Ok(y)) => x.dev() == y.dev() && x.ino() == y.ino(),
        _ => false,
    }
}

/// Field lookup helper over the parsed control stanza.
fn field<'a>(f: &'a sigmaos_dpkg_scan::Deb822, key: &str) -> Option<&'a str> {
    get_field(f, key).map(|s| s.trim())
}

/// `Dpkg::Version->as_string(omit_epoch => 1)`: strip a leading
/// `<digits>:` epoch.
fn omit_epoch(version: &str) -> String {
    if let Some(colon) = version.find(':') {
        let (epoch, rest) = version.split_at(colon);
        if !epoch.is_empty() && epoch.bytes().all(|b| b.is_ascii_digit()) {
            return rest[1..].to_string();
        }
    }
    version.to_string()
}

/// `mv --` equivalent: rename, falling back to copy+unlink across
/// filesystems like real mv(1).
fn move_file_fs(src: &str, dst: &Path) -> std::io::Result<()> {
    match fs::rename(src, dst) {
        Ok(()) => Ok(()),
        Err(e) if e.raw_os_error() == Some(18) => {
            // EXDEV: cross-device — copy then remove.
            fs::copy(src, dst)?;
            fs::remove_file(src)
        }
        Err(e) => Err(e),
    }
}

/// Process one file operand; mirrors `move()` in the reference.
pub fn process_file(opts: &Options, filename: &str, out: &mut Outcome) {
    if out.failed() {
        return;
    }
    if !file_exists(filename) {
        out.warning(format!("cannot find '{filename}'"));
        return;
    }
    let Some(fields) = get_fields(filename) else {
        out.warning(format!(
            "no Package field found in '{filename}', skipping package"
        ));
        return;
    };
    let Some(pkg) = field(&fields, "Package").map(|s| s.to_string()) else {
        out.warning(format!(
            "no Package field found in '{filename}', skipping package"
        ));
        return;
    };

    // Architecture: missing → host arch + warning (only with -a on).
    let arch = match field(&fields, "Architecture") {
        Some(a) => a.to_string(),
        None if opts.architecture => match native_arch() {
            Ok(a) => {
                out.warning(format!("assuming architecture '{a}' for '{filename}'"));
                a
            }
            Err(_) => {
                out.error(format!(
                    "cannot determine host architecture for '{filename}'"
                ));
                return;
            }
        },
        None => String::new(),
    };

    // Canonical name.
    let version = omit_epoch(field(&fields, "Version").unwrap_or(""));
    let pkg_type = field(&fields, "Package-Type").unwrap_or("deb").to_string();
    let tname = if opts.architecture {
        format!("{pkg}_{version}_{arch}.{pkg_type}")
    } else {
        format!("{pkg}_{version}.{pkg_type}")
    };
    let name = tname.split_whitespace().collect::<String>();
    if tname != name {
        out.warning(format!("bad package control information for '{filename}'"));
    }

    // Target directory.
    let dir = if let Some(d) = &opts.destdir {
        d.clone()
    } else {
        let mut dir = Path::new(filename)
            .parent()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| ".".to_string());
        if dir.is_empty() {
            dir = ".".to_string();
        }
        if opts.subdir {
            let section = match field(&fields, "Section") {
                Some(s) if !s.is_empty() => s.to_string(),
                _ => {
                    out.warning(format!("assuming section 'no-section' for '{filename}'"));
                    "no-section".to_string()
                }
            };
            if !FLAT_SECTIONS.contains(&section.as_str()) {
                dir = format!("unstable/binary-{arch}/{section}");
            } else {
                dir = format!("{section}/binary-{arch}");
            }
        }
        dir
    };

    if !Path::new(&dir).is_dir() {
        if opts.createdir {
            match fs::create_dir_all(&dir) {
                Ok(()) => out.info(format!("created directory '{dir}'")),
                Err(_) => {
                    out.error(format!("cannot create directory '{dir}'"));
                    return;
                }
            }
        } else {
            out.error(format!(
                "no such directory '{dir}', try --create-dir (-c) option"
            ));
            return;
        }
    }

    let newname = format!("{dir}/{name}");
    let newpath = Path::new(&newname);

    if files_same(Path::new(filename), newpath) {
        out.warning(format!("skipping '{filename}'"));
        return;
    }
    if newpath.is_file() && !opts.overwrite {
        out.warning(format!("cannot move '{filename}' to existing file"));
        return;
    }

    let result = if opts.symlink {
        std::os::unix::fs::symlink(filename, newpath)
    } else {
        move_file_fs(filename, newpath)
    };
    match result {
        Ok(()) => {
            let base = Path::new(filename)
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| filename.to_string());
            out.info(format!("moved '{base}' to '{newname}'"));
        }
        Err(_) => {
            out.error("mkdir can be used to create directory".to_string());
        }
    }
}

/// Render diagnostics in execution order: infos to stdout,
/// warnings/errors to stderr — matching the reference tool's streams.
pub fn print_outcome(out: &Outcome) {
    for e in &out.events {
        match e.level {
            Level::Info => println!("{PROG}: info: {}", e.msg),
            Level::Warning => eprintln!("{PROG}: warning: {}", e.msg),
            Level::Error => eprintln!("{PROG}: error: {}", e.msg),
        }
    }
}

/// Exit status. The reference tool's `error()` is a perl `die`, so the
/// exit status is whatever `$!`/`$?` the last syscall left behind:
/// 25 (ENOTTY) when the error is the process's first diagnostic —
/// `report()`'s terminal ioctl is what sets it — and 2 (ENOENT from
/// the failed `-d` check) when an earlier diagnostic already ran.
pub fn exit_code(out: &Outcome) -> i32 {
    if !out.failed() {
        return 0;
    }
    let prior = out
        .events
        .iter()
        .filter(|e| e.level != Level::Error)
        .count();
    if prior == 0 {
        25
    } else {
        2
    }
}
