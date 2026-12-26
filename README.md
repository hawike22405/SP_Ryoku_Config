# SP_Ryoku_Config

Selected settings from my Ryoku Hyperion desktop. Changes are proposed through pull requests for manual review.

## Desktop preview

[![Iris desktop with the rainy city wallpaper, dock and audio visualizer](demos/desktop.png)](demos/desktop.png)

[Watch the 51-second desktop walkthrough](demos/walkthrough.mp4) · [Ryoku Settings and the Ruby Halo card](demos/settings.png) · [Iris control center](demos/controls.png)

## Download and install

Start with Ryoku Hyperion 2.1, Rust 1.89 or newer with Cargo and a regular desktop account. Sign in once so Ryoku creates its configuration. Use a terminal in that session without sudo.

```bash
git clone --depth 1 https://github.com/hawike22405/SP_Ryoku_Config.git
cd SP_Ryoku_Config
cargo run --release --locked --
```

For a download without Git, choose **Code → Download ZIP**, extract the archive and open a terminal in the extracted folder. Run `cargo run --release --locked --` there. The full download includes animated wallpapers and video samples.

The preview lists each file the installer will create or replace. To proceed, run

```bash
cargo run --release --locked -- --apply
```

The installer copies the Fu-Hua-Taixu cursor, the Gojo and black cat wallpaper, three EasyEffects output presets, the Fastfetch logo and layout, and Kitty preferences. It backs up replaced files and prints a backup directory. Save that path. Reopen Kitty and EasyEffects after installation.

### Match the preview

1. Open **Ryoku Settings** with **Super + comma**. Under **Desktop → Bar**, select **Iris**. Install Iris through Ryostore first if needed. Set the bar and dock to auto-hide. Open the dock editor with **Super + Shift + D**.
2. Search Settings for **cursor** and select **Fu-Hua-Taixu** at size **26**. Press **Super + W** and choose the Gojo and black cat video from `~/Pictures/Wallpapers/`. Other wallpapers are available in [the repository](home/Pictures/Wallpapers/).
3. Open **Card Studio** and import [Ruby Halo Hover](Logos/Ruby-Halo-Hover.ryokuproject) for the card shown in the Settings screenshot.
4. In EasyEffects, choose **Output → Presets** and select a preset for your headphones. For the Ryoku equalizer, choose **Custom** and set the ten bands in order to **4, 3, 3, 2, 4, 4, 0, 0, 1, 4**. The [saved EQ](configs/ryoku/equalizer.json) shows the current values.

### Optional Hyprland rules

Preview with `cargo run --release --locked -- --hyprland`. To include the Kitty opacity and Nautilus tiling rules, run `cargo run --release --locked -- --apply --hyprland`. This replaces your existing `~/.config/hypr/user.lua` with those two rules. To retain your own rules, copy the two window rule blocks from [user.lua](configs/hypr/user.lua) manually. Log out and back in to load the changes.

### Undo the installation

Use the exact backup path printed by the installer. Replace `backup-EXAMPLE` below with its directory name.

```bash
cargo run --release --locked -- --restore "$HOME/.local/state/sp-ryoku/backup-EXAMPLE"
```

This restores replaced files and removes files created by that run. Save any later edits first. Reverse manual Settings choices in the same panels.

## Hardware and desktop

| Component | Configuration |
| --- | --- |
| Laptop | Lenovo LOQ 15ARP9 |
| CPU | AMD Ryzen 5 7235HS · 4 cores, 8 threads |
| Graphics | NVIDIA GeForce RTX 3050 Laptop GPU · 6 GB |
| RAM | 15.3 GiB visible to Linux |
| Storage | WD PC SN5000S · 512 GB NVMe |
| Internal display | 1920 × 1080 · 144 Hz · 125% scale |
| Desktop | Ryoku 2.1.0 · Hyprland · Iris (Shima) |
| Kernel at setup | Linux 7.4.0-3-cachyos |
| Audio | PipeWire · WirePlumber · EasyEffects |

## Using these settings

Compare individual files under `configs/` with their counterparts under `~/.config/`. Back up your own settings first. Use Ryoku Settings for generated preferences and select your own display and audio devices. For shell customizations check `ryoku owner` before applying an override.

## Privacy

This is a public settings collection. The private recovery backup stays local. Browser login data, sessions, user profiles and private backup history are excluded. Review a change before adding new settings to the automatic export.

## Custom Rust tools

Cargo downloads locked dependencies on the first build. Keep the checkout together because the installer reads its assets from the source folder. Run `cargo build --release --locked --bins` to build all the tools. The installer only applies the settings listed above. It leaves system services, Ryoku modules, Zen and authentication alone.

- Preview the optional private backup with `target/release/arch-setup-backup --check` after placing the backup in `~/Downloads/Arch Setup`. Run `bash Automation/install.sh` from that folder to install the daily backup. Keep the resulting mirror private.
- The cursor services expect the compiled `ryoku-cursor-sync` and `ryoku-cursor-watch` binaries in `~/.local/bin`. Copy both there before enabling those units.
- Use `target/release/iris-persist check` for a read-only compatibility check. The diagnostic patch and Howdy helper are optional recovery tools. Leave them disabled on a working desktop. The system guard and the user watcher target different Iris copies.
- Existing Python backups with `files.json` can be restored with the Rust installer. Keep Python installed for upstream modules that still require it.

### Keep Iris Wi-Fi scrolling after a reload

If the Iris Wi-Fi panel stops at eight networks, run these commands from the checkout as your desktop user after activating Iris.

```bash
cargo build --release --locked --bin iris-watch
./target/release/iris-watch
systemctl --user is-active iris-wifi-scroll.path
```

The Rust helper backs up a recognized original beside the runtime file as `IrisNetworkList.qml.before-scroll`. A startup hook checks the list before the shell starts. A user path unit watches the parent directory and waits two seconds after Ryoku replaces the unpacked Iris copy. Neither hook restarts the shell. Unknown revisions are skipped. The system guard watches a separate packaged copy.

If the panel was already open, run `ryoku reload` once and reopen Wi-Fi. Test with enough networks to overflow the panel. To stop future checks and remove the matching drop-ins, run `./target/release/iris-watch --disable`. This leaves the current runtime list in place until Ryoku rebuilds it.
