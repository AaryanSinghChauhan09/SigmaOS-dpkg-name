//! dpkg-name CLI — drop-in compatible with the reference tool.

use sigmaos_dpkg_name as dn;
use std::process::ExitCode;

const HINT: &str = "Use --help for program usage information.";

fn usage_error(msg: &str) -> i32 {
    eprintln!("{}: error: {msg}", dn::PROG);
    eprintln!();
    eprintln!("{HINT}");
    2
}

fn usage() -> &'static str {
    "Usage: dpkg-name [<option>…] <file>…

Options:
  -a, --no-architecture    no architecture part in filename.
  -o, --overwrite          overwrite if file exists.
  -k, --symlink            don't create a new file, but a symlink.
  -s, --subdir [dir]       move file into subdirectory (use with care).
  -c, --create-dir         create target directory if not there (use with care).
  -?, --help               show this help message.
  -v, --version            show the version.

file.deb changes to <package>_<version>_<architecture>.<package_type>
according to the 'underscores convention'.
"
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut opts = dn::Options::new();
    let mut files: Vec<String> = Vec::new();
    let mut i = 0;
    let mut end_opts = false;

    while i < args.len() {
        let a = args[i].as_str();
        if end_opts {
            files.push(a.to_string());
        } else {
            // The reference parser uses prefix regexes in this order:
            // -?, -v, -c, -s, -o, -k, -a, then exact "--", then any
            // other dash-token is an unknown option. Long options
            // match exactly (no `--opt=value` form).
            if a == "-?" || a == "--help" || a.starts_with("-?") {
                print!("{}", usage());
                return ExitCode::SUCCESS;
            } else if a == "-v" || a == "--version" || (a.starts_with("-v") && !a.starts_with("--"))
            {
                println!("Debian dpkg-name version 1.22.0.");
                return ExitCode::SUCCESS;
            } else if a == "-c"
                || a == "--create-dir"
                || (a.starts_with("-c") && !a.starts_with("--"))
            {
                opts.createdir = true;
            } else if a == "-s" || a == "--subdir" || (a.starts_with("-s") && !a.starts_with("--"))
            {
                opts.subdir = true;
                // Optional dir operand: consumed only when the next
                // argument is an existing directory.
                if let Some(next) = args.get(i + 1) {
                    if std::path::Path::new(next).is_dir() {
                        opts.destdir = Some(next.clone());
                        i += 1;
                    }
                }
            } else if a == "-o"
                || a == "--overwrite"
                || (a.starts_with("-o") && !a.starts_with("--"))
            {
                opts.overwrite = true;
            } else if a == "-k" || a == "--symlink" || (a.starts_with("-k") && !a.starts_with("--"))
            {
                opts.symlink = true;
            } else if a == "-a"
                || a == "--no-architecture"
                || (a.starts_with("-a") && !a.starts_with("--"))
            {
                opts.architecture = false;
            } else if a == "--" {
                end_opts = true;
            } else if a.starts_with('-') {
                return ExitCode::from(usage_error(&format!("unknown option '{a}'")) as u8);
            } else {
                files.push(a.to_string());
            }
        }
        i += 1;
    }

    if files.is_empty() {
        return ExitCode::from(usage_error("need at least a filename") as u8);
    }

    let mut out = dn::Outcome::default();
    for f in &files {
        dn::process_file(&opts, f, &mut out);
        if out.failed() {
            break;
        }
    }
    dn::print_outcome(&out);
    ExitCode::from(dn::exit_code(&out) as u8)
}
