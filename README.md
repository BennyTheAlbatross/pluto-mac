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
| ⌘ F | Fill the desktop or restore the tile (overrides Find) |
| ⌃ ⌘ F | Native macOS full screen in supported apps |
| ⌘ Return | New Ghostty window |
| ⌘ ⇧ Return | Brave |
| ⌘ ⇧ Space | Pluto menu |
| ⌥ Space | Raycast |
| ⌥ 1–0 | Open or create desktop 1–10 |
| ⌥ ⇧ Number | Move the selected window and follow it |
| ⌥ ⌃ ⇧ Number | Send the selected window and return |
| ⌥ Tab / ⌥ ⇧ Tab | Next / previous Space |
| ⌃ ⌥ ⇧ ⌘ P | Planner |
| ⌘ drag / right-drag | Move / resize |

[All shortcuts](home/.config/pluto-mac/Keys.txt) · [skhd bindings](home/.config/skhd/skhdrc) · [yabai rules](home/.config/yabai/yabairc)

### Moving between desktops

Open the destination first. On macOS 27.3 Pluto skips the [rejected yabai move](https://github.com/asmvik/yabai/issues/2853). On other versions it tries yabai first and checks the window ID. The [carry helper](home/.config/pluto-mac/carry.m) briefly holds the title bar and uses native Control–Left/Right. Release the shortcut and keep the pointer still. Send slides back after the window arrives. Neither command opens Mission Control for the transfer.

Enable both Move left/right a space shortcuts under Keyboard → Keyboard Shortcuts → Mission Control. The helper needs Accessibility and event posting permission. It targets one display and normal desktops with no full-screen app in between. Very narrow windows, custom title bars and apps with no draggable top strip may fail. Creating and closing desktops can still briefly show Mission Control. No SIP changes or scripting addition are required.

When upgrading, rebuild and install the new helper alongside the desktop script. After setup, run `python3 tests/moves.py 8 9` on an idle desktop, substituting two other occupied desktop numbers. The test opens two disposable windows and exercises the actual shortcuts, so expect desktop switches.

## Baseline and credits

The build verifies the archive and executable for yabai 7.1.25. The tree includes [skhd 0.3.9](source/skhd/LICENSE.txt), a modified [SketchyBar 2.24.1](home/.config/pluto-mac/hotspot/LICENSE.md), [swipe monitor sources](home/.config/pluto-mac/wrap-source/LICENSE) and [Omarchy Mac](https://github.com/mattvv/omarchy-mac) adaptations under their [original license](source/Omarchy-LICENSE). Minimalistic v5 Lady Blue cursor art is credited to SkyeO84 in the cape. Third-party components retain their own terms.

Run `python3 verify.py` after building. To check the apps, run `cargo test --locked --manifest-path source/planner/Cargo.toml` and repeat for `source/vpn`.
