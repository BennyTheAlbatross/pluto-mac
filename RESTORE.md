# Pluto desktop restore

This snapshot targets an Apple Silicon Mac with Homebrew at /opt/homebrew.
Install the packages in Brewfile. On a matching Mac the private archive
already has the working executables, so skip the build. In a Git checkout
run ./build.sh first. Keep the .config and .local directories inside home.

Preview with python3 restore.py --stage /tmp/pluto-preview (use an empty path).
To apply, quit other window managers and background bar services, then run
python3 restore.py --install. Existing files are backed up in a new
pluto-backup-* directory in your home. Source and launch agent paths adapt
to your home. This doesn't remove unrelated files, old themes or data.
Review mac-settings.sh, then run ./mac-settings.sh --apply if desired.

Allow Accessibility for yabai and skhd, Input Monitoring for skhd, and
Automation for System Events when prompted. Permissions do not travel with
the archive. Enable horizontal full-screen app swipes in Trackpad settings.
Leave the top-left Hot Corner unassigned. Log out and back in. Hold the
pointer inside the top-left 12 points for about 0.2 seconds to expose
the Apple menu. Move away to restore the custom bar.

For rollback, create ~/.config/pluto-mac/disabled and unload local.pluto.desktop,
local.pluto.wrap and local.pluto.stars with launchctl bootout gui/$(id -u)/LABEL.
Remove the three installed LaunchAgents if new, restore the backed up files
to the same paths and revert any changed menu and Dock preferences in
System Settings. Remove the disabled marker before starting Pluto again.
No SIP changes are needed. Planner records and login credentials stay local.
