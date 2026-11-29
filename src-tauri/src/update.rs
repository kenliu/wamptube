//! "Check for updates…": compares the commit this app was built from with the
//! commit of the repo's rolling `latest` GitHub release (build.yml), and opens
//! that release's page in the browser. Nothing is downloaded or installed here.
//!
//! CI stamps `WAMPTUBE_COMMIT` (full SHA) and `WAMPTUBE_REPO` (`owner/name`)
//! into the build, so a fork's builds check the fork's releases. A local build
//! has no commit and only reports what the latest release is.

use std::time::Duration;

use serde::Serialize;

const BUILD_COMMIT: Option<&str> = option_env!("WAMPTUBE_COMMIT");
const REPO: &str = match option_env!("WAMPTUBE_REPO") {
    Some(r) => r,
    None => "kenliu/wamptube",
};

/// Returned to the front end. Keys are snake_case.
#[derive(Debug, Clone, Serialize)]
pub struct UpdateInfo {
    /// Commit this app was built from; None for a local build.
    pub current: Option<String>,
    /// Commit of the `latest` release.
    pub latest: String,
    /// The release is a different commit from this build (CI only builds main,
    /// so a different commit is a newer one).
    pub newer: bool,
}

pub fn release_page() -> String {
    format!("https://github.com/{REPO}/releases/tag/latest")
}

fn is_newer(current: Option<&str>, latest: &str) -> bool {
    current.is_some_and(|c| !c.eq_ignore_ascii_case(latest))
}

/// One request to the GitHub API.
pub async fn check() -> Result<UpdateInfo, String> {
    let url = format!("https://api.github.com/repos/{REPO}/releases/tags/latest");
    let resp = reqwest::Client::new()
        .get(&url)
        .header("User-Agent", "wamptube") // GitHub rejects requests without one
        .header("Accept", "application/vnd.github+json")
        .timeout(Duration::from_secs(10))
        .send()
        .await
        .map_err(|e| format!("update check failed: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("update check failed: GitHub answered {} for {REPO}", resp.status()));
    }
    let body = resp.bytes().await.map_err(|e| format!("update check failed: {e}"))?;
    let v: serde_json::Value = serde_json::from_slice(&body).map_err(|e| format!("update check failed: {e}"))?;
    let latest = v["target_commitish"]
        .as_str()
        .filter(|s| s.len() == 40 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or("update check failed: the latest release names no commit")?
        .to_string();
    let newer = is_newer(BUILD_COMMIT, &latest);
    eprintln!("[update] build {} | latest {latest} | newer {newer}", BUILD_COMMIT.unwrap_or("local"));
    Ok(UpdateInfo { current: BUILD_COMMIT.map(String::from), latest, newer })
}

/// Open the release page in the default browser. The URL is fixed at build
/// time; nothing from the webview reaches the command line.
pub fn open_release_page() -> Result<(), String> {
    let url = release_page();
    #[cfg(target_os = "macos")]
    let mut cmd = std::process::Command::new("open");
    #[cfg(windows)]
    let mut cmd = {
        use std::os::windows::process::CommandExt;
        let mut c = std::process::Command::new("rundll32");
        c.arg("url.dll,FileProtocolHandler").creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        c
    };
    #[cfg(not(any(target_os = "macos", windows)))]
    let mut cmd = std::process::Command::new("xdg-open");
    cmd.arg(&url).spawn().map(|_| ()).map_err(|e| format!("could not open {url}: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newer_only_for_a_different_commit_of_a_ci_build() {
        let a = "770c18ac8a145904d53a7534e7cc51414f7a8f6c";
        let b = "3dde8da0000000000000000000000000000000aa";
        assert!(!is_newer(Some(a), a));
        assert!(!is_newer(Some(&a.to_uppercase()), a));
        assert!(is_newer(Some(b), a));
        assert!(!is_newer(None, a)); // local build: can't tell
    }

    /// Live: `cargo test live_update_check -- --ignored --nocapture`, optionally
    /// with WAMPTUBE_REPO / WAMPTUBE_COMMIT set as CI sets them.
    #[tokio::test]
    #[ignore]
    async fn live_update_check() {
        let u = check().await.expect("check");
        println!("{u:?}");
        assert_eq!(u.latest.len(), 40);
    }

    #[test]
    fn release_page_is_the_latest_tag() {
        assert!(release_page().starts_with("https://github.com/"));
        assert!(release_page().ends_with("/releases/tag/latest"));
    }
}
