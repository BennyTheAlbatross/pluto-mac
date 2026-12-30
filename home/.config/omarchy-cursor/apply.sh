#!/bin/sh
set -eu
root="$HOME/.config/omarchy-cursor"
palette="$HOME/.config/sketchybar/theme.sh"
accent=$(sed -nE 's/^export ACCENT=0x[[:xdigit:]]{2}([[:xdigit:]]{6})$/\1/p' "$palette" | tr 'A-F' 'a-f')
cape="$root/capes/$accent.cape"
if [ ! -f "$cape" ]; then
    cape="$root/capes/lady-blue.cape"
fi
[ -x "$root/mousecloak" ] || exit 0
exec "$root/mousecloak" --apply "$cape"
