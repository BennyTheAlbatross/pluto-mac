#!/bin/sh
now_playing="$PLUGIN_DIR/now-playing/update.py"
sketchybar --add item now_playing left \
    --set now_playing drawing=off updates=on update_freq=5 \
        icon.color="$ACCENT" label.color="$FG" \
        script="\"$now_playing\"" click_script="\"$now_playing\" --toggle" \
    --subscribe now_playing system_woke
unset now_playing
