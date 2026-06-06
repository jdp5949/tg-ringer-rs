//! tg-ringer (Rust) — ring and message any Telegram user from your own account.
//!
//! Thin wrapper over the native [tg-ringer Go binary](https://github.com/jdp5949/tg-ringer-go)
//! (a gotd/td userbot). On first use it downloads the binary for the current
//! OS/arch from the Go project's GitHub release, caches it under `~/.cache/tg-ringer`,
//! and runs it. Placing a private Telegram call makes the target's phone ring
//! (no audio — the ring is the alert), then hangs up.
//!
//! Part of the [tg-ringer](https://github.com/jdp5949/tg-ringer) family.
//! Userbot = Telegram ToS gray area; use a throwaway account, low volume. Beta.

use std::path::PathBuf;
use std::process::Command;

const RELEASE_BASE: &str = "https://github.com/jdp5949/tg-ringer-go/releases/latest/download/";

type Res<T> = Result<T, Box<dyn std::error::Error>>;

/// GitHub release asset name for the current OS/arch.
pub fn asset_name() -> String {
    let goos = if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "darwin"
    } else {
        "linux"
    };
    let goarch = if cfg!(target_arch = "aarch64") {
        "arm64"
    } else {
        "amd64"
    };
    let ext = if cfg!(target_os = "windows") {
        ".exe"
    } else {
        ""
    };
    format!("tg-ringer-{goos}-{goarch}{ext}")
}

fn cache_dir() -> PathBuf {
    let home = std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .unwrap_or_else(|_| ".".to_string());
    let mut p = PathBuf::from(home);
    p.push(".cache");
    p.push("tg-ringer");
    p
}

/// Download (if needed) and return the path to the native binary.
pub fn ensure_binary() -> Res<PathBuf> {
    let dir = cache_dir();
    std::fs::create_dir_all(&dir)?;
    let asset = asset_name();
    let bin = dir.join(&asset);
    if !bin.exists() {
        let url = format!("{RELEASE_BASE}{asset}");
        let status = Command::new("curl")
            .args(["-fsSL", "-o"])
            .arg(&bin)
            .arg(&url)
            .status()?;
        if !status.success() {
            return Err(format!("failed to download {url}").into());
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755))?;
        }
    }
    Ok(bin)
}

/// Run the native binary with the given args, inheriting stdio. Returns exit code.
pub fn exec(args: &[String]) -> Res<i32> {
    let bin = ensure_binary()?;
    let status = Command::new(bin).args(args).status()?;
    Ok(status.code().unwrap_or(1))
}

/// Ring the target's phone for `seconds`, then hang up.
pub fn ring(target: &str, seconds: u32) -> Res<i32> {
    exec(&["call".to_string(), target.to_string(), seconds.to_string()])
}

/// Send a direct message to the target.
pub fn message(target: &str, text: &str) -> Res<i32> {
    exec(&["msg".to_string(), target.to_string(), text.to_string()])
}
