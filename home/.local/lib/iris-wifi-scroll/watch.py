from pathlib import Path
import hashlib, os, shutil, subprocess, sys, tempfile

home = Path.home()
store = home / ".local/state/ryoku/store"
link = store / "qml/inir/modules/iris/components/IrisNetworkList.qml"
units = home / ".config/systemd/user"
app = home / ".local/lib/iris-wifi-scroll"
name = "iris-wifi-scroll"
original = "d2f0ddf8ca2f4ffbcee2c8c9f0d8dee40a50f6f6e2f6442555dbcb19cab4be85"
patched = "d952c252082e01f8d731fdd2a38fd1cf3fc04892b059c3c9344f7124b9ae48e8"

def digest(data):
    return hashlib.sha256(data).hexdigest()

def apply():
    if not link.is_file():
        return
    target = link.resolve(strict=True)
    if not target.is_relative_to((store / "unpacked/subshells/iris").resolve()):
        sys.exit("Unexpected Iris location. Skipped.")
    data = target.read_bytes()
    if digest(data) == patched:
        print("Scrolling already installed.")
        return
    if digest(data) != original:
        print("Unrecognized Iris list. Skipped for compatibility.", target)
        return
    result = Path(__file__).with_name("scroll.qml").read_bytes()
    if digest(result) != patched:
        sys.exit("Invalid scroll template.")
    backup = target.with_suffix(".qml.before-scroll")
    if backup.is_symlink() or (backup.exists() and backup.read_bytes() != data):
        sys.exit("Backup conflict. Skipped.")
    if not backup.exists():
        with backup.open("xb") as out:
            out.write(data)
    with tempfile.TemporaryDirectory(dir=target.parent) as temp:
        candidate = Path(temp) / target.name
        candidate.write_bytes(result)
        shutil.copymode(target, candidate)
        subprocess.run(["/usr/lib/qt6/bin/qmlformat", candidate], stdout=subprocess.DEVNULL, check=True)
        if link.resolve() != target or target.read_bytes() != data or backup.read_bytes() != data:
            sys.exit("Iris changed during patching. Skipped.")
        os.replace(candidate, target)
    print("Installed scrolling. Backup", backup)
    print("Skipped ryoku reload (re-unpacks iris store and reverts the patch).")

def control(*args):
    subprocess.run(["systemctl", "--user", *args], check=True)

def install():
    if os.geteuid() == 0:
        sys.exit("Run as your desktop user without sudo.")
    control("list-jobs", "--no-legend", "--no-pager")
    with tempfile.TemporaryDirectory() as temp:
        source = Path(temp) / link.relative_to(home)
        source.parent.mkdir(parents=True)
        for file in (link, link.with_suffix(".qml.before-scroll")):
            if file.is_file() and digest(file.read_bytes()) == original:
                source.write_bytes(file.read_bytes())
                break
        else:
            sys.exit("No recognized original or backup. No changes made.")
        subprocess.run([sys.executable, Path(__file__).with_name("iris-scroll-active.py")],
                       env=dict(os.environ, HOME=temp), check=True)
        if digest(source.read_bytes()) != patched:
            sys.exit("Unexpected patch output.")
        app.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source, app / "scroll.qml")
    shutil.copyfile(__file__, app / "watch.py")
    units.mkdir(parents=True, exist_ok=True)
    for suffix, body in {
        "service": """[Service]
Type=oneshot
ExecStartPre=/usr/bin/sleep 5
ExecStart=/usr/bin/python3 "%h/.local/lib/iris-wifi-scroll/watch.py" --apply
""",
        "path": """[Path]
PathChanged=%h/.local/state/ryoku/store/qml
[Install]
WantedBy=default.target
""",
        "timer": """[Timer]
OnStartupSec=30s
OnUnitInactiveSec=15min
[Install]
WantedBy=timers.target
"""
    }.items():
        (units / (name + "." + suffix)).write_text("[Unit]\nDescription=Maintain Iris Wi-Fi scrolling\n" + body)
    control("daemon-reload")
    control("enable", "--now", name + ".path", name + ".timer")
    control("start", name + ".service")
    control("is-active", name + ".path", name + ".timer")
    print("Update checks enabled.")

if __name__ == "__main__":
    if sys.argv[1:] == ["--apply"]:
        apply()
    elif sys.argv[1:] == ["--disable"]:
        control("disable", "--now", name + ".path", name + ".timer")
        control("stop", name + ".service")
    elif not sys.argv[1:]:
        install()
    else:
        sys.exit("Use no arguments to install, or --disable to stop future checks.")
