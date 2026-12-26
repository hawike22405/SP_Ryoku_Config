use anyhow::{Result, ensure};
use ryoku_tools::{home, write};
use std::{env, fs, path::PathBuf, process::Command};
fn update(p: PathBuf, data: &str) -> Result<()> {
    if fs::read_to_string(&p).ok().as_deref() != Some(data) {
        ensure!(!p.is_symlink(), "Unexpected link {}", p.display());
        write(&p, data.as_bytes())?;
    }
    Ok(())
}
fn query(cmd: &str, args: &[&str]) -> String {
    Command::new(cmd)
        .args(args)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .trim()
                .trim_matches('\'')
                .to_string()
        })
        .unwrap_or_default()
}
fn main() -> Result<()> {
    let home = home()?;
    let cfg = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or(home.join(".config"));
    let data = env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or(home.join(".local/share"));
    let file = cfg.join("environment.d/zz-cursor.conf");
    let json: serde_json::Value =
        serde_json::from_slice(&fs::read(cfg.join("ryoku/desktop.json"))?)?;
    let c = &json["desktop"]["cursor"];
    let theme = c["theme"].as_str().unwrap_or("").trim();
    if theme.is_empty() || theme.eq_ignore_ascii_case("dynamic") {
        if file.is_file() {
            fs::remove_file(file)?;
        }
        return Ok(());
    }
    ensure!(!theme.chars().any(char::is_control), "Invalid cursor name");
    let size = c["size"]
        .as_u64()
        .or_else(|| c["size"].as_str()?.parse().ok())
        .filter(|s| *s > 0)
        .unwrap_or(24)
        .to_string();
    let vars = [
        format!("XCURSOR_THEME={theme}"),
        format!("XCURSOR_SIZE={size}"),
        format!("HYPRCURSOR_THEME={theme}"),
        format!("HYPRCURSOR_SIZE={size}"),
    ];
    update(
        file,
        &format!(
            "# Managed dynamically from ~/.config/ryoku/desktop.json by ryoku-cursor-sync.\n{}\n",
            vars.join("\n")
        ),
    )?;
    let current = query("systemctl", &["--user", "show-environment"]);
    if !vars.iter().all(|v| current.lines().any(|l| l == v)) {
        Command::new("systemctl")
            .args(["--user", "set-environment"])
            .args(&vars)
            .output()?;
        Command::new("dbus-update-activation-environment")
            .arg("--systemd")
            .args(&vars)
            .output()?;
    }
    let schema = "org.gnome.desktop.interface";
    for (key, value) in [("cursor-theme", theme), ("cursor-size", &size)] {
        if query("gsettings", &["get", schema, key]) != value {
            query("gsettings", &["set", schema, key, value]);
        }
    }
    for icons in [home.join(".icons"), data.join("icons")] {
        update(
            icons.join("default/index.theme"),
            &format!(
                "[Icon Theme]\nName=Default\nComment=Default cursor theme\nInherits={theme}\n"
            ),
        )?;
    }
    for version in ["gtk-3.0", "gtk-4.0"] {
        let path = cfg.join(version).join("settings.ini");
        if let Ok(text) = fs::read_to_string(&path) {
            let re = regex::Regex::new("(?m)^gtk-cursor-theme-name=.*$")?;
            let line = format!("gtk-cursor-theme-name={theme}");
            let new = if re.is_match(&text) {
                re.replace_all(&text, regex::NoExpand(&line)).into_owned()
            } else {
                format!("{}\n{line}\n", text.trim_end_matches('\n'))
            };
            update(path, &new)?;
        }
    }
    let runtime = env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| format!("/run/user/{}", unsafe { libc::getuid() }).into());
    let instance = env::var_os("HYPRLAND_INSTANCE_SIGNATURE")
        .filter(|s| !s.is_empty())
        .or_else(|| {
            fs::read_dir(runtime.join("hypr"))
                .ok()?
                .flatten()
                .filter(|e| e.path().join(".socket.sock").exists())
                .max_by_key(|e| e.metadata().and_then(|m| m.modified()).ok())
                .map(|e| e.file_name())
        });
    if let Some(id) = instance {
        Command::new("hyprctl")
            .env("HYPRLAND_INSTANCE_SIGNATURE", id)
            .args(["setcursor", theme, &size])
            .output()?;
    }
    Ok(())
}
