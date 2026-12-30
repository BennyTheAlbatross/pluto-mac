#!/usr/bin/env python3
"""Stage a Pluto home or install it explicitly. Never starts services."""
from pathlib import Path
import shutil, argparse, plistlib, tempfile, os
root=Path(__file__).resolve().parent
p=argparse.ArgumentParser()
group=p.add_mutually_exclusive_group(required=True)
group.add_argument('--stage',type=Path)
group.add_argument('--install',action='store_true')
p.add_argument("--tools-dir",type=Path,default=root/"build")
args=p.parse_args()
home=Path.home() if args.install else args.stage.resolve()
if args.stage and home.exists() and any(home.iterdir()):
    p.error("Choose an empty staging directory")
def files(folder):
    return {f.relative_to(folder):f for f in folder.rglob('*') if f.is_file() or f.is_symlink()}
items=files(root/'home')
binpath=Path('.local/bin')
cfg=Path('.config/pluto-mac')
if binpath/'yabai' not in items:
    for name in ['yabai','skhd']:
        exe=args.tools_dir/name
        if not exe.is_file(): p.error('Missing '+name+' — run ./build.sh')
        items[binpath/name]=exe.resolve()
    for name in ['omarchy-planner','omarchy-vpn','omarchy-quit-app']:
        items[binpath/name]=root/'build'/name
    for name in ['PlutoWrap','PlutoStars','carry','sky','hotspot/sketchybar']:
        items[cfg/name]=root/'build'/Path(name).name
    items[Path('.local/share/omarchy-mac/OmarchyPicker.app/Contents/MacOS/omarchy-picker')]=root/'build/omarchy-picker'
    mouse=Path('/Applications/Mousecape.app/Contents/MacOS/mousecloak')
    if mouse.is_file(): items[Path('.config/omarchy-cursor/mousecloak')]=mouse
    else: print('Mousecloak unavailable. Cursor application is optional.')
items[Path('.config/sketchybar/sketchybarrc')]=items[cfg/'bar']
for file in (root/'launchd').glob('*.plist'):
    items[Path('Library/LaunchAgents')/file.name]=file
for rel,src in items.items():
    if not src.exists():p.error('Missing '+str(src)+' — run ./build.sh')
    if not (home/rel).parent.resolve().is_relative_to(home.resolve()):p.error('External path '+str(rel))
    if (home/rel).is_dir():p.error('Directory collision '+str(rel))
backup=Path(tempfile.mkdtemp(prefix='pluto-backup-',dir=home)) if args.install else None
if backup:print('Previous files saved in',backup)
def copy(src,dst):
    dst.parent.mkdir(parents=True,exist_ok=True)
    if src.is_symlink():dst.symlink_to(os.readlink(src))
    else:shutil.copy2(src,dst)
for rel,src in items.items():
    dst=home/rel
    if dst.exists() or dst.is_symlink():
        copy(dst,backup/rel)
    dst.parent.mkdir(parents=True,exist_ok=True)
    with tempfile.TemporaryDirectory(dir=dst.parent) as tmp:
        f=Path(tmp)/'new'
        if src.parent==root/'launchd':
            data=plistlib.loads(src.read_bytes())
            def expand(v):
                if isinstance(v,str):return v.replace('__HOME__',str(home))
                if isinstance(v,list):return [expand(i) for i in v]
                if isinstance(v,dict):return {k:expand(i) for k,i in v.items()}
                return v
            f.write_bytes(plistlib.dumps(expand(data)))
        else:copy(src,f)
        f.replace(dst)
print('Installed',len(items),'files in',home)
