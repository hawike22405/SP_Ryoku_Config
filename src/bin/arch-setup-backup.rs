use anyhow::{Context, Result, ensure};
use chrono::Local;
use regex::Regex;
use ryoku_tools::{checked, digest, home, output, write};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs,
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
    process::Command,
};

type Map = BTreeMap<String, Value>;
#[derive(Default)]
struct Inventory {
    sources: BTreeMap<String, PathBuf>,
    links: BTreeMap<PathBuf, PathBuf>,
    generated: BTreeMap<String, Vec<u8>>,
    skipped: Vec<PathBuf>,
}
fn signature(p: &Path) -> Result<Value> {
    let s = p.metadata()?;
    Ok(json!([
        s.len(),
        s.mtime() * 1000000000 + s.mtime_nsec(),
        s.ctime() * 1000000000 + s.ctime_nsec(),
        s.mode() & 0o777
    ]))
}
fn redact(v: &mut Value) {
    match v {
        Value::Object(m) => {
            for (k, x) in m {
                if x.is_string()
                    && matches!(
                        k.to_ascii_lowercase().replace('_', "").as_str(),
                        "apikey" | "accesstoken" | "refreshtoken" | "password" | "secret"
                    )
                {
                    *x = json!("")
                } else {
                    redact(x)
                }
            }
        }
        Value::Array(a) => a.iter_mut().for_each(redact),
        _ => {}
    }
}
impl Inventory {
    fn add(&mut self, p: &Path, dest: &Path, home: &Path) -> Result<()> {
        let key = dest.to_str().context("Non UTF-8 path")?.to_owned();
        if p.is_symlink() {
            self.links.insert(p.to_owned(), fs::read_link(p)?);
            let icons = home.join(".local/share/icons");
            if p.starts_with(&icons) && p.is_file() && p.canonicalize()?.starts_with(icons) {
                self.sources.insert(key, p.canonicalize()?);
            }
        } else if p.is_dir() {
            for entry in fs::read_dir(p)? {
                let e = entry?;
                let name = e.file_name();
                let n = name.to_string_lossy();
                if matches!(&*n, ".git" | "__pycache__" | "node_modules" | ".cache")
                    || n.contains(".malformed-")
                    || [".lock", ".bak", ".tmp", "~"]
                        .iter()
                        .any(|s| n.ends_with(s))
                {
                    continue;
                }
                self.add(&e.path(), &dest.join(name), home)?;
            }
        } else if p.is_file() {
            if fs::File::open(p).is_ok() {
                self.sources.insert(key, p.to_owned());
            } else {
                self.skipped.push(p.to_owned());
            }
        }
        Ok(())
    }
    fn scan(&mut self, home: &Path) -> Result<()> {
        for file in ["ryoku/shell.json", "hypr/user.lua", "ryoku/desktop.json"] {
            ensure!(
                home.join(".config").join(file).metadata()?.len() > 0,
                "Missing or empty {file}"
            );
        }
        for line in include_str!("../backup-paths.txt").lines() {
            let (prefix, pattern) = line.split_once(' ').unwrap();
            let base = if pattern.starts_with('/') {
                PathBuf::from("/")
            } else if pattern.starts_with(".config/") {
                home.join(".config")
            } else {
                home.into()
            };
            let pattern = if pattern.starts_with('/') {
                pattern.to_string()
            } else {
                format!(
                    "{}/{}",
                    glob::Pattern::escape(home.to_str().unwrap()),
                    pattern
                )
            };
            for item in glob::glob(&pattern)? {
                let p = item?;
                self.add(&p, &Path::new(prefix).join(p.strip_prefix(&base)?), home)?;
            }
        }
        for name in ["/etc/howdy", "/var/lib/iris-wifi-scroll"] {
            if fs::read_dir(name).is_err() {
                self.skipped.push(name.into())
            }
        }
        let zen = home.join(".zen");
        for line in fs::read_to_string(zen.join("installs.ini"))
            .unwrap_or_default()
            .lines()
        {
            let Some(name) = line.strip_prefix("Default=") else {
                continue;
            };
            let profile = zen.join(name);
            if !profile.is_dir() || !profile.canonicalize()?.starts_with(&zen) {
                continue;
            }
            let dst = Path::new("home/.zen").join(profile.file_name().unwrap());
            for n in ["chrome", "user.js"] {
                self.add(&profile.join(n), &dst.join(n), home)?
            }
            if profile.join("prefs.js").is_file() {
                let prefs = fs::read_to_string(profile.join("prefs.js"))?;
                for (n, pat) in [
                    (
                        "appearance",
                        r"zen\.(tabs\.|view\.|workspaces\.(indicator-position|show-workspace-indicator|continue-where-left-off))",
                    ),
                    (
                        "playback",
                        r"media\.(hardware-video-decoding|ffmpeg|av1|rdd-ffmpeg|vpx)|gfx\.webrender\.|layers\.acceleration\.",
                    ),
                ] {
                    let re = Regex::new(&format!(r#"^user_pref\("({pat})"#))?;
                    let data: String = prefs
                        .split_inclusive('\n')
                        .filter(|l| re.is_match(l))
                        .collect();
                    self.generated
                        .insert(format!("{}/{n}.js", dst.display()), data.into_bytes());
                }
            }
        }
        ensure!(
            !Path::new("/var/lib/pacman/db.lck").exists(),
            "Package transaction in progress"
        );
        for (n, opt) in [
            ("all", "-Q"),
            ("explicit", "-Qe"),
            ("aur", "-Qm"),
            ("native-explicit", "-Qen"),
        ] {
            let data = output(Command::new("/usr/bin/pacman").arg(opt))?;
            if n == "all" {
                let list: String = std::str::from_utf8(&data)?
                    .split_inclusive('\n')
                    .filter(|l| l.starts_with("ryo") || l.starts_with("quickshell"))
                    .collect();
                self.generated
                    .insert("packages/pkglist-ryoku.txt".into(), list.into_bytes());
            }
            self.generated
                .insert(format!("packages/pkglist-{n}.txt"), data);
        }
        let re = Regex::new(r"\[ALPM\] (installed|removed|upgraded|downgraded|reinstalled) ")?;
        let transactions: String = fs::read_to_string("/var/log/pacman.log")?
            .split_inclusive('\n')
            .filter(|l| re.is_match(l))
            .collect();
        self.generated.insert(
            "packages/transactions.txt".into(),
            transactions.into_bytes(),
        );
        for p in glob::glob("/etc/systemd/system/*.*ts/*")? {
            let p = p?;
            if p.is_symlink() {
                self.links.insert(p.clone(), fs::read_link(p)?);
            }
        }
        self.generated.insert(
            "system/links.json".into(),
            serde_json::to_vec_pretty(&self.links)?,
        );
        Ok(())
    }
}
fn report() -> Result<String> {
    let read = |p: &str| fs::read_to_string(p).unwrap_or_default();
    let setting = |n: &str| {
        serde_json::from_str::<Value>(&read(&format!("configs/ryoku/{n}.json"))).unwrap_or_default()
    };
    let eq = setting("equalizer");
    let desktop = setting("desktop");
    let cursor = &desktop["desktop"]["cursor"];
    let ee = read("configs/easyeffects/db/easyeffectsrc");
    let preset = ee
        .lines()
        .find_map(|l| l.strip_prefix("lastLoadedOutputPreset="))
        .unwrap_or("unspecified");
    let versions = read("packages/pkglist-all.txt")
        .lines()
        .filter(|l| {
            matches!(
                l.split_whitespace().next(),
                Some(
                    "ryoku"
                        | "ryoku-shell"
                        | "hyprland"
                        | "linux-cachyos"
                        | "linux-cachyos-lts"
                        | "easyeffects"
                        | "pipewire"
                        | "wireplumber"
                        | "howdy-next"
                        | "zen-browser-bin"
                        | "nvidia-utils"
                )
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let bands = (1..=10)
        .map(|n| eq[format!("b{n}")].to_string())
        .collect::<Vec<_>>()
        .join(", ");
    Ok(format!(
        "# Saved settings\n\n| Item | Last saved value |\n| --- | --- |\n| Shell | {} |\n| Cursor | {} · {} |\n| Wallpaper state | {} |\n| Power profile | {} |\n| Ryoku EQ | {} · enabled = {} |\n| EQ bands 1–10 | {bands} |\n| EasyEffects last output preset | {preset} |\n\n## Installed versions\n\n```text\n{versions}\n```\n",
        setting("shell")["barStyle"].as_str().unwrap_or("?"),
        cursor["theme"].as_str().unwrap_or("?"),
        cursor["size"],
        read("home/.local/state/ryoku-wallpaper")
            .trim()
            .rsplit('/')
            .next()
            .unwrap_or(""),
        setting("power-profile")["profile"].as_str().unwrap_or("?"),
        eq["preset"].as_str().unwrap_or("?"),
        eq["on"]
    ))
}
fn main() -> Result<()> {
    let home = home()?;
    unsafe {
        libc::umask(0o077);
    }
    let root = home.join("Downloads/Arch Setup");
    ensure!(
        root.canonicalize()? == root && root.join("Automation/arch-setup-backup.service").is_file(),
        "Missing Arch Setup"
    );
    std::env::set_current_dir(&root)?;
    let lock = fs::File::options()
        .create(true)
        .append(true)
        .open(".backup.lock")?;
    lock.lock()?;
    let old: Map = if Path::new("manifest.json").exists() {
        serde_json::from_slice(&fs::read("manifest.json")?)?
    } else {
        Map::new()
    };
    let mut inv = Inventory::default();
    inv.scan(&home)?;
    let mut new = Map::new();
    let staging = tempfile::tempdir_in(&root)?;
    let mut changes = vec![];
    for name in inv.sources.keys().chain(inv.generated.keys()) {
        let p = checked(&root, Path::new(name))?;
        let sig = if let Some(src) = inv.sources.get(name) {
            signature(src)?
        } else {
            json!(digest(&inv.generated[name]))
        };
        if let Some(prev) = old.get(name)
            && prev["source"] == sig
            && p.is_file()
            && prev["copy"] == signature(&p)?
        {
            new.insert(name.clone(), prev.clone());
            continue;
        }
        let q = staging.path().join(name);
        fs::create_dir_all(q.parent().unwrap())?;
        if let Some(src) = inv.sources.get(name) {
            fs::copy(src, &q)?;
            ensure!(signature(src)? == sig, "Changed during backup: {name}");
            if name.starts_with("configs/ryoku/") && name.ends_with(".json") {
                let data: Value = serde_json::from_slice(&fs::read(&q)?)?;
                let mut clean = data.clone();
                redact(&mut clean);
                if data != clean {
                    fs::write(&q, serde_json::to_vec_pretty(&clean)?)?
                }
            }
        } else {
            fs::write(&q, &inv.generated[name])?;
        }
        let hash = digest(&fs::read(&q)?);
        if !p.is_file() || digest(&fs::read(&p)?) != hash || signature(&p)?[3] != signature(&q)?[3]
        {
            changes.push(name.clone());
        }
        new.insert(name.clone(), json!({"source":sig,"sha256":hash}));
    }
    let mut obsolete = vec![];
    for n in old.keys().filter(|k| !new.contains_key(*k)) {
        if matches!(
            n.split('/').next(),
            Some("home" | "system" | "configs" | "packages")
        ) && checked(&root, Path::new(n))?.is_file()
        {
            obsolete.push(n.clone());
        }
    }
    ensure!(
        obsolete.len() <= 25.max(old.len() / 4),
        "Large removal detected"
    );
    println!(
        "{} files, {} written, {} retired",
        new.len(),
        changes.len(),
        obsolete.len()
    );
    if std::env::args().nth(1).as_deref() == Some("--check") {
        for n in changes.iter().chain(&obsolete) {
            println!("{n}");
        }
        return Ok(());
    }
    ensure!(std::env::args().len() == 1, "Use --check for a preview");
    let now = Local::now();
    let history = Path::new("History").join(now.format("%Y%m%d-%H%M%S-%6f").to_string());
    for n in changes.iter().chain(&obsolete) {
        if Path::new(n).exists() && !old.is_empty() {
            let dest = checked(&root, &history.join(n))?;
            fs::create_dir_all(dest.parent().unwrap())?;
            fs::copy(n, dest)?;
        }
    }
    for n in &changes {
        fs::create_dir_all(Path::new(n).parent().unwrap())?;
        fs::rename(staging.path().join(n), n)?;
    }
    for n in &obsolete {
        fs::remove_file(n)?;
    }
    for (name, entry) in &mut new {
        if entry.get("copy").is_none() {
            entry["copy"] = signature(Path::new(name))?;
        }
    }
    if old != new || !Path::new("SHA256SUMS").exists() {
        let sums: String = new
            .iter()
            .map(|(n, v)| format!("{}  {n}\n", v["sha256"].as_str().unwrap()))
            .collect();
        write(Path::new("SHA256SUMS"), sums.as_bytes())?;
        write(
            Path::new("manifest.json"),
            &serde_json::to_vec_pretty(&new)?,
        )?;
    }
    write(Path::new("CURRENT.md"), report()?.as_bytes())?;
    let summary = format!(
        "Last successful check {}\n{} files, {} written, {} retired\nUnavailable: {:?}\n",
        now.to_rfc3339(),
        new.len(),
        changes.len(),
        obsolete.len(),
        inv.skipped
    );
    write(Path::new("STATUS.txt"), summary.as_bytes())?;
    let pattern = Regex::new(r"^History/[0-9]{8}-[0-9]{6}-[0-9]{6}$")?;
    let mut dirs = glob::glob("History/*")?.collect::<Result<Vec<_>, _>>()?;
    dirs.retain(|d| d.is_dir() && !d.is_symlink() && pattern.is_match(&d.to_string_lossy()));
    dirs.sort();
    for d in dirs.iter().rev().skip(30) {
        fs::remove_dir_all(d)?
    }
    Ok(())
}
