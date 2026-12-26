#!/usr/bin/env bash
set -eu
umask 077
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
export LIBVA_DRIVER_NAME=nvidia NVD_BACKEND=direct MOZ_ENABLE_WAYLAND=1
unset MOZ_DISABLE_RDD_SANDBOX
ffmpeg -loglevel error -f lavfi -i testsrc2=size=1280x720:rate=30 -t 2 -c:v libvpx-vp9 -deadline realtime -cpu-used 8 "$work/test.webm"
mkdir "$work/profile"
for pref in media.hardware-video-decoding.force-enabled media.hardware-video-decoding-vulkan.{enabled,force-enabled,prefer-system-ffmpeg}; do
 printf 'user_pref("%s", true);\n' "$pref"
done > "$work/profile/user.js"
ffmpeg -loglevel error -f lavfi -i testsrc2=size=1280x720:rate=30 -t 2 -c:v libsvtav1 -preset 11 "$work/av1.mp4" 2>"$work/encode" || { tail "$work/encode"; exit 1; }
report=$(mktemp -d "$HOME/Downloads/zen-video-XXXXXXXX")
echo "Private diagnostic files in $report"
for clip in av1.mp4 test.webm; do
 echo "Testing $clip. Keep the moving video visible for 15 seconds, then close the test window."
 echo "<title>$clip</title><h2>$clip</h2><video autoplay muted loop controls width='85%' src='$clip'></video>" > "$work/$clip.html"
 log="$report/$clip.log"
 gpu="$report/$clip.csv"
 nvidia-smi --query-gpu=utilization.decoder --format=csv,noheader,nounits -lms 500 >"$gpu" 2>&1 &
 monitor=$!
 MOZ_LOG=PlatformDecoderModule:5,FFmpegVideo:5,FFmpeg:5,Dmabuf:4 NVD_LOG=1 zen-browser -no-remote -profile "$work/profile" "file://$work/$clip.html" >"$log" 2>&1 || echo "Zen exited with an error"
 kill "$monitor" 2>/dev/null || true
 wait "$monitor" 2>/dev/null || true
 awk '/^[[:space:]]*[0-9]+[[:space:]]*$/ {n++; if ($1+0>peak) peak=$1+0}
 END {if(n) printf "GPU-wide decoder peak %d%% over %d samples\n",peak,n; else print "GPU counter unavailable"}' "$gpu"
 awk '{
 sub(/^.*\]: [A-Z]\/[A-Za-z]+ /,"")
 if (/IsHardwareAccelerated=|Vulkan FFmpeg init successful|VA-API FFmpeg init successful|vaInitialize failed|Initialising Vulkan/) {
 if(!seen[$0]++) print substr($0,1,200); hits++; next}
 if (tolower($0) ~ /vulkan|va-api|vaapi|ffmpegvideo|decoder init|sandbox detected/ && !seen[$0]++ && other++<8) print substr($0,1,200)
 } END {print "Log lines:",NR; if(!hits) print "No explicit decoder verdict. Inconclusive."}' "$log"
done
