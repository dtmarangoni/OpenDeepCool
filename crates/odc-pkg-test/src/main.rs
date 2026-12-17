//! `odc-pkg-test`: the package test (Phase 11 plan, Task 5), run by `odc-e2e --only package`.
//!
//! It builds a rootless throwaway Arch root, takes a snapshot of it, builds the release
//! candidate there the AUR way and the GitHub way, as a normal build user with `makepkg -si`,
//! checks what each install leaves, and requires each uninstall to leave the root as the
//! snapshot was, apart from a short, fixed list. Along the way: namcap on the package, two
//! builds byte for byte, the Start at boot program, an administrator's changes under
//! OpenDeepCool's names, an upgrade, and signed tags.
//!
//! With `--published <tag>` it builds a published release instead, as a user builds it from
//! GitHub, or from the AUR with `--aur`, maybe as an upgrade from an earlier one
//! (`--previous <tag>`; Phase 13 plan, Task 6).
//!
//! Each check prints one line, `ok <name> <seconds> <note>` or `FAILED <name> <seconds> <why>`,
//! as the settings app's driver does, and the program ends with a failure if any check failed.
//! Nothing on the host changes: the root, and pacman's downloads for it, are under `--work`, and
//! every command that changes the root runs inside it.

mod candidate;
mod namcap;
mod root;
mod run;
mod snapshot;

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "usage: odc-pkg-test --repo <dir> --work <dir> [--keep] [--export <dir>]
                    [--published <tag> [--previous <tag> | --aur]]

  --repo <dir>        the repository, whose committed HEAD is the release candidate; with
                      --published, whose PKGBUILD names the GitHub repository
  --work <dir>        a folder for the throwaway root and its builds, emptied first
  --keep              leave the root in place afterwards, to look into it
  --export <dir>      copy the packages this run built, release 1 and the upgrade's release 2,
                      or the published releases, out of the root into <dir>: the exact packages
                      it validated
  --published <tag>   build release <tag> as published, as a user does, instead of the
                      candidate: GitHub must have the signed tag, and its main's PKGBUILD must
                      build it with the release's checksum
  --previous <tag>    with --published: first build and install the earlier release <tag> from
                      its own tagged PKGBUILD, then upgrade to the published one
  --aur               with --published, from v1.0.0: build from the AUR's repository, which must
                      hold exactly FILES.md's AUR files, each as GitHub's main has it

Run by `odc-e2e --only package`. Two internal forms run inside the root's user
namespace: --snapshot <root> <out> [--skip <path>]... and --remove <dir>.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("--snapshot") => inside_snapshot(&args[1..]),
        Some("--remove") => inside_remove(&args[1..]),
        _ => test(&args),
    }
}

/// What the command line asks for.
#[derive(Debug, PartialEq)]
struct Options {
    repo: PathBuf,
    work: PathBuf,
    keep: bool,
    export: Option<PathBuf>,
    build: run::Build,
}

/// A release tag's version, `v` and three numbers, as the workspace's version is.
fn version(tag: &str) -> Option<[u64; 3]> {
    let mut parts = tag.strip_prefix('v')?.split('.');
    let mut number = || -> Option<u64> {
        let part = parts.next()?;
        let plain = !part.is_empty()
            && part.bytes().all(|b| b.is_ascii_digit())
            && (part == "0" || !part.starts_with('0'));
        if plain { part.parse().ok() } else { None }
    };
    let version = [number()?, number()?, number()?];
    parts.next().is_none().then_some(version)
}

/// The options in `args`, `None` for `--help`, or why they're refused.
fn parse(args: &[String]) -> Result<Option<Options>, String> {
    let mut repo = None;
    let mut work = None;
    let mut keep = false;
    let mut export = None;
    let mut published: Option<String> = None;
    let mut previous: Option<String> = None;
    let mut aur = false;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let mut value = || {
            args.next()
                .cloned()
                .ok_or_else(|| format!("{arg} needs a value"))
        };
        match arg.as_str() {
            "--repo" => repo = Some(PathBuf::from(value()?)),
            "--work" => work = Some(PathBuf::from(value()?)),
            "--keep" => keep = true,
            "--export" => export = Some(PathBuf::from(value()?)),
            "--published" => published = Some(value()?),
            "--previous" => previous = Some(value()?),
            "--aur" => aur = true,
            "-h" | "--help" => return Ok(None),
            _ => return Err(format!("{arg:?} isn't an option")),
        }
    }
    let (Some(repo), Some(work)) = (repo, work) else {
        return Err("--repo and --work are needed".into());
    };
    let build = match published {
        None if previous.is_some() => return Err("--previous needs --published".into()),
        None if aur => return Err("--aur needs --published".into()),
        None => run::Build::Candidate,
        Some(tag) => {
            let wanted = "a release tag, v and three numbers, such as v0.1.0";
            let Some(this) = version(&tag) else {
                return Err(format!("--published {tag}: {wanted}"));
            };
            if let Some(earlier) = &previous {
                match version(earlier) {
                    None => return Err(format!("--previous {earlier}: {wanted}")),
                    Some(that) if that >= this => {
                        return Err(format!("--previous {earlier} isn't older than {tag}"));
                    }
                    Some(_) => {}
                }
                if aur {
                    return Err(
                        "--previous builds its tag from GitHub and --aur builds from \
                                the AUR, which has no tags: run them apart"
                            .into(),
                    );
                }
            }
            if aur && this < [1, 0, 0] {
                return Err(format!(
                    "--aur {tag}: the AUR has OpenDeepCool from v1.0.0 (Phase 13 plan)"
                ));
            }
            run::Build::Published(run::Published { tag, previous, aur })
        }
    };
    Ok(Some(Options {
        repo,
        work,
        keep,
        export,
        build,
    }))
}

fn test(args: &[String]) -> ExitCode {
    let options = match parse(args) {
        Ok(Some(options)) => options,
        Ok(None) => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        Err(why) => {
            eprintln!("odc-pkg-test: {why}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    let absolute = |path: PathBuf| -> PathBuf {
        if path.is_absolute() {
            path
        } else {
            std::env::current_dir().unwrap_or_default().join(path)
        }
    };
    if run::run(
        &absolute(options.repo),
        &absolute(options.work),
        options.keep,
        options.export.map(absolute).as_deref(),
        &options.build,
    ) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// `--snapshot <root> <out> [--skip <path>]...`, inside the user namespace.
fn inside_snapshot(args: &[String]) -> ExitCode {
    let [root, out, rest @ ..] = args else {
        eprintln!("--snapshot <root> <out> [--skip <path>]...");
        return ExitCode::from(2);
    };
    let mut skip = Vec::new();
    let mut rest = rest.iter();
    while let Some(flag) = rest.next() {
        match (flag.as_str(), rest.next()) {
            ("--skip", Some(path)) => skip.push(path.as_str()),
            _ => {
                eprintln!("--snapshot: {flag:?} isn't an option");
                return ExitCode::from(2);
            }
        }
    }
    match snapshot::take(&PathBuf::from(root), &skip) {
        Ok(snap) => match fs::write(out, snapshot::render(&snap)) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("{out}: {e}");
                ExitCode::FAILURE
            }
        },
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

/// `--remove <dir>`, inside the user namespace.
fn inside_remove(args: &[String]) -> ExitCode {
    let [dir] = args else {
        eprintln!("--remove <dir>");
        return ExitCode::from(2);
    };
    match fs::remove_dir_all(dir) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{dir}: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(args: &[&str]) -> Result<Option<Options>, String> {
        let base = ["--repo", "r", "--work", "w"];
        let all: Vec<String> = base.iter().chain(args).map(|a| a.to_string()).collect();
        parse(&all)
    }

    fn build(args: &[&str]) -> run::Build {
        parsed(args).expect("accepted").expect("not --help").build
    }

    #[test]
    fn the_candidate_and_each_published_form_are_accepted() {
        assert_eq!(build(&[]), run::Build::Candidate);
        let published = |tag: &str, previous: Option<&str>, aur: bool| {
            run::Build::Published(run::Published {
                tag: tag.into(),
                previous: previous.map(Into::into),
                aur,
            })
        };
        assert_eq!(
            build(&["--published", "v0.1.0"]),
            published("v0.1.0", None, false)
        );
        assert_eq!(
            build(&["--published", "v0.9.0", "--previous", "v0.1.12"]),
            published("v0.9.0", Some("v0.1.12"), false)
        );
        assert_eq!(
            build(&["--published", "v1.0.0", "--aur", "--export", "x"]),
            published("v1.0.0", None, true)
        );
        assert_eq!(parsed(&["--help"]), Ok(None));
    }

    #[test]
    fn each_wrong_command_line_is_refused() {
        let cases: [(&[&str], &str); 13] = [
            (&["--previous", "v0.1.0"], "--previous needs --published"),
            (&["--aur"], "--aur needs --published"),
            (&["--published"], "--published needs a value"),
            (&["--published", "0.1.0"], "a release tag"),
            (&["--published", "v0.1"], "a release tag"),
            (&["--published", "v0.1.0.1"], "a release tag"),
            (&["--published", "v0.01.0"], "a release tag"),
            (&["--published", "v0.1.0-rc1"], "a release tag"),
            (
                &["--published", "v0.9.0", "--previous", "v0.9.0"],
                "isn't older than v0.9.0",
            ),
            (
                &["--published", "v0.9.0", "--previous", "v0.10.0"],
                "isn't older than v0.9.0",
            ),
            (
                &["--published", "v0.9.0", "--previous", "0.1.0"],
                "a release tag",
            ),
            (&["--published", "v0.9.0", "--aur"], "from v1.0.0"),
            (
                &["--published", "v1.0.1", "--previous", "v1.0.0", "--aur"],
                "run them apart",
            ),
        ];
        for (args, why) in cases {
            let refused = parsed(args);
            assert!(
                refused.as_ref().is_err_and(|e| e.contains(why)),
                "{args:?}: {refused:?}"
            );
        }
        assert!(parse(&["--repo".into(), "r".into()]).is_err_and(|e| e.contains("are needed")));
        assert!(parsed(&["--release"]).is_err_and(|e| e.contains("isn't an option")));
    }
}
