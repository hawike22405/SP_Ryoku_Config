#!/usr/bin/env bash
set -eu
umask 077
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
export LIBVA_DRIVER_NAME=nvidia NVD_BACKEND=direct MOZ_ENABLE_WAYLAND=1
unset MOZ_DISABLE_RDD_SANDBOX
mkdir "$work/profile"
for pref in media.hardware-video-decoding.force-enabled media.hardware-video-decoding-vulkan.{enabled,force-enabled,prefer-system-ffmpeg}; do
 printf 'user_pref("%s", true);\n' "$pref"
done > "$work/profile/user.js"
cd "$(dirname "$0")/zen-4k"
echo "Play both clips one at a time. Note the dropped frames, then close the test window."
MOZ_LOG=FFmpegVideo:5 zen-browser -no-remote -profile "$work/profile" "file://$PWD/index.html" 2>"$work/log" || echo 'Zen exited with an error'
grep -E 'MIME video/|IsHardwareAccelerated=|Vulkan FFmpeg init successful' "$work/log" | cut -c1-180 | tail -20 || true
