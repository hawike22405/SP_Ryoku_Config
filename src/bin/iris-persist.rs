use anyhow::{Result, ensure};
use ryoku_tools::{digest, output};
use std::{
    env, fs,
    os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt},
    path::Path,
    process::Command,
};
const QML: &[u8] = include_bytes!("../../Iris Wifi Scroll Fix/scroll.qml");
const TARGET: &str =
    "/usr/share/ryostore/subshells/iris/qml/inir/modules/iris/components/IrisNetworkList.qml";
const ORIGINAL: &str = "d2f0ddf8ca2f4ffbcee2c8c9f0d8dee40a50f6f6e2f6442555dbcb19cab4be85";
const PATCHED: &str = "d952c252082e01f8d731fdd2a38fd1cf3fc04892b059c3c9344f7124b9ae48e8";
fn hash(data: &[u8]) -> String {
    let mut bytes = data.trim_ascii_end().to_vec();
    bytes.push(b'\n');
    digest(&bytes)
}
fn replace(path: &Path, data: &[u8], expected: Option<&[u8]>, mode: u32) -> Result<()> {
    let f = tempfile::NamedTempFile::new_in(path.parent().unwrap())?;
    fs::write(f.path(), data)?;
    f.as_file()
        .set_permissions(fs::Permissions::from_mode(mode))?;
    f.as_file().sync_all()?;
    ensure!(!path.is_symlink());
    if let Some(old) = expected {
        ensure!(fs::read(path)? == old, "Changed during check")
    }
    f.persist(path)?;
    Ok(())
}
fn run(mode: &str, state: &Path) -> Result<()> {
    let p = Path::new(TARGET);
    if !p.is_file() || p.canonicalize()? != p || p.metadata()?.uid() != 0 {
        println!("Missing or nonstandard Iris file. Skipped.");
        return Ok(());
    }
    let data = fs::read(p)?;
    let last = state.join("previous.qml");
    let known = |d: &[u8]| matches!(hash(d).as_str(), ORIGINAL | PATCHED);
    if mode == "restore" {
        if hash(&data) == hash(QML) && last.is_file() && !last.is_symlink() {
            let old = fs::read(last)?;
            ensure!(known(&old));
            replace(p, &old, Some(&data), 0o644)?;
        }
        return Ok(());
    }
    if hash(&data) == hash(QML) || !known(&data) {
        println!("Already patched or unknown Iris revision. Left intact.");
        return Ok(());
    }
    ensure!(
        ["IrisScrollBar.qml", "IrisScrollFeel.qml"]
            .iter()
            .all(|s| p.with_file_name(s).is_file()),
        "Missing scroll components"
    );
    if mode == "check" {
        println!("Compatible with the bundled fix.");
        return Ok(());
    }
    replace(
        &state.join(format!("{}.qml", hash(&data))),
        &data,
        None,
        0o644,
    )?;
    replace(&last, &data, None, 0o644)?;
    replace(p, QML, Some(&data), 0o644)
}
fn ctl(args: &[&str]) -> Result<()> {
    output(Command::new("/usr/bin/systemctl").args(args))?;
    Ok(())
}
fn main() -> Result<()> {
    let args: Vec<_> = env::args().collect();
    ensure!(
        args.len() == 2
            && matches!(
                args[1].as_str(),
                "check" | "apply" | "install" | "upgrade-helper" | "remove"
            ),
        "Use check, apply, install, upgrade-helper or remove"
    );
    let mode = args[1].as_str();
    let state = Path::new("/var/lib/iris-wifi-scroll");
    if mode == "check" {
        return run(mode, state);
    }
    ensure!(unsafe { libc::geteuid() } == 0, "Root required");
    if !state.exists() {
        fs::DirBuilder::new().mode(0o700).create(state)?;
    }
    ensure!(
        state.canonicalize()? == state
            && state.metadata()?.uid() == 0
            && state.metadata()?.mode() & 0o022 == 0
    );
    let disabled = state.join("disabled");
    if mode == "apply" {
        let lock = fs::File::options()
            .create(true)
            .append(true)
            .open(state.join("lock"))?;
        lock.lock()?;
        if !disabled.exists() {
            run(mode, state)?
        }
        return Ok(());
    }
    let units = Path::new("/etc/systemd/system");
    let service = "iris-wifi-scroll-guard.service";
    let path = "iris-wifi-scroll-guard.path";
    let files = [
        (service, include_str!("../guard.service")),
        (path, include_str!("../guard.path")),
    ];
    for (n, _) in files {
        let p = units.join(n);
        ensure!(
            !p.is_symlink()
                && (!p.try_exists()?
                    || matches!(
                        fs::read_to_string(p)?.lines().next(),
                        Some("# Managed by iris-persist.py" | "# Managed by iris-persist")
                    )),
            "Unmanaged unit {n}"
        );
    }
    let helper = state.join("apply");
    if mode == "remove" {
        replace(&disabled, b"", None, 0o600)?;
        for n in [path, service] {
            if units.join(n).exists() {
                ctl(&["disable", "--now", n])?;
            }
        }
        run("restore", state)?;
        for p in [units.join(path), units.join(service), helper] {
            if p.exists() {
                fs::remove_file(p)?
            }
        }
        return ctl(&["daemon-reload"]);
    }
    if mode == "upgrade-helper" {
        ensure!(
            units.join(service).is_file() && units.join(path).is_file(),
            "Existing guard required"
        );
        replace(&helper, &fs::read(env::current_exe()?)?, None, 0o755)?;
        replace(&units.join(service), files[0].1.as_bytes(), None, 0o644)?;
        return ctl(&["daemon-reload"]);
    }
    replace(&helper, &fs::read(env::current_exe()?)?, None, 0o755)?;
    for (n, body) in files {
        replace(&units.join(n), body.as_bytes(), None, 0o644)?
    }
    if disabled.exists() {
        fs::remove_file(disabled)?;
    }
    ctl(&["daemon-reload"])?;
    ctl(&["enable", "--now", path, service])?;
    run("check", state)
}
