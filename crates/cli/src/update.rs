//! A best-effort notice for builds installed from a knowledge-bank checkout.
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

const COMMIT: &str = env!("KB_BUILD_COMMIT");
const INTERVAL: Duration = Duration::from_secs(3600);
const COMPARE: &str = "https://api.github.com/repos/saadettinBerber/knowledge-bank/compare";

pub(super) fn notify() {
    if COMMIT.is_empty() || env::var_os("KB_NO_UPDATE_CHECK").is_some_and(|value| value == "1") {
        return;
    }
    if let Some(dir) = cache_dir()
        && update_available(&dir)
    {
        eprintln!(
            "kb: update available on main. In the knowledge-bank checkout, run `git pull --ff-only && cargo install --path crates/cli --locked --force`."
        );
    }
}

fn cache_dir() -> Option<PathBuf> {
    env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache")))
        .map(|root| root.join("knowledge-bank"))
}

fn update_available(dir: &Path) -> bool {
    let cache = dir.join(format!("update-{COMMIT}"));
    if let Ok(modified) = cache.metadata().and_then(|meta| meta.modified())
        && modified.elapsed().is_ok_and(|age| age < INTERVAL)
        && let Ok(status) = fs::read_to_string(&cache)
    {
        return status == "ahead";
    }
    if fs::create_dir_all(dir).is_err() {
        return false;
    }
    // Cache unsuccessful checks too, so an offline machine does not wait on every command.
    let ahead = main_is_ahead();
    let status = if ahead { "ahead" } else { "no-notice" };
    fs::write(cache, status).is_ok() && ahead
}

fn main_is_ahead() -> bool {
    // GitHub only includes the file diffs on page one. We only need the comparison status.
    let url = format!("{COMPARE}/{COMMIT}...main?per_page=1&page=2");
    let Ok(output) = Command::new("curl")
        .args(["-q", "--fail", "--silent", "--max-time", "2", &url])
        .output()
    else {
        return false;
    };
    output.status.success()
        && serde_json::from_slice::<serde_json::Value>(&output.stdout)
            .is_ok_and(|comparison| comparison["status"] == "ahead")
}
