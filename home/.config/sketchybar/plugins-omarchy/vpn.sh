#!/bin/bash
if [[ "${1:-}" == open ]]; then
    "$HOME/.local/bin/omarchy-vpn" </dev/null >/dev/null 2>&1 &
    exit
fi

source "$HOME/.config/sketchybar/theme.sh" 2>/dev/null
exec /usr/bin/python3 "$(dirname "$0")/vpn_menu.py" "$@"
