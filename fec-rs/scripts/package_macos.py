#!/usr/bin/env python3
"""Assemble l’application locale après cargo build --release --features desktop."""
from pathlib import Path
import argparse, plistlib, shutil, subprocess
parser=argparse.ArgumentParser()
parser.add_argument('--universal',action='store_true',help='Réunit les exécutables ARM64 et Intel déjà compilés')
args=parser.parse_args()
root=Path(__file__).resolve().parents[1]
app=root.parent/'dist'/'FEC Libre.app'
macos=app/'Contents/MacOS'; resources=app/'Contents/Resources'
macos.mkdir(parents=True,exist_ok=True);resources.mkdir(parents=True,exist_ok=True)
binary=macos/'fec-libre-gui'
if args.universal:
    subprocess.run(['lipo','-create',str(root/'target/release/fec-libre-gui'),str(root/'target/x86_64-apple-darwin/release/fec-libre-gui'),'-output',str(binary)],check=True)
else:
    shutil.copyfile(root/'target/release/fec-libre-gui',binary)
binary.chmod(0o755)
info={'CFBundleName':'FEC Libre','CFBundleDisplayName':'FEC Libre','CFBundleIdentifier':'fr.fec-libre.desktop','CFBundleExecutable':'fec-libre-gui','CFBundlePackageType':'APPL','CFBundleShortVersionString':'0.4.1','CFBundleVersion':'5','LSMinimumSystemVersion':'11.0','NSHighResolutionCapable':True,'NSPrincipalClass':'NSApplication'}
with (app/'Contents/Info.plist').open('wb') as f:plistlib.dump(info,f)
shutil.copytree(root/'assets/fonts', resources/'fonts', dirs_exist_ok=True)
for name in ['LICENSE','LICENSE.fr.txt','NOTICE']:
    shutil.copyfile(root/name,resources/name)
if (root/'third-party-licenses').exists():shutil.copytree(root/'third-party-licenses',resources/'third-party-licenses',dirs_exist_ok=True)
subprocess.run(['codesign','--force','--sign','-',str(app)],check=True)
subprocess.run(['codesign','--verify','--deep','--strict',str(app)],check=True)
print(app)
