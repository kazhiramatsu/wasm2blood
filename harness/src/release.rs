//! Which version of Blood this project uses, and whether there is a newer one. Blood is released almost daily.

use crate::{
    Result, fail,
    tools::{Tools, output},
};
use std::{fs, process::Command};

/// The version in the first line, then the SHA-256 of the archive for each platform. `cargo harness blood --update` writes it.
const PIN: &str = include_str!("../blood.txt");
const RELEASES: &str = "https://github.com/anomalyco/blood/releases";

pub fn version() -> &'static str {
    PIN.lines().next().unwrap_or_default()
}

/// Where the archive for this platform is, and its SHA-256.
pub fn archive() -> Result<(String, &'static str)> {
    let platform = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("macos", "aarch64") => "macos-arm64",
        ("linux", "aarch64") => "linux-arm64",
        ("linux", "x86_64") => "linux-x86_64",
        (os, arch) => return fail(format!("Blood {} has no build for {os} {arch}", version())),
    };
    let sha = PIN.lines().find_map(|l| l.split_once("  ").filter(|l| l.1 == platform)).ok_or("harness/blood.txt lacks this platform")?.0;
    Ok((format!("{RELEASES}/download/v{0}/blood-{0}-{platform}.tar.gz", version()), sha))
}

fn curl(args: &[&str]) -> Result<String> {
    output(Command::new("curl").args(["-fsS", "--retry", "2"]).args(args))
}

/// Says whether there is a newer release than the pinned one, and pins it if asked to.
pub fn check(tools: &Tools, update: bool) -> Result<()> {
    // This address leads to the one of the latest release. Unlike GitHub's API, it has no limit that hosts of CI share.
    let to = curl(&["-o", "/dev/null", "-w", "%{redirect_url}", &format!("{RELEASES}/latest")])?;
    let latest = to.rsplit_once("/tag/v").ok_or(format!("{RELEASES}/latest leads to {to:?}"))?.1.trim();
    if latest.is_empty() || !latest.bytes().all(|b| b.is_ascii_alphanumeric() || b".-+".contains(&b)) {
        return fail(format!("{latest:?} is no version"));
    }
    if latest == version() {
        println!("Blood {latest} is the latest release, and the one in use.");
        return Ok(());
    }
    // On GitHub Actions, this line becomes a note on the page of the run.
    let note = if std::env::var_os("GITHUB_ACTIONS").is_some() { "::notice title=Blood::" } else { "" };
    println!("{note}Blood {latest} is out, and {} is in use. What is new: {RELEASES}/tag/v{latest}", version());
    if update {
        let sums = curl(&["-L", &format!("{RELEASES}/download/v{latest}/SHA256SUMS.txt")])?;
        let mut pin = format!("{latest}\n");
        for platform in PIN.lines().skip(1).filter_map(|l| Some(l.split_once("  ")?.1)) {
            let name = format!("  blood-{latest}-{platform}.tar.gz");
            let sha = sums.lines().find_map(|l| l.strip_suffix(&name)).ok_or(format!("Blood {latest} has no archive for {platform}"))?;
            pin += &format!("{sha}  {platform}\n");
        }
        fs::write(tools.root.join("harness/blood.txt"), pin)?;
        println!("harness/blood.txt now names it. `cargo harness setup` downloads it.");
    }
    Ok(())
}
