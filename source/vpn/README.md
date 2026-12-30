# Omarchy VPN

A small macOS VPN dropdown for SketchyBar. It reads the Omarchy theme from
`~/.config/sketchybar/theme.sh` while open. Set `OMARCHY_VPN_THEME` to use
another palette file.

Build with Rust 1.89 or later using `cargo build --release --locked`. Install
`target/release/omarchy-vpn` in `~/.local/bin` and launch it from the SketchyBar
`vpn` item's click script. Escape or clicking away closes the panel.

The panel lists enabled macOS VPN services, offers Tailscale account switching
when multiple accounts are configured, and delegates the Corporate VPN Europe
toggle to the local shortcut named **Toggle Corporate VPN Europe**.
