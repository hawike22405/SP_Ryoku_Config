#!/usr/bin/env bash
set -eu
umask 077
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
export LIBVA_DRIVER_NAME=nvidia NVD_BACKEND=direct MOZ_ENABLE_WAYLAND=1
unset MOZ_DISABLE_RDD_SANDBOX
ffmpeg -loglevel error -f lavfi -i testsrc2=size=1280x720:rate=30 -t 2 -c:v libvpx-vp9 -deadline realtime -cpu-used 8 "$work/test.webm"
echo "Testing VP9 through NVIDIA VA-API"
ffmpeg -loglevel error -xerror -init_hw_device vaapi=gpu:/dev/dri/renderD128 -hwaccel vaapi -hwaccel_device gpu -hwaccel_output_format vaapi -i "$work/test.webm" -vf 'hwdownload,format=nv12' -f null - || { echo "VA-API test failed. Stopping before Zen."; exit 1; }
echo "VP9 VA-API passed. Opening a temporary Zen profile. Close the test window to finish."
mkdir "$work/profile"
echo 'user_pref("media.hardware-video-decoding.force-enabled", true);' > "$work/profile/user.js"
echo '<video autoplay muted loop controls width="90%" src="test.webm"></video>' > "$work/test.html"
echo "Keep the test video visible and playing for 15 seconds, then close the temporary window."
MOZ_LOG=PlatformDecoderModule:5,FFmpegVideo:5,FFmpeg:5,Dmabuf:4 NVD_LOG=1 zen-browser -no-remote -profile "$work/profile" "file://$work/test.html" 2>"$work/log" || echo "Zen exited with an error"
awk '
/VA-API frame pts=/ {frames++; next}
/VA-API FFmpeg init successful/ {success++}
/VA-API|VAAPI|vaapitest|IsHardwareAccelerated|libva error|cuInit|vaInitialize|Failed to open.*dri|FFmpeg decoder init successful/ {
  line=$0
  sub(/^.*\]: [A-Z]\/[A-Za-z]+ /,"",line)
  if (!seen[line]++ && count++<24) print substr(line,1,240)
}
END {
 print "Zen VA-API initializations:",success+0
 print "Zen VA-API frame log entries:",frames+0
 if (frames) print "Zen logged hardware-decoded frames in the temporary profile."
 else print "No VA-API frames logged. Hardware decoding remains unconfirmed."
}' "$work/log"
