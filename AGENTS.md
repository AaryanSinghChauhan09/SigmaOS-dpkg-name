# AGENTS.md — SigmaOS-dpkg-name

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Rules

- No unsafe code (`#![forbid(unsafe_code)]`).
- No hardcoded secrets — env vars or secret manager only.
- GPL-3.0-or-later. SigmaOS identity only; no upstream project references.
- Single `main` branch; feature branches only for work needing tests.
- Tests follow AAA pattern.
- Component manifest: `COMPONENT.toml`. Interconnect: `tools-sigmaos.sh`.
- NO DEMO & NO STUB — real working code only.

## Component notes

- `dpkg-name`-compatible renamer: `<pkg>_<version-no-epoch>_<arch>.<type>`
  underscores convention; control fields read from `.deb` `control.tar`
  via `sigmaos-dpkg-scan`; host arch via `sigmaos-dpkg-architecture`.
- Options: `-a/--no-architecture`, `-o/--overwrite`, `-k/--symlink`,
  `-s/--subdir [dir]`, `-c/--create-dir`, `-?/--help`, `-v/--version`.
  Short options are prefix matches (`-cv` = `-c`); long options exact.
- Diagnostics: `info:`/`warning:`/`error:` levels; error is fatal.
- Exit codes replicate perl `die` semantics: 25 (ENOTTY) when the error
  is the process's first diagnostic, 2 (ENOENT) when a prior `-d` stat
  left `$!` set — verified against real dpkg-name 1.22.x.
- Subdir layout: Section missing→`no-section`+warning; flat sections
  (no-section/contrib/non-free)→`<sec>/binary-<arch>`; else
  `unstable/binary-<arch>/<sec>`.
- Differential-verified: 11/11 scenario sequences identical vs real
  dpkg-name (stdout, stderr, rc, filesystem state).

## Repository Skill

- Read `.agents/skills/sigmaos-dpkg-name-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
- Also load `~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md` (universal rules for all SigmaOS repos).
- Also load `~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md` (domain-specific rules).
- Also load `.agents/skills/sigmaos-debian-mint-parity/SKILL.md`, `.agents/skills/sigmaos-testing-and-verification/SKILL.md`, and `.agents/skills/sigmaos-docs-wiki-and-security/SKILL.md`.
