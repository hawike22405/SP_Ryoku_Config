#!/usr/bin/env bash
export LC_ALL=C
iface=wlan0
gateway=$(ip -4 route show default dev "$iface" | awk '/via/{print $3;exit}')
if [[ -z $gateway ]]; then echo 'No Wi-Fi IPv4 gateway found.'; exit 1; fi
iw dev "$iface" get power_save
iw dev "$iface" link | grep -E 'freq:|signal:|bitrate:'
echo 'Testing Wi-Fi gateway latency for 30 seconds'
ping -n -q -c 30 -W 2 "$gateway" | tail -2
iw dev "$iface" link | grep -E 'freq:|signal:|bitrate:'
