#!/bin/sh
# Source from sketchybarrc after setting its item defaults.
planner_widget="${XDG_CONFIG_HOME:-$HOME/.config}/sketchybar/plugins-omarchy/planner"
sketchybar --add item omarchy_planner right \
    --set omarchy_planner icon="▣" label="Planner" \
        click_script="\"$planner_widget/open.sh\""
unset planner_widget

# A running planner holds its own lock; this returns immediately on bar reloads.
"$HOME/.local/bin/omarchy-planner" start </dev/null >/dev/null 2>&1 &
