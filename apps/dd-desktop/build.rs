//! Embed the git commit in the binary so every build is identifiable ("0.2.0
//! (d859738)"), and on Windows the icons. Builds outside a git checkout say "unknown". From Ambient MIDI
//! Generator (`build.rs`, MIT), pointed at the workspace's `.git`.

use std::path::Path;
use std::process::Command;

fn main() {
    let commit = Command::new("git")
        .args(["rev-parse", "--short=7", "HEAD"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".into());
    println!("cargo:rustc-env=KIBBLE_GIT_COMMIT={commit}");

    // a Windows .exe carries its icons: the app's first (Explorer shows it), then the
    // .kibble document's, which the file type registered at launch points to (`assoc`)
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon_with_id("../../packaging/windows/kibble-481.ico", "1");
        res.set_icon_with_id("../../packaging/windows/kibble-document.ico", "2");
        res.set("FileDescription", "Kibble-481");
        res.set("ProductName", "Kibble-481");
        if let Err(e) = res.compile() {
            println!("cargo:warning=couldn't embed the Windows icons: {e}");
        }
        println!("cargo:rerun-if-changed=../../packaging/windows");
    }

    // Rebuild when HEAD moves (new commit or checkout).
    let git = Path::new("../../.git");
    println!("cargo:rerun-if-changed={}", git.join("HEAD").display());
    if let Ok(head) = std::fs::read_to_string(git.join("HEAD"))
        && let Some(reference) = head.strip_prefix("ref: ")
    {
        println!("cargo:rerun-if-changed={}", git.join(reference.trim()).display());
    }
}
