# SigmaOS-dpkg-name Wiki

Welcome to the SigmaOS-dpkg-name documentation.

dpkg-name-compatible .deb/.udeb renamer to the underscores convention.

## Pages

- [dpkg-name_Wiki](dpkg-name_Wiki.md)

## Quick links

- [README](../README.md) — quick-start and usage
- [COMPONENT.toml](../COMPONENT.toml) — SigmaOS component metadata
- [STATUS.md](../STATUS.md) — component status and agent notes

## Debian-track readiness

Ships as a `sigmaos-*` `.deb` in the `trixie-sigmaos` apt overlay
(`scripts/build-deb.sh`, `deb-lintian` CI gate). Open release gates —
signed publish via `SigmaOS-pkgs-deb`, HTTPS hosting via
`SIGMAOS_DEB_REPO_URL`, installed-system `apt install` +
piuparts/autopkgtest verification — are tracked in `STATUS.md`
"Debian-track readiness". Fleet release checklist: SigmaOS-meta
`STATUS.md` "Debian-edition readiness".

## Verification

Differential-verified: 11/11 scenario sequences identical vs real dpkg-name (stdout, stderr, rc, filesystem state).
