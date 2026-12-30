# Pluto Mac

A single-display, keyboard-driven macOS desktop with a changing planetary backdrop. Built around yabai, skhd and a patched SketchyBar. The only bundled theme is **Pluto Neon**.

| Mercury | Earth | Pluto |
| --- | --- | --- |
| ![Mercury](home/Pictures/omarchy-themes/pluto-neon/mercury.png) | ![Earth](home/Pictures/omarchy-themes/pluto-neon/earth.png) | ![Pluto](home/Pictures/omarchy-themes/pluto-neon/pluto.png) |

## What runs at login

- [Pluto desktop](home/.config/pluto-mac/start) starts the window manager, square borders, planner, cursor and bar. It retries skhd independently if the login window holds secure keyboard input.
- [SketchyBar](home/.config/pluto-mac/bar) uses a 32-point strip with display-aware window padding. Hold the cursor in the **top-left corner** for 0.2 seconds to reveal the Apple menu. The [corner patch](home/.config/pluto-mac/hotspot/src/pluto_corner.h) restores the bar after you leave.
- [Spaces](home/.config/pluto-mac/desktop) use clickable numbers and remember their assignments while open. Unoccupied desktops close after a delay. [PlutoWrap](home/.config/pluto-mac/wrap-source) handles edge swipes. [PlutoStars](home/.config/pluto-mac/PlutoStars.m) draws the background.
- [Planner](source/planner/src) and [VPN](source/vpn/src) are built from Rust source. Calendar entries, notes, VPN profiles, tokens, logs and live Space IDs are excluded.

## Set up

Target environment is Apple Silicon, Homebrew in `/opt/homebrew`, Xcode Command Line Tools and a single display. This snapshot was taken on macOS 27.3.1. Private Apple frameworks can change between updates.

```sh
git clone https://github.com/BennyTheAlbatross/pluto-mac.git
cd pluto-mac
brew bundle --file=Brewfile
./build.sh
python3 restore.py --stage /tmp/pluto-preview
```

Review the preview and [restore instructions](RESTORE.md). Install Mousecape in Applications before restoring if you want the Lady Blue pointer. The installer looks for its bundled mousecloak executable. Optional integrations include Raycast, Brave, Spotify, Tailscale, media-control, Codex and Claude Code. The AI widgets may query local CLI sessions and the Claude usage API using credentials already on the Mac. Review these plugins before enabling the bar on another machine.

```sh
python3 restore.py --install
./mac-settings.sh --apply
```

Approve the macOS permissions in the restore guide and log out and back in. Leave standalone Homebrew services for yabai, skhd, borders and SketchyBar stopped. The login agents manage them. Homebrew SketchyBar supplies the client executable used by plugins. The patched server runs from the Pluto folder.

## Everyday keys

| Shortcut | Action |
| --- | --- |
| ⌘ Return | New Ghostty window |
| ⌘ ⇧ Return | Brave |
| ⌘ ⇧ Space | Pluto menu |
| ⌥ Space | Raycast |
| ⌥ 1–0 | Open or create desktop 1–10 |
| ⌥ Tab / ⌥ ⇧ Tab | Next / previous Space |
| ⌃ ⌥ ⇧ ⌘ P | Planner |
| ⌘ drag / right-drag | Move / resize |

[All shortcuts](home/.config/pluto-mac/Keys.txt) · [skhd bindings](home/.config/skhd/skhdrc) · [yabai rules](home/.config/yabai/yabairc)

**Known limitation.** Moving a window between existing Spaces can fail on this macOS version. Pluto checks the result and leaves the animated drag fallback disabled. Mission Control may briefly appear when desktops are created or closed. The hotspot and dynamic desktop creation are designed for one display. This setup does not change SIP or install a scripting addition.

## Baseline and credits

The build verifies the archive and executable for yabai 7.1.25. The tree includes [skhd 0.3.9](source/skhd/LICENSE.txt), a modified [SketchyBar 2.24.1](home/.config/pluto-mac/hotspot/LICENSE.md), [swipe monitor sources](home/.config/pluto-mac/wrap-source/LICENSE) and [Omarchy Mac](https://github.com/mattvv/omarchy-mac) adaptations under their [original license](source/Omarchy-LICENSE). Minimalistic v5 Lady Blue cursor art is credited to SkyeO84 in the cape. Third-party components retain their own terms.

Run `python3 verify.py` after building. To check the apps, run `cargo test --locked --manifest-path source/planner/Cargo.toml` and repeat for `source/vpn`.
