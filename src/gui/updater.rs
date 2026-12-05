use semver::Version;
use serde::Deserialize;
use ureq;

const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Deserialize)]
struct GithubRelease {
    tag_name: String,
    html_url: String,
}

pub struct UpdateInfo {
    pub latest_version: String,
    pub download_url: String,
}

pub fn check_updates() -> Option<UpdateInfo> {
    let url = "https://api.github.com/repos/whyfren/comp.rs/releases";
    let releases: Vec<GithubRelease> = ureq::get(url)
        .header("User-Agent", "comp-rs")
        .call()
        .ok()?
        .body_mut()
        .read_json()
        .ok()?;

    let latest = releases.into_iter().next()?;
    let latest_str = latest.tag_name.trim_start_matches('v');
    let latest_ver = Version::parse(latest_str).ok()?;

    let current_ver = Version::parse(CURRENT_VERSION).ok()?;


    if latest_ver > current_ver {
        Some(UpdateInfo { 
            latest_version: (latest.tag_name), 
            download_url: (latest.html_url) 
        })
    } else {
        None
    }
}