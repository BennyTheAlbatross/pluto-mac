#!/usr/bin/env bash
for i in volume battery wifi cpu memory clock bluetooth ai display theme vpn; do
  [[ $i == ${1:-} ]] && continue
  sketchybar --set $i popup.drawing=off 2>/dev/null
done
