#!/usr/bin/python3
import json
import os
from pathlib import Path
import re
import shlex
import subprocess
import sys

BAR = "/opt/homebrew/bin/sketchybar"
SCUTIL = "/usr/sbin/scutil"
TAILSCALE = "/usr/local/bin/tailscale"
PLUGIN = Path(__file__).resolve().parent
VPN_SETTINGS = "x-apple.systempreferences:com.apple.NetworkExtensionSettingsUI.NESettingsUIExtension"
EUROPE_SHORTCUT = "Toggle Corporate VPN Europe"
PROFILE_ID = re.compile(r"[A-Za-z0-9_-]+\Z")
SERVICE = re.compile(r'\*\s+\(([^)]+)\)\s+([\da-fA-F-]{36})\s+.*?"(.*)"\s+\[(.*)\]')


def run(*args):
    return subprocess.run(args, capture_output=True, text=True, timeout=8,
                          env={**os.environ, "TAILSCALE_BE_CLI": "1"}, check=True).stdout


def services():
    return [m.groups() for m in map(SERVICE.search, run(SCUTIL, "--nc", "list").splitlines()) if m]


def accounts():
    try:
        profiles = json.loads(run(TAILSCALE, "switch", "--list", "--json"))
        if isinstance(profiles, list):
            return [p for p in profiles if isinstance(p, dict) and PROFILE_ID.fullmatch(str(p.get("id", "")))]
    except (OSError, ValueError, subprocess.SubprocessError):
        pass
    return []


def refresh():
    active = any(status == "Connected" for status, *_ in services())
    run(BAR, "--set", "vpn", "label=VPN on" if active else "label=VPN",
        f"icon.color={os.getenv('ACCENT' if active else 'MUTED', '0xff798186')}")


def render():
    subprocess.run([PLUGIN / "popup_close.sh", "vpn"], check=False)
    run(BAR, "--remove", r"/^vpn\.entry\..*/")
    args = []

    def row(name, label, *action):
        item = f"vpn.entry.{name}"
        args.extend(["--add", "item", item, "popup.vpn", "--set", item,
                     "icon.drawing=off", f"label={label}", "label.width=265",
                     "label.padding_left=12",
                     f"click_script={shlex.join([str(PLUGIN / 'vpn.sh'), *action])}"])

    configured = services()
    for status, service_id, name, _ in configured:
        row(service_id, f"{name} · {status.lower()}", "toggle", service_id)
    if any("tailscale" in kind.lower() for _, _, _, kind in configured):
        profiles = accounts()
        if len(profiles) > 1:
            for profile in profiles:
                name = profile.get("nickname") or profile.get("tailnet") or profile["id"]
                prefix = "✓" if profile.get("selected") else "→"
                row("ts_" + profile["id"], f"{prefix} {name}", "account", profile["id"])
    row("corporate_europe", "Corporate VPN Europe", "corporate-europe")
    row("settings", "VPN Settings…", "settings")
    run(BAR, *args, "--set", "vpn", "popup.drawing=toggle")


def main():
    action, *values = sys.argv[1:] or ["status"]
    if os.environ.get("SENDER") == "mouse.exited.global":
        run(BAR, "--set", "vpn", "popup.drawing=off")
    elif action == "status":
        refresh()
    elif action == "menu":
        render()
    elif action == "settings":
        run(BAR, "--set", "vpn", "popup.drawing=off")
        run("/usr/bin/open", VPN_SETTINGS)
    elif action == "corporate-europe":
        run(BAR, "--set", "vpn", "popup.drawing=off")
        run("/usr/bin/shortcuts", "run", EUROPE_SHORTCUT)
        refresh()
    elif action == "account" and len(values) == 1 and any(a["id"] == values[0] for a in accounts()):
        run(TAILSCALE, "switch", values[0])
        run(BAR, "--set", "vpn", "popup.drawing=off")
        refresh()
    elif action == "toggle" and len(values) == 1:
        for status, service_id, _, kind in services():
            if service_id != values[0] or status not in ("Connected", "Disconnected"):
                continue
            connected = status == "Connected"
            if "tailscale" in kind.lower():
                run(TAILSCALE, "down" if connected else "up")
            else:
                run(SCUTIL, "--nc", "stop" if connected else "start", service_id)
            run(BAR, "--set", "vpn", "popup.drawing=off")
            refresh()
            break


if __name__ == "__main__":
    try:
        main()
    except (OSError, subprocess.SubprocessError):
        subprocess.run([BAR, "--set", "vpn", "label=VPN error"], check=False)
