#!/bin/bash
set -eu
# Only the settings that matter for the menu, Dock and Space ordering.
if [[ ${1:-} != --apply ]]; then
 echo "Pass --apply to hide the menu bar and Dock, and keep Spaces in order."
 exit 0
fi
defaults write -g _HIHideMenuBar -bool true
defaults write -g AppleMenuBarVisibleInFullscreen -bool false
defaults write com.apple.dock mru-spaces -bool false
defaults write com.apple.dock autohide -bool true
echo 'Log out and back in when ready.'
