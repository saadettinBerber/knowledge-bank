use std::{path::Path, process::Command};

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    let commit = checkout_commit().unwrap_or_default();
    println!("cargo::rustc-env=KB_BUILD_COMMIT={commit}");
}

fn checkout_commit() -> Option<String> {
    // A source archive may sit inside an unrelated repository.
    if !Path::new("../../.git").exists() {
        return None;
    }
    watch_ref("HEAD");
    if let Some(branch) = git(&["symbolic-ref", "-q", "HEAD"]) {
        watch_ref(&branch);
    }
    git(&["rev-parse", "--verify", "HEAD"])
        .filter(|sha| sha.len() == 40 && sha.bytes().all(|b| b.is_ascii_hexdigit()))
}

fn watch_ref(name: &str) {
    if let Some(path) = git(&["rev-parse", "--git-path", name]) {
        println!("cargo::rerun-if-changed={path}");
    }
}

fn git(args: &[&str]) -> Option<String> {
    let output = Command::new("git").args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    Some(String::from_utf8(output.stdout).ok()?.trim().to_owned())
}
