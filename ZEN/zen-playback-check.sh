#!/usr/bin/env bash
echo "Keep a 2160p YouTube video playing in Zen. Pause other players."
iw dev wlan0 link | grep -E 'signal:|bitrate:|freq:'
tc qdisc show dev wlan0
for pid in $(pgrep -u "$UID" -f '^/opt/zen-browser-bin/.*(-contentproc|zen)' ); do
  if grep -qsE 'nvidia_drv_video|libnvcuvid' "/proc/$pid/maps"; then
    echo "Zen PID $pid loaded NVIDIA video libraries"
  fi
done
echo "GPU-wide samples over 15 seconds. Zero decoder use alone is inconclusive."
timeout 16 nvidia-smi --query-gpu=timestamp,utilization.decoder,utilization.gpu,temperature.gpu --format=csv -l 1
if [[ $? == 124 ]]; then exit 0; fi
