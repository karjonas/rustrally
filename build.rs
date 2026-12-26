//! Tells the program from which commit it is built, see `rustrally::COMMIT`.

use std::path::Path;
use std::process::Command;

/// `None` without Git, such as in an archive of the source.
fn git(arguments: &[&str]) -> Option<String> {
    let output = Command::new("git").args(arguments).output().ok().filter(|output| output.status.success())?;
    Some(String::from_utf8(output.stdout).ok()?.trim().to_string())
}

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    // It changes with every commit and every switch to another branch.
    if let Some(log) = git(&["rev-parse", "--git-path", "logs/HEAD"]).filter(|log| Path::new(log).exists()) {
        println!("cargo::rerun-if-changed={log}");
    }
    println!("cargo::rustc-env=RUSTRALLY_COMMIT={}", git(&["rev-parse", "--short", "HEAD"]).unwrap_or_default());
}
