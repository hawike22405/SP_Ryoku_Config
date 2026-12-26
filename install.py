#!/usr/bin/env python3
"""Install the portable parts of SP_Ryoku_Config for the current user."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parent
HOME = Path.home().resolve()
CONFIG = HOME / ".config"
WALLPAPER = "moewalls-gojo-and-black-cat-rainy-nights-in-tokyo-jujutsu-kaisen.mp4"


def check(path):
    if not path.is_relative_to(HOME) or path.resolve() != path:
        raise SystemExit(f"Unsafe destination: {path}")
    if path.exists() and not path.is_file():
        raise SystemExit(f"Expected a regular file: {path}")


def plan(args):
    files = {}
    for folder in ("icons/Fu-Hua-Taixu", "easyeffects/output"):
        source = ROOT / "home/.local/share" / folder
        if not source.is_dir():
            raise SystemExit(f"Missing {source}. Download the full repository.")
        for item in sorted(source.rglob("*")):
            if item.is_symlink():
                raise SystemExit(f"Unexpected link: {item}")
            if item.is_file() and (folder.startswith("icons/") or item.suffix == ".json"):
                destination = HOME / ".local/share" / item.relative_to(ROOT / "home/.local/share")
                if folder.startswith("icons/") and destination.is_symlink():
                    if destination.resolve().is_relative_to(HOME / ".local/share/icons/Fu-Hua-Taixu") and destination.is_file() and destination.read_bytes() == item.read_bytes():
                        continue
                files[destination] = item.read_bytes()
    wallpaper = HOME / "Pictures/Wallpapers" / WALLPAPER
    files[wallpaper] = (ROOT / "home/Pictures/Wallpapers" / WALLPAPER).read_bytes()
    fastfetch = ROOT / "configs/fastfetch"
    files[CONFIG / "fastfetch/ryoku-logo.png"] = (fastfetch / "ryoku-logo.png").read_bytes()
    config = (fastfetch / "config.jsonc").read_text()
    files[CONFIG / "fastfetch/config.jsonc"] = config.replace("$HOME", json.dumps(str(HOME))[1:-1]).encode()
    kitty = (ROOT / "configs/kitty/kitty.conf").read_text()
    files[CONFIG / "kitty/user.conf"] = "".join(
        line for line in kitty.splitlines(keepends=True)
        if line.strip() and not line.startswith(("#", "include ", "globinclude "))
    ).encode()
    if args.hyprland:
        if "Provider: hyprland" not in subprocess.check_output(["ryoku", "wm", "status"], text=True):
            raise SystemExit("The optional window rules require Hyprland.")
        lua = (ROOT / "configs/hypr/user.lua").read_text()
        rules = lua.split("-- Window rule: Keep terminal", 1)[1].split("-- Keep cursor theme", 1)[0]
        files[CONFIG / "hypr/user.lua"] = ("-- Window rule: Keep terminal" + rules).encode()
    return files


def validate(files):
    for path in files:
        check(path)
        if path.is_relative_to(CONFIG):
            result = subprocess.check_output(["ryoku", "owner", "--json", str(path)])
            owner = json.loads(result)[0]
            if owner["class"] not in ("seed", "user", "user-override", "unmanaged") or Path(owner["edit"]) != path:
                raise SystemExit(f"Ryoku manages {path}. Check ryoku owner before continuing.")


def replace(path, content):
    path.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(dir=path.parent, delete=False) as temp:
        temp.write(content)
    Path(temp.name).replace(path)


def restore(backup):
    backup = backup.resolve()
    if backup.parent != HOME / ".local/state/sp-ryoku" or not backup.name.startswith("backup-"):
        raise SystemExit("Use the backup directory printed at installation.")
    manifest = json.loads((backup / "files.json").read_text())
    for name, existed in manifest.items():
        check(HOME / name)
        original = backup / "original" / name
        if existed and (not original.is_file() or original.resolve() != original):
            raise SystemExit(f"Missing or invalid backup file: {name}")
    for name, existed in manifest.items():
        if existed:
            (HOME / name).parent.mkdir(parents=True, exist_ok=True)
    for name, existed in manifest.items():
        path = HOME / name
        if existed:
            shutil.copy2(backup / "original" / name, path)
        else:
            path.unlink(missing_ok=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    action = parser.add_mutually_exclusive_group()
    action.add_argument("--apply", action="store_true", help="install after backing up existing files")
    action.add_argument("--restore", type=Path, help="undo a file installation from its backup")
    parser.add_argument("--hyprland", action="store_true", help="replace user.lua with the two window rules")
    args = parser.parse_args()
    if os.geteuid() == 0:
        raise SystemExit("Run as your desktop user without sudo.")
    if args.restore:
        restore(args.restore)
        print("Restored files. Reopen apps or log back in.")
        return
    if not shutil.which("ryoku") or not (CONFIG / "ryoku").is_dir():
        raise SystemExit("Install Ryoku and log in once first.")
    files = plan(args)
    validate(files)
    changes = {path: data for path, data in files.items() if not path.exists() or path.read_bytes() != data}
    for path in changes:
        print("Replace" if path.exists() else "Create", path)
    if not changes:
        print("All selected files already match.")
        return
    if not args.apply:
        print("Preview only. Repeat with --apply to install.")
        return
    state = HOME / ".local/state/sp-ryoku"
    check(state / "backup")
    state.mkdir(parents=True, exist_ok=True)
    backup = Path(tempfile.mkdtemp(prefix="backup-", dir=state))
    manifest = {}
    for path in changes:
        name = str(path.relative_to(HOME))
        manifest[name] = path.exists()
        if path.exists():
            original = backup / "original" / name
            original.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(path, original)
    (backup / "files.json").write_text(json.dumps(manifest, indent=2))
    print(f"Backup saved at {backup}")
    try:
        for path, data in changes.items():
            replace(path, data)
    except OSError:
        restore(backup)
        raise
    print("Select Iris, Fu-Hua-Taixu and the wallpaper in Ryoku Settings. See README.md.")


if __name__ == "__main__":
    main()
