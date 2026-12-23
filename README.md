# SigmaOS-dpkg-name

`dpkg-name`-compatible tool that renames `.deb`/`.udeb` files to the
Debian underscores convention `<package>_<version>_<architecture>.<type>`,
reading `Package`/`Version`/`Architecture`/`Section`/`Package-Type`
control fields directly from the `.deb` archive.

## Usage

```
dpkg-name [<option>…] <file>…
  -a, --no-architecture    no architecture part in filename
  -o, --overwrite          overwrite if file exists
  -k, --symlink            create a symlink instead of moving
  -s, --subdir [dir]       move file into subdirectory
  -c, --create-dir         create target directory if missing
  -?, --help               show this help message
  -v, --version            show the version
```

## Fidelity

Differential-verified against the reference `dpkg-name` (dpkg 1.22.x):
identical diagnostics, exit codes (including the perl-`die` errno
quirk), subdir pool layout, symlink/overwrite/create-dir behavior,
and corrupt-archive passthrough messages.

## Packaging

`scripts/build-deb.sh` builds the binary with cargo and packs it as
`sigmaos-dpkg-name_<ver>_<arch>.deb` via `dpkg-deb` for the SigmaOS
Debian overlay (`SigmaOS-pkgs-deb`, suite `trixie-sigmaos`). The
binary installs as `/usr/bin/sigmaos-dpkg-name` — deliberately **not**
`/usr/bin/dpkg-name` — so it cannot collide with `dpkg-dev`. Depends:
`libc6` (control parsing and arch detection are in-process via
`sigmaos-dpkg-scan`/`sigmaos-dpkg-architecture`). `tests/build-deb.sh`
verifies the package. Flags: `--debug`, `--output=DIR`,
`--version=VER` (default `0.1.0-1` from `Cargo.toml`).

## Build & Test

```sh
cargo build && cargo test
cargo clippy -- -D warnings && cargo fmt --check
```

## What's next

- Declared next milestone: Package-Type extension edge cases, perl-die errno fidelity for exotic failures
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers
- [SigmaOS-dpkg-scan](https://github.com/AaryanSinghChauhan09/SigmaOS-dpkg-scan) — .deb control extraction and deb822 parsing; delegates Packages/Sources index generation to dpkg-scanpackages/dpkg-scansources
- [SigmaOS-dpkg-architecture](https://github.com/AaryanSinghChauhan09/SigmaOS-dpkg-architecture) — Resolves build, host, and target architecture names, GNU tuples, and multiarch paths
