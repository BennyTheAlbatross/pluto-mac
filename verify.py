"""Smoke test in a disposable staged home, without loading any desktop services."""
from pathlib import Path
import os, plistlib, subprocess, tempfile, json
root=Path(__file__).resolve().parent
os.chdir(root)
with tempfile.TemporaryDirectory() as tmp:
    home=Path(tmp).resolve()
    subprocess.run(['python3','restore.py','--stage',str(home)],check=True)
    p=home/'.config/pluto-mac'
    for f in home.rglob('*'):
        if not f.is_file():continue
        if f.suffix=='.py' or f==p/'desktop':compile(f.read_text(),str(f),'exec')
        if f.suffix=='.sh' or b'bash' in f.open('rb').read(40).split(b'\n')[0]:
            subprocess.run(['bash','-n',f],check=True)
    bindings=(home/'.config/skhd/skhdrc').read_text().splitlines()
    for key,command in {
        'cmd - f':'$HOME/.local/bin/yabai -m window --toggle zoom-fullscreen',
        'cmd - return':'open -na Ghostty',
        'cmd + shift - return':'open -a "Brave Browser"',
        'cmd + shift - space':'$HOME/.local/bin/menu.sh',
        'alt - space':'open -a Raycast',
    }.items():
        assert [line for line in bindings if line.startswith(key+' : ')]==[key+' : '+command],key
    for mods in ['cmd + shift','cmd + ctrl + shift']:
        for digit in '345':
            assert not any(line.startswith(f'{mods} - {digit} :') for line in bindings)
    agents=list((home/'Library/LaunchAgents').glob('*.plist'))
    assert len(agents)==3
    for f in agents:
        data=plistlib.loads(f.read_bytes())
        executable=Path(data['ProgramArguments'][0])
        assert executable.parent==p and os.access(executable,os.X_OK)
    assert len(list((home/'Pictures/omarchy-themes/pluto-neon').glob('*.png')))==10
    assert (home/'.config/sketchybar/sketchybarrc').read_bytes()==(p/'bar').read_bytes()
    for f in ['hotspot/sketchybar','carry','sky','desktop','mission','register-fit','register-cleanup']:
        assert os.access(p/f,os.X_OK),f
    for f in ['skhd','yabai','omarchy-planner','omarchy-vpn','menu.sh']:
        assert os.access(home/'.local/bin'/f,os.X_OK),f
    assert len(list((home/'.local/share/omarchy-mac/themes').glob('*')))==1
    json.loads((home/'.local/share/omarchy-mac/menu.jsonc').read_text())
    print('Staged desktop checks passed')
