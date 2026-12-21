# SigmaOS-dpkg-name — Status, Connections & AI Agent Development Rules

> **Last Inspected:** 2026-12-08 | **Component ID:** `sigmaos-dpkg-name` | **License:** `GPL-3.0-or-later`

## 1. Current Working Status

- **Description:** dpkg-name-compatible .deb/.udeb renamer to the underscores convention
- **Working State:** **Implemented & Tested**
- **Component Metadata:** Name `SigmaOS-dpkg-name` · Version `0.1.0` · Kind `component` · Category `unclassified`
- **Declared Maturity:** `Implemented` | **Active Registry (`COMPONENTS-ACTIVE.toml`):** No
- **Test Evidence:** cargo test; 11/11 differential scenarios vs real dpkg-name 1.22.x
- **Next Milestone:** Package-Type extension edge cases, perl-die errno fidelity for exotic failures
- **Primary Language & Build:** `Rust` (`Cargo.toml`)
- **Codebase Footprint:** 4 source file(s), 552 non-empty LOC, 1 dedicated test file(s), Unit/Inline Tests: Yes
- **Rust Safety Guard:** Yes (`#![forbid(unsafe_code)]` present)
- **Cargo Crates:** `sigmaos-dpkg-architecture`, `sigmaos-dpkg-scan`
- **CI Workflows:** None found in `.github/workflows/`
- **Git State:** Branch `main` · Remote `https://github.com/AaryanSinghChauhan09/SigmaOS-dpkg-name.git` · Last Commit: `1facab5 (2026-12-09) docs: refresh AI-AGENT-STATUS.md (generated status, connections, agent rules)` · Dirty Paths: 0

## 2. Connection Status (SigmaOS Fleet Interconnectivity)

- **Provides:** `dpkg-name`, `sigmaos-dpkg-name`
- **Consolidation / Suite Status:** Standalone (not part of a consolidated suite in `CONSOLIDATION.toml`)
- **Fleet Control Plane (`SigmaOS`):** `tools-sigmaos.sh` Present · `AGENTS.md` Present · `COMPONENTS.toml` Not Registered
- **GitHub Wiki Staging (`wiki/`):** Missing
- **Reverse Dependents (0):** None
- **Declared Dependencies (2, 1 unresolved):**
- `SigmaOS-dpkg-scan` -> **UNRESOLVED** (no matching sibling repo `sigmaos-dpkg-scan` found in `sigmaos-work/`)
- `SigmaOS-dpkg-architecture` -> Resolved to sibling `SigmaOS-dpkg-architecture` (Maturity: `Implemented`, LOC: 4895)

## 3. AI Agent Rules for Future Development

### 3.1 Core SigmaOS Engineering Rules (Mandatory)

- **No Demo & No Stub:** Every scaffold or placeholder must be upgraded to real, tested, production-ready code. Never leave `todo!()`, `unimplemented!()`, or dummy outputs.
- **SigmaOS Identity Only:** Shipped code, comments, UI strings, and docs must carry SigmaOS identity only — never reference upstream/external project names in shipped code or UI.
- **Verification Gate:** Before marking any change done:
  - Enforce `#![forbid(unsafe_code)]` in crate root (`src/lib.rs` / `src/main.rs`).
  - Run `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo build`, and `cargo test`.
- **Testing Standard (AAA + FIRST):** Write Fast, Isolated, Repeatable, Self-Validating, Timely tests using Arrange-Act-Assert, including deterministic failure-path tests.
- **Security & Git Hygiene:** Single `main` branch (feature branches only for tested work, merged after tests pass). Never commit secrets/keys/tokens; use env vars or SigmaOS secret manager. Maintain `GPL-3.0-or-later` licensing and SOLID/DRY/KISS/YAGNI principles.
- **Registry Sync:** Keep `COMPONENT.toml` truthful and run `make verify` in `SigmaOS` when changing `[contract]` `provides` or `depends_on`.

### 3.2 Domain-Specific Rules (Developer Tools, CLI, VCS, Testing & Documentation)

Architectural and reliability patterns inspired by mature open-source components in this domain:

- **Comparable Open-Source Inspirations:** ripgrep & fd (parallel traversal & zero-alloc streaming); git & Jujutsu (content-addressed history & clean CLI UX); cargo-nextest & git-cliff (structured test/changelog automation).

- Provide fast startup, deterministic exit codes, and both human-readable and `--json` machine-readable output.
- Stream large files/directories incrementally without loading unbounded buffers into RAM.
- Follow Unix composability: read stdin/write stdout cleanly, errors to stderr, no unexpected side effects.
- Test CLI flag parsing, invalid arguments, and non-zero exit codes using AAA unit/integration tests.

## 4. Future Development Plan (Open-Source Inspired Roadmap)

### 4.1 Immediate Actions (Stabilize & Verify)

- [ ] Resolve or implement the 1 unresolved `depends_on` sibling reference(s) and verify via `./tools-sigmaos.sh check`.
- [ ] Add `.github/workflows/` CI validation workflow.
- [ ] Generate clean component documentation in `wiki/` and sync to the SigmaOS GitHub Wiki.
- [ ] Deliver declared next milestone: Package-Type extension edge cases, perl-die errno fidelity for exotic failures.

### 4.2 Architecture & Feature Roadmap (Developer Tools, CLI, VCS, Testing & Documentation)

1. Standardize `--json` + human CLI output, deterministic exit codes, and streaming zero-alloc I/O (ripgrep/git-cliff pattern).
2. Add comprehensive CLI integration tests covering invalid flags, stdin/stdout pipes, and non-zero failure paths.
3. Publish shell completions, manpages, and clean `wiki/` documentation.

## Debian-track readiness (agent guide)

This component ships as a `sigmaos-*` `.deb` in the `trixie-sigmaos` apt
overlay: `scripts/build-deb.sh` builds it, `tests/build-deb.sh` verifies
control fields/payload, and the `deb-lintian` CI job gates on lintian
errors. Open release gates before it is "ready to use" on installed
systems:

1. **Signed publish** — the `.deb` must be ingested into the
   `trixie-sigmaos` reprepro suite by `SigmaOS-pkgs-deb`
   (`publish-deb.sh`) with a maintainer-held GPG signing key
   (`SIGMAOS_DEB_SIGN_KEY` from CI secrets, never committed).
2. **Repo hosting** — the suite must be served over HTTPS and referenced
   via `SIGMAOS_DEB_REPO_URL` when building the Debian live image.
3. **Installed-system verification** — `apt install sigmaos-*` on a
   clean trixie system; `piuparts` install/upgrade and `autopkgtest`
   smoke (`--help`, exit codes) are still TODO in CI.
4. **Parity upkeep** — keep differential tests vs the reference tool
   current as Debian point releases land; bump `COMPONENT.toml`
   `next_milestone` when a gate flips.


<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Next milestone:** Package-Type extension edge cases, perl-die errno fidelity for exotic failures
- **Test evidence:** cargo test; 11/11 differential scenarios vs real dpkg-name 1.22.x; tests/build-deb.sh: dpkg-deb pack + --help
- Declared next milestone: Package-Type extension edge cases, perl-die errno fidelity for exotic failures
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
