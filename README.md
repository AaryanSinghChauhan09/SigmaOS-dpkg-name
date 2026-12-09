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

## Build & Test

```sh
cargo build && cargo test
cargo clippy -- -D warnings && cargo fmt --check
```
