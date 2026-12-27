#!/bin/bash
set -eu
cd "$(dirname "$0")"
units="$HOME/.config/systemd/user"
cargo build --locked --release --manifest-path ../Cargo.toml --target-dir ../target --bin arch-setup-backup
install -Dm700 ../target/release/arch-setup-backup "$HOME/.local/bin/arch-setup-backup"
mkdir -p "$units"
install -m600 arch-setup-backup.{service,timer} "$units/"
mkdir -p "$units/timers.target.wants"
link="$units/timers.target.wants/arch-setup-backup.timer"
if [[ ! -e "$link" ]]; then ln -s ../arch-setup-backup.timer "$link"; fi
systemctl --user daemon-reload
systemctl --user start arch-setup-backup.timer
systemctl --user is-active arch-setup-backup.timer
