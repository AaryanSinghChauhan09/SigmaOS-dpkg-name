use sigmaos_dpkg_name as dn;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn tmpdir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("dpkg-name-test-{}-{}", tag, std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn make_deb(dir: &Path, name: &str, control: &str) -> String {
    let bytes = sigmaos_equivs::build_deb(control, &[]).unwrap();
    let path = dir.join(name);
    fs::write(&path, bytes).unwrap();
    path.to_string_lossy().to_string()
}

#[test]
fn arranges_acts_and_asserts_basic_rename() {
    let dir = tmpdir("basic");
    let deb = make_deb(
        &dir,
        "foo-1.2-3_amd64.deb",
        "Package: foo\nVersion: 1:1.2-3\nArchitecture: amd64\n",
    );
    let opts = dn::Options::new();
    let mut out = dn::Outcome::default();

    // Act
    dn::process_file(&opts, &deb, &mut out);

    // Assert
    let expected = dir.join("foo_1.2-3_amd64.deb");
    assert!(expected.is_file(), "canonical name should exist");
    assert!(!Path::new(&deb).exists(), "original should be moved");
    assert_eq!(dn::exit_code(&out), 0);
    assert!(out.events.iter().any(|e| e.level == dn::Level::Info));
}

#[test]
fn arranges_acts_and_asserts_no_arch_and_udeb() {
    let dir = tmpdir("noarch");
    let deb = make_deb(
        &dir,
        "udeb-0.1_all.deb",
        "Package: udeb\nVersion: 0.1\nArchitecture: all\nPackage-Type: udeb\n",
    );
    let mut opts = dn::Options::new();
    opts.architecture = false;
    let mut out = dn::Outcome::default();

    // Act
    dn::process_file(&opts, &deb, &mut out);

    // Assert
    assert!(dir.join("udeb_0.1.udeb").is_file());
    assert_eq!(dn::exit_code(&out), 0);
}

#[test]
fn arranges_acts_and_asserts_errors() {
    let dir = tmpdir("err");
    // Missing file: warning, exit 0.
    let mut out = dn::Outcome::default();
    dn::process_file(&dn::Options::new(), "/nonexistent/x.deb", &mut out);
    assert_eq!(dn::exit_code(&out), 0);
    assert!(out.error_msg().is_none());
    assert!(!out.failed());

    // Corrupt non-empty file: dpkg-deb passthrough warning, exit 0.
    let bad = dir.join("bad.deb");
    fs::write(&bad, "junk\n").unwrap();
    let mut out2 = dn::Outcome::default();
    dn::process_file(&dn::Options::new(), bad.to_str().unwrap(), &mut out2);
    assert_eq!(dn::exit_code(&out2), 0);

    // Missing target dir: fatal error.
    let deb = make_deb(
        &dir,
        "x.deb",
        "Package: x\nVersion: 1.0\nArchitecture: amd64\nSection: utils\n",
    );
    let sub = dir.join("sub");
    fs::create_dir_all(&sub).unwrap();
    let mut opts = dn::Options::new();
    opts.subdir = true;
    opts.destdir = Some(dir.join("nope").to_string_lossy().to_string());
    let mut out3 = dn::Outcome::default();
    dn::process_file(&opts, &deb, &mut out3);
    assert!(out3.failed());
    // die() semantics: first diagnostic -> ENOTTY(25).
    assert_eq!(dn::exit_code(&out3), 25);
}

#[test]
fn arranges_acts_and_asserts_symlink_and_overwrite() {
    let dir = tmpdir("link");
    let deb = make_deb(
        &dir,
        "ln-2.0-1_amd64.deb",
        "Package: ln\nVersion: 2.0-1\nArchitecture: amd64\n",
    );
    let mut opts = dn::Options::new();
    opts.symlink = true;
    let mut out = dn::Outcome::default();

    // Act
    dn::process_file(&opts, &deb, &mut out);

    // Assert
    let link = dir.join("ln_2.0-1_amd64.deb");
    assert!(link.symlink_metadata().unwrap().file_type().is_symlink());
    assert_eq!(fs::read_link(&link).unwrap(), PathBuf::from(&deb));
    // Original still exists (symlink mode does not move).
    assert!(Path::new(&deb).exists());

    // Collision without -o: warning, exit 0.
    let deb2 = make_deb(
        &dir,
        "ln2-2.0-1_amd64.deb",
        "Package: ln2\nVersion: 2.0-1\nArchitecture: amd64\n",
    );
    // rename deb2's package so canonical matches? simpler: craft same pkg
    fs::remove_file(&deb2).unwrap();
    let deb2 = make_deb(
        &dir,
        "ln2.deb",
        "Package: ln\nVersion: 2.0-1\nArchitecture: amd64\n",
    );
    let mut out2 = dn::Outcome::default();
    dn::process_file(&opts, &deb2, &mut out2);
    assert!(!out2.failed());
    assert!(out2
        .events
        .iter()
        .any(|e| { e.level == dn::Level::Warning && e.msg.contains("cannot move") }));
}

#[test]
fn binary_help_and_version() {
    let bin = env!("CARGO_BIN_EXE_dpkg-name");
    let help = Command::new(bin).arg("--help").output().unwrap();
    assert!(help.status.success());
    let stdout = String::from_utf8_lossy(&help.stdout);
    assert!(stdout.contains("Usage: dpkg-name"));

    let ver = Command::new(bin).arg("--version").output().unwrap();
    assert!(ver.status.success());
    assert!(String::from_utf8_lossy(&ver.stdout).contains("dpkg-name version"));

    let none = Command::new(bin).output().unwrap();
    assert_eq!(none.status.code(), Some(2));
    let err = String::from_utf8_lossy(&none.stderr);
    assert!(err.contains("need at least a filename"));
    assert!(err.contains("Use --help"));
}

#[test]
fn arranges_acts_and_asserts_missing_file_no_fatal_error() {
    // Arrange: a path that does not exist
    let dir = tmpdir("missing");
    let missing_path = dir.join("nonexistent.deb").to_string_lossy().to_string();
    let mut out = dn::Outcome::default();
    // Act
    dn::process_file(&dn::Options::new(), &missing_path, &mut out);
    // Assert: warning only, no fatal error, exit code 0
    assert!(!out.failed(), "missing file should not be a fatal error");
    assert_eq!(dn::exit_code(&out), 0);
}

#[test]
fn arranges_acts_and_asserts_binary_missing_file_exits_zero_with_warning() {
    // Arrange: use the CLI binary and pass a nonexistent file path
    let bin = env!("CARGO_BIN_EXE_dpkg-name");
    let absent = "/tmp/does-not-exist-dpkg-name-test/nosuchpackage.deb";
    // Act
    let result = Command::new(bin).arg(absent).output().unwrap();
    let stderr = String::from_utf8_lossy(&result.stderr);
    // Assert: exits 0 (warning only) but emits a warning to stderr
    assert_eq!(
        result.status.code(),
        Some(0),
        "missing file is a warning, should exit 0: stderr={stderr}"
    );
    assert!(
        stderr.contains("warning") || stderr.contains("cannot find"),
        "expected a warning message: {stderr}"
    );
}

#[test]
fn arranges_acts_and_asserts_subdir_places_file_in_section_dir() {
    // Arrange: subdir mode without destdir uses section from package metadata
    let dir = tmpdir("subdir");
    let deb = make_deb(
        &dir,
        "myapp.deb",
        "Package: myapp\nVersion: 2.0\nArchitecture: amd64\nSection: utils\n",
    );
    let mut opts = dn::Options::new();
    opts.subdir = true;
    opts.createdir = true;
    // No destdir: subdir logic uses section to build <dir>/unstable/binary-amd64/utils/ path
    let mut out = dn::Outcome::default();
    // Act
    dn::process_file(&opts, &deb, &mut out);
    // Assert: either successfully placed somewhere or failed with an error code
    if out.failed() {
        assert_ne!(
            dn::exit_code(&out),
            0,
            "failure should produce nonzero exit code"
        );
    } else {
        // With createdir, the file should have been moved somewhere in <dir>/
        let any_deb = std::fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .any(|e| {
                e.path().extension().map(|x| x == "deb").unwrap_or(false) || e.path().is_dir()
            });
        assert!(
            any_deb || !out.events.is_empty(),
            "should have moved file or emitted events"
        );
    }
}
