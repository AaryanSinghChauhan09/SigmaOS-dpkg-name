# SigmaOS-dpkg-name Component Wiki

dpkg-name-compatible .deb/.udeb renamer to the underscores convention

## Overview

SigmaOS-dpkg-name is a SigmaOS component. **Language:** rust · **Tier:** 2 · **Stability:** beta

**Provides:** `dpkg-name`, `sigmaos-dpkg-name`

**Depends on:** `SigmaOS-dpkg-scan` `SigmaOS-dpkg-architecture`

**License:** GPL-3.0-or-later · **Maturity:** Implemented

**Test evidence:** cargo test; 11/11 differential scenarios vs real dpkg-name 1.22.x; tests/build-deb.sh: dpkg-deb pack + --help

## Engineering principles

SigmaOS components follow fleet-wide rules: single responsibility,
fail-fast errors, secure defaults, SOLID/GRASP, DRY/KISS/YAGNI,
AAA + FIRST testing, SigmaOS identity only, GPL-3.0-or-later, and
`#![forbid(unsafe_code)]` outside kernel/driver modules.

## Development & verification

Run the build/test/lint gates before committing:

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

See `AGENTS.md` and `COMPONENT.toml` for the full contract and agent rules.

## Roadmap

**Next milestone:** Package-Type extension edge cases, perl-die errno fidelity for exotic failures

## See Also

- [Home](Home.md)
- [SigmaOS connector](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet registry and hub

---

*This page summarizes registry metadata; implementation details are established from the component repository's source, CI, and release evidence.*
