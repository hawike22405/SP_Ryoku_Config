use anyhow::{Context, Result, bail, ensure};
use ryoku_tools::{checked, home, output, write};
use std::{
    collections::BTreeMap,
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

const WALL: &str =
    "Pictures/Wallpapers/moewalls-gojo-and-black-cat-rainy-nights-in-tokyo-jujutsu-kaisen.mp4";
const STATE: &str = ".local/state/sp-ryoku";
type Files = BTreeMap<PathBuf, Vec<u8>>;

fn plan(home: &Path, hypr: bool) -> Result<Files> {
    let mut files = Files::new();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let cfg = root.join("configs");
    let icons = ".local/share/icons/Fu-Hua-Taixu";
    for folder in [icons, ".local/share/easyeffects/output"] {
        let source = root.join("home").join(folder);
        ensure!(source.is_dir(), "Missing {}", source.display());
        let mut dirs = vec![source];
        while let Some(dir) = dirs.pop() {
            for entry in fs::read_dir(dir)? {
                let p = entry?.path();
                ensure!(!p.is_symlink(), "Unexpected source link");
                if p.is_dir() {
                    dirs.push(p);
                    continue;
                }
                if folder != icons && p.extension().is_none_or(|e| e != "json") {
                    continue;
                }
                let name = p.strip_prefix(root.join("home"))?;
                let dest = home.join(name);
                let data = fs::read(&p)?;
                if folder == icons
                    && dest.is_symlink()
                    && dest.canonicalize()?.starts_with(home.join(icons))
                    && fs::read(dest)? == data
                {
                    continue;
                }
                files.insert(name.into(), data);
            }
        }
    }
    files.insert(WALL.into(), fs::read(root.join("home").join(WALL))?);
    files.insert(
        ".config/fastfetch/ryoku-logo.png".into(),
        fs::read(cfg.join("fastfetch/ryoku-logo.png"))?,
    );
    let escaped = serde_json::to_string(home)?;
    files.insert(
        ".config/fastfetch/config.jsonc".into(),
        fs::read_to_string(cfg.join("fastfetch/config.jsonc"))?
            .replace("$HOME", &escaped[1..escaped.len() - 1])
            .into_bytes(),
    );
    let kitty = fs::read_to_string(cfg.join("kitty/kitty.conf"))?;
    let prefs = kitty
        .split_inclusive('\n')
        .filter(|s| {
            !s.trim().is_empty()
                && !["#", "include ", "globinclude "]
                    .iter()
                    .any(|prefix| s.starts_with(prefix))
        })
        .collect::<String>();
    files.insert(".config/kitty/user.conf".into(), prefs.into_bytes());
    if hypr {
        let status = output(Command::new("ryoku").args(["wm", "status"]))?;
        ensure!(
            String::from_utf8_lossy(&status).contains("Provider: hyprland"),
            "The optional window rules require Hyprland."
        );
        let lua = fs::read_to_string(cfg.join("hypr/user.lua"))?;
        let start = lua
            .find("-- Window rule: Keep terminal")
            .context("Missing Kitty rule")?;
        let rules = lua[start..]
            .split_once("-- Keep cursor theme")
            .context("Unknown window rule format")?
            .0;
        files.insert(".config/hypr/user.lua".into(), rules.as_bytes().to_vec());
    }
    Ok(files)
}

fn restore(home: &Path, backup: &Path) -> Result<()> {
    let backup = backup.canonicalize()?;
    ensure!(
        backup.parent() == Some(&home.join(STATE))
            && backup
                .file_name()
                .unwrap()
                .as_encoded_bytes()
                .starts_with(b"backup-"),
        "Use the printed backup path"
    );
    let manifest: BTreeMap<PathBuf, bool> =
        serde_json::from_slice(&fs::read(backup.join("files.json"))?)?;
    let mut actions = vec![];
    for (name, existed) in manifest {
        let dest = checked(home, &name)?;
        let original = checked(&backup, &Path::new("original").join(&name))?;
        if existed {
            fs::File::open(&original)
                .with_context(|| format!("Missing original {}", name.display()))?;
        }
        actions.push((dest, existed.then_some(original)));
    }
    for (path, original) in &actions {
        if original.is_some() {
            fs::create_dir_all(path.parent().unwrap())?;
        }
    }
    for (path, original) in actions {
        if let Some(src) = original {
            fs::copy(src, path)?;
        } else if path.try_exists()? {
            fs::remove_file(path)?;
        }
    }
    println!("Restored files. Reopen apps or log back in.");
    Ok(())
}

fn main() -> Result<()> {
    let mut args = env::args().skip(1);
    let (mut apply, mut hypr, mut backup) = (false, false, None);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--apply" => apply = true,
            "--hyprland" => hypr = true,
            "--restore" => backup = Some(args.next().context("Expected backup path")?),
            "-h" | "--help" => {
                println!(
                    "install [--apply | --restore PATH] [--hyprland]\nPreview by default. --hyprland replaces user.lua with two window rules."
                );
                return Ok(());
            }
            _ => bail!("Unknown option {arg}"),
        }
    }
    let home = home()?;
    if let Some(dir) = backup {
        ensure!(!apply, "Choose apply or restore");
        return restore(&home, Path::new(&dir));
    }
    ensure!(
        home.join(".config/ryoku").is_dir()
            && env::split_paths(&env::var_os("PATH").unwrap_or_default())
                .any(|p| p.join("ryoku").is_file()),
        "Install Ryoku and log in once first."
    );
    let mut changes = Files::new();
    for (name, data) in plan(&home, hypr)? {
        let path = checked(&home, &name)?;
        if name.starts_with(".config") {
            let result = output(Command::new("ryoku").args(["owner", "--json"]).arg(&path))?;
            let owners: serde_json::Value = serde_json::from_slice(&result)?;
            let o = &owners[0];
            ensure!(
                matches!(
                    o["class"].as_str(),
                    Some("seed" | "user" | "user-override" | "unmanaged")
                ) && o["edit"].as_str() == path.to_str(),
                "Ryoku manages {}",
                path.display()
            );
        }
        if path.try_exists()? && fs::read(&path)? == data {
            continue;
        }
        println!(
            "{} {}",
            if path.exists() { "Replace" } else { "Create" },
            path.display()
        );
        changes.insert(name, data);
    }
    if changes.is_empty() {
        println!("All selected files already match.");
        return Ok(());
    }
    if !apply {
        println!("Preview only. Repeat with --apply to install.");
        return Ok(());
    }
    checked(&home, &Path::new(STATE).join("backup"))?;
    let state = home.join(STATE);
    fs::create_dir_all(&state)?;
    let dir = tempfile::Builder::new()
        .prefix("backup-")
        .tempdir_in(state)?;
    let mut manifest = BTreeMap::new();
    for name in changes.keys() {
        let path = home.join(name);
        manifest.insert(name, path.try_exists()?);
        if path.exists() {
            let original = dir.path().join("original").join(name);
            fs::create_dir_all(original.parent().unwrap())?;
            fs::copy(path, original)?;
        }
    }
    fs::write(
        dir.path().join("files.json"),
        serde_json::to_vec_pretty(&manifest)?,
    )?;
    let saved = dir.keep();
    println!("Backup saved at {}", saved.display());
    for (name, data) in changes {
        if let Err(e) = write(&home.join(name), &data) {
            restore(&home, &saved)?;
            return Err(e);
        }
    }
    println!("Select Iris, Fu-Hua-Taixu and the wallpaper in Ryoku Settings. See README.md.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preflight_and_restore() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let h = tmp.path();
        let backup = h.join(STATE).join("backup-old");
        let originals = backup.join("original/.config/fastfetch");
        fs::create_dir_all(&originals)?;
        fs::write(
            backup.join("files.json"),
            br#"{".config/a":false,".config/fastfetch/z":true}"#,
        )?;
        fs::create_dir_all(h.join(".config"))?;
        fs::write(h.join(".config/a"), "keep")?;
        assert!(restore(h, &backup).is_err());
        assert_eq!(fs::read_to_string(h.join(".config/a"))?, "keep");
        fs::write(originals.join("z"), "old")?;
        restore(h, &backup)?;
        assert_eq!(fs::read_to_string(h.join(".config/fastfetch/z"))?, "old");
        assert!(!h.join(".config/a").exists());
        Ok(())
    }
}
