use anyhow::{Result, ensure};
use ryoku_tools::{digest, home, output, write};
use std::{env, fs, io::Write, os::unix::fs::PermissionsExt, process::Command};
const ORIGINAL: &str = "d2f0ddf8ca2f4ffbcee2c8c9f0d8dee40a50f6f6e2f6442555dbcb19cab4be85";
const PATCHED: &str = "d952c252082e01f8d731fdd2a38fd1cf3fc04892b059c3c9344f7124b9ae48e8";
const TEMPLATE: &[u8] = include_bytes!("../../home/.local/lib/iris-wifi-scroll/scroll.qml");
const DROP_INS: [(&str, &str); 3] = [
    (
        "iris-wifi-scroll.path.d/runtime.conf",
        include_str!("../../configs/systemd/user/iris-wifi-scroll.path.d/runtime.conf"),
    ),
    (
        "iris-wifi-scroll.service.d/runtime.conf",
        include_str!("../../configs/systemd/user/iris-wifi-scroll.service.d/runtime.conf"),
    ),
    (
        "ryoku-shell.service.d/98-wifi-scroll.conf",
        include_str!("../../configs/systemd/user/ryoku-shell.service.d/98-wifi-scroll.conf"),
    ),
];
fn control(args: &[&str]) -> Result<()> {
    output(Command::new("systemctl").arg("--user").args(args))?;
    Ok(())
}
fn main() -> Result<()> {
    let home = home()?;
    let store = home.join(".local/state/ryoku/store");
    let link = store.join("qml/inir/modules/iris/components/IrisNetworkList.qml");
    let args: Vec<_> = env::args().skip(1).collect();
    let units = home.join(".config/systemd/user");
    if args == ["--disable"] {
        control(&[
            "disable",
            "--now",
            "iris-wifi-scroll.path",
            "iris-wifi-scroll.timer",
        ])?;
        control(&["stop", "iris-wifi-scroll.service"])?;
        for (name, body) in DROP_INS {
            let path = units.join(name);
            if !path.is_symlink() && fs::read_to_string(&path).as_deref().ok() == Some(body) {
                fs::remove_file(path)?;
            }
        }
        return control(&["daemon-reload"]);
    }
    ensure!(args.is_empty() || args == ["--apply"]);
    if !link.is_file() && !args.is_empty() {
        return Ok(());
    }
    let target = link.canonicalize()?;
    ensure!(target.starts_with(store.join("unpacked/subshells/iris").canonicalize()?));
    let data = fs::read(&target)?;
    let backup = target.with_extension("qml.before-scroll");
    ensure!(digest(TEMPLATE) == PATCHED);
    if args.is_empty() {
        ensure!(
            digest(&data) == ORIGINAL
                || (digest(&data) == PATCHED && digest(&fs::read(&backup)?) == ORIGINAL),
            "Unrecognized Iris list or missing original"
        );
        for (name, body) in DROP_INS {
            let path = ryoku_tools::checked(&units, std::path::Path::new(name))?;
            ensure!(
                !path.try_exists()? || fs::read_to_string(path)? == body,
                "Conflicting user override {name}"
            );
        }
        control(&["list-jobs", "--no-legend", "--no-pager"])?;
        let app = home.join(".local/lib/iris-wifi-scroll");
        write(&app.join("watch"), &fs::read(env::current_exe()?)?)?;
        fs::set_permissions(app.join("watch"), fs::Permissions::from_mode(0o700))?;
        write(&app.join("scroll.qml"), TEMPLATE)?;
        for (ext, body) in [
            (
                "path",
                include_str!("../../configs/systemd/user/iris-wifi-scroll.path"),
            ),
            (
                "timer",
                include_str!("../../configs/systemd/user/iris-wifi-scroll.timer"),
            ),
            (
                "service",
                include_str!("../../configs/systemd/user/iris-wifi-scroll.service"),
            ),
        ] {
            write(
                &home.join(format!(".config/systemd/user/iris-wifi-scroll.{ext}")),
                body.as_bytes(),
            )?;
        }
        for (name, body) in DROP_INS {
            write(&units.join(name), body.as_bytes())?;
        }
        control(&["daemon-reload"])?;
        control(&["enable", "iris-wifi-scroll.path"])?;
        control(&["restart", "iris-wifi-scroll.path"])?;
        return control(&["start", "iris-wifi-scroll.service"]);
    }
    if digest(&data) != ORIGINAL {
        println!("Already patched or unknown version. Skipped.");
        return Ok(());
    }
    ensure!(!backup.is_symlink());
    if !backup.exists() {
        fs::File::create_new(&backup)?.write_all(&data)?;
    }
    let tmp = tempfile::Builder::new()
        .suffix(".qml")
        .tempfile_in(target.parent().unwrap())?;
    fs::write(tmp.path(), TEMPLATE)?;
    fs::set_permissions(tmp.path(), target.metadata()?.permissions())?;
    output(Command::new("/usr/lib/qt6/bin/qmlformat").arg(tmp.path()))?;
    ensure!(
        link.canonicalize()? == target && fs::read(&target)? == data && fs::read(&backup)? == data
    );
    tmp.persist(target)?;
    Ok(())
}
