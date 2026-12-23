//! The commit the game is built from, for the version written in every save (`BF_COMMIT`).

use std::path::Path;

fn git(args: &[&str]) -> Option<String> {
    let o = std::process::Command::new("git").args(args).output().ok()?;
    let out = String::from_utf8(o.stdout).ok()?.trim().to_owned();
    (o.status.success() && !out.is_empty()).then_some(out)
}

fn main() {
    let commit = git(&["rev-parse", "--short=9", "HEAD"]);
    if commit.is_some() {
        watch_head();
    }
    let commit = commit.unwrap_or_else(|| "unknown".to_owned());
    println!("cargo:rustc-env=BF_COMMIT={commit}");
}

/// Runs this script again when the commit changes, and not at every file touched in the package,
/// which is what cargo does when a script declares nothing. The commit is all it reads.
fn watch_head() {
    // Its own in each worktree; a checkout writes it.
    watch("HEAD");
    // On a branch, a commit writes the branch's file instead.
    let Some(branch) = git(&["symbolic-ref", "-q", "HEAD"]) else {
        return;
    };
    if !watch(&branch) {
        // The branch is only in `packed-refs`. Its next commit makes the file and leaves that one
        // as it is: the log of HEAD tells.
        watch("packed-refs");
        watch("logs/HEAD");
    }
}

/// Declares a file of the repository if it is there: cargo takes a missing one for a change, at
/// every build.
fn watch(name: &str) -> bool {
    let path = git(&["rev-parse", "--git-path", name]).filter(|p| Path::new(p).exists());
    if let Some(p) = &path {
        println!("cargo:rerun-if-changed={p}");
    }
    path.is_some()
}
