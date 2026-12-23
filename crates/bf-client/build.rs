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
    let path = |name: &str| git(&["rev-parse", "--git-path", name]);
    let watch = |p: String| println!("cargo:rerun-if-changed={p}");
    // Its own in each worktree; a checkout writes it.
    path("HEAD").into_iter().for_each(watch);
    // So is its log, which every commit, merge, reset and checkout of this worktree adds to. Not
    // `packed-refs`: it belongs to all the worktrees, and a branch deleted in any of them would
    // build the client again in every other.
    if let Some(log) = path("logs/HEAD").filter(|p| Path::new(p).exists()) {
        watch(log);
    } else if let Some(branch) = git(&["symbolic-ref", "-q", "HEAD"]) {
        // A repository that keeps no log: the file of the branch, which a commit writes. Where it
        // is missing, the branch being packed, cargo runs this at every build, and is never wrong.
        path(&branch).into_iter().for_each(watch);
    }
}
