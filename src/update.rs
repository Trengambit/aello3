//! `aello update`: install the newest release binary, verified against the
//! release's SHA256SUMS.

use anyhow::{bail, Context, Result};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Duration;

const REPO: &str = "Trengambit/aello3";

/// Returns the path the new binary was written to, or None when already current.
pub fn run(force: bool) -> Result<Option<PathBuf>> {
    let http: ureq::Agent = ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_recv_response(Some(Duration::from_secs(120)))
        // ureq 3 has no per-read timeout; this bounds the whole download.
        .timeout_recv_body(Some(Duration::from_secs(600)))
        .build()
        .into();
    let ua = format!("aello/{}", env!("CARGO_PKG_VERSION"));
    // The repo is public: no request carries a token, so a stale one can't fail it.
    let get = |url: &str, accept: &str| http.get(url).header("User-Agent", &ua).header("Accept", accept).call();

    let release: serde_json::Value = match get(&format!("https://api.github.com/repos/{REPO}/releases/latest"), "application/vnd.github+json") {
        Err(ureq::Error::StatusCode(403 | 429)) => {
            bail!("GitHub's anonymous rate limit is reached; try again within the hour")
        }
        Err(ureq::Error::StatusCode(404)) => bail!("GitHub answered 404 for {REPO}"),
        r => r.context("could not reach the GitHub release API")?.into_body().read_json()?,
    };
    let tag = release["tag_name"].as_str().unwrap_or("");
    let latest = tag.trim_start_matches('v');
    if !force && !is_newer(latest, env!("CARGO_PKG_VERSION")) {
        println!("Already on {} (latest release {latest}). (--force reinstalls.)", env!("CARGO_PKG_VERSION"));
        return Ok(None);
    }

    let asset_name = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => "aello-x86_64-windows.exe",
        ("linux", "x86_64") => "aello-x86_64-linux",
        ("macos", "aarch64") => "aello-aarch64-macos",
        ("macos", "x86_64") => "aello-x86_64-macos",
        (os, arch) => bail!("no prebuilt binary for {arch}-{os} — cargo install --git https://github.com/{REPO}"),
    };
    let assets = release["assets"].as_array().cloned().unwrap_or_default();
    let url_of = |name: &str| {
        // browser_download_url, not the API url: downloads there don't spend the API rate limit.
        assets.iter().find(|a| a["name"] == name).and_then(|a| a["browser_download_url"].as_str()).map(str::to_string)
    };
    let url = url_of(asset_name).with_context(|| format!("release {tag} has no {asset_name}"))?;
    let sums_url = url_of("SHA256SUMS").with_context(|| format!("release {tag} has no SHA256SUMS"))?;

    println!("Downloading {asset_name} ({tag})...");
    const MAX: u64 = 128 << 20;
    let mut buf = Vec::new();
    get(&url, "application/octet-stream")?.into_body().into_reader().take(MAX + 1).read_to_end(&mut buf)?;
    if buf.len() < (1 << 20) || buf.len() as u64 > MAX {
        bail!("download was {} bytes — not a valid aello build", buf.len());
    }
    let sums = get(&sums_url, "application/octet-stream")?.into_body().read_to_string()?;
    let want = expected_hash(&sums, asset_name).context("binary not listed in SHA256SUMS")?;
    let got = sha256_hex(&buf);
    if !got.eq_ignore_ascii_case(want) {
        bail!("checksum mismatch — refusing to install\n  expected {want}\n  got      {got}");
    }

    let exe = install_path(std::env::current_exe()?);
    replace_binary(&exe, &buf)?;
    println!("Updated to {latest}.");
    Ok(Some(exe))
}

/// Where this binary is installed. On Linux `current_exe` reads /proc/self/exe,
/// which says `<path> (deleted)` once an update in another window has replaced
/// the file: the install goes to the path, not to a new file of that name.
fn install_path(exe: PathBuf) -> PathBuf {
    match exe.to_str().and_then(|s| s.strip_suffix(" (deleted)")) {
        Some(real) if !exe.exists() => PathBuf::from(real),
        _ => exe,
    }
}

/// The newest release when it is newer than this binary, asked of GitHub at
/// most once a day (`<config dir>/update-check.json` holds the answer). None
/// when this binary is current or the answer could not be had.
pub fn newer() -> Option<String> {
    let path = crate::config::config_dir().ok()?.join("update-check.json");
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
    let latest = latest_cached(&path, now, fetch_latest);
    is_newer(&latest, env!("CARGO_PKG_VERSION")).then_some(latest)
}

/// The stored answer while it is under a day old, else a fresh one, which is
/// stored. A failed fetch keeps the old answer and still counts as asked, so
/// an offline desk waits once a day, not on every launch.
fn latest_cached(path: &Path, now: u64, fetch: impl FnOnce() -> Option<String>) -> String {
    let cached: Option<(u64, String)> = std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str(&t).ok());
    if let Some((at, latest)) = &cached {
        if now.saturating_sub(*at) < 86_400 {
            return latest.clone();
        }
    }
    let latest = fetch().or(cached.map(|c| c.1)).unwrap_or_default();
    if let Ok(text) = serde_json::to_string(&(now, &latest)) {
        let _ = std::fs::write(path, text);
    }
    latest
}

/// The latest release's version, given three seconds: it runs before a launch.
fn fetch_latest() -> Option<String> {
    let http: ureq::Agent = ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(3))).build().into();
    let release: serde_json::Value = http
        .get(format!("https://api.github.com/repos/{REPO}/releases/latest"))
        .header("User-Agent", format!("aello/{}", env!("CARGO_PKG_VERSION")))
        .header("Accept", "application/vnd.github+json")
        .call()
        .ok()?
        .into_body()
        .read_json()
        .ok()?;
    Some(release["tag_name"].as_str()?.trim_start_matches('v').to_string())
}

/// `0.3.30` against `0.3.29`, by number; anything unparseable is not newer.
fn is_newer(latest: &str, current: &str) -> bool {
    let parse = |v: &str| v.split('.').map(|p| p.parse::<u64>().ok()).collect::<Option<Vec<_>>>();
    matches!((parse(latest), parse(current)), (Some(l), Some(c)) if l > c)
}

fn expected_hash<'a>(sums: &'a str, file: &str) -> Option<&'a str> {
    sums.lines().find_map(|l| {
        let mut it = l.split_whitespace();
        let hash = it.next()?;
        (it.next()?.trim_start_matches('*') == file).then_some(hash)
    })
}

fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

/// Stage beside the binary, then rename over it (a running exe can't be
/// written in place). Windows can't replace a running exe at all, so the old
/// one is renamed aside first and swept up on the next launch.
fn replace_binary(exe: &Path, buf: &[u8]) -> Result<()> {
    let dir = exe.parent().unwrap_or(Path::new("."));
    let tmp = dir.join(format!(".aello-update-{}", std::process::id()));
    std::fs::write(&tmp, buf)
        .inspect_err(|_| {
            let _ = std::fs::remove_file(&tmp);
        })
        .with_context(|| format!("can't write to {} — install aello in a user-writable dir", dir.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o755))?;
    }
    #[cfg(windows)]
    {
        let old = exe.with_extension(format!("exe.old-{}", std::process::id()));
        if let Err(e) = std::fs::rename(exe, &old) {
            let _ = std::fs::remove_file(&tmp);
            return Err(e).context("could not move the running binary aside — close other aello windows");
        }
        if let Err(e) = std::fs::rename(&tmp, exe) {
            // Put the running binary back so the install path is never empty.
            let _ = std::fs::rename(&old, exe);
            let _ = std::fs::remove_file(&tmp);
            return Err(e).context("could not move the new binary into place");
        }
        return Ok(());
    }
    #[cfg(not(windows))]
    {
        std::fs::rename(&tmp, exe).inspect_err(|_| {
            let _ = std::fs::remove_file(&tmp);
        })?;
        Ok(())
    }
}

/// Windows leaves `aello.exe.old-<pid>` behind after an update.
pub fn sweep_old_binaries() {
    #[cfg(windows)]
    if let Ok(exe) = std::env::current_exe() {
        if let (Some(dir), Some(name)) = (exe.parent(), exe.file_name().and_then(|n| n.to_str())) {
            for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
                if e.file_name().to_string_lossy().starts_with(&format!("{name}.old")) {
                    let _ = std::fs::remove_file(e.path());
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_update_goes_to_the_path_a_replaced_binary_had() {
        let dir = tempfile::tempdir().unwrap();
        let gone = dir.path().join("aello (deleted)");
        assert_eq!(install_path(gone.clone()), dir.path().join("aello"));
        // A file really named that is the binary.
        std::fs::write(&gone, "").unwrap();
        assert_eq!(install_path(gone.clone()), gone);
        assert_eq!(install_path(dir.path().join("aello")), dir.path().join("aello"));
    }

    #[test]
    fn the_release_is_asked_for_once_a_day_and_a_failure_keeps_the_answer() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("update-check.json");
        assert_eq!(latest_cached(&p, 1000, || Some("0.3.30".into())), "0.3.30");
        assert_eq!(latest_cached(&p, 1000 + 86_399, || panic!("asked within the day")), "0.3.30");
        // A day on and offline: the old answer stands and the failure counts as asked.
        assert_eq!(latest_cached(&p, 1000 + 86_400, || None), "0.3.30");
        assert_eq!(latest_cached(&p, 1000 + 86_401, || panic!("asked again after a failure")), "0.3.30");
        // Never answered: nothing is newer, and it is still asked only once a day.
        let q = dir.path().join("never.json");
        assert_eq!(latest_cached(&q, 1000, || None), "");
        assert_eq!(latest_cached(&q, 2000, || panic!("asked again")), "");

        assert!(is_newer("0.3.30", "0.3.29") && is_newer("0.4.0", "0.3.29") && is_newer("0.3.10", "0.3.9"));
        assert!(!is_newer("0.3.29", "0.3.29") && !is_newer("0.3.9", "0.3.29") && !is_newer("", "0.3.29"));
    }

    #[test]
    fn checksums() {
        assert_eq!(sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        let sums = "aaa  aello-x86_64-linux\nbbb *aello-x86_64-windows.exe\n";
        assert_eq!(expected_hash(sums, "aello-x86_64-windows.exe"), Some("bbb"));
        assert_eq!(expected_hash(sums, "nope"), None);
    }
}
