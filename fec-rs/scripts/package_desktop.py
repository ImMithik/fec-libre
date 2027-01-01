#!/usr/bin/env python3
"""Package compiled Windows/Linux programs with notices, no platform-specific installer."""
import argparse, hashlib, json, shutil, tarfile, zipfile
from pathlib import Path
import tomllib
root=Path(__file__).resolve().parents[1]
p=argparse.ArgumentParser()
p.add_argument('--build-dir',type=Path,required=True)
p.add_argument('--output',type=Path,default=root.parent/'dist')
a=p.parse_args(); build=a.build_dir.resolve(); out=a.output.resolve(); out.mkdir(parents=True,exist_ok=True)
version=tomllib.loads((root/'Cargo.toml').read_text())['package']['version']
archives=[]
for platform in ['windows','linux']:
    name=f'FEC-Libre-{version}-{platform}-x86_64'
    folder=out/name; folder.mkdir(exist_ok=True)
    exe='.exe' if platform=='windows' else ''
    shutil.copy2(build/platform/f'fec-libre-gui{exe}',folder/f'FEC-Libre{exe}')
    shutil.copy2(build/platform/f'fec-libre{exe}',folder/f'fec-libre-cli{exe}')
    for license in ['LICENSE','LICENSE.fr.txt','NOTICE']:
        shutil.copy2(root/license,folder/license)
    shutil.copytree(root/'third-party-licenses',folder/'licences-dependances',dirs_exist_ok=True)
    shutil.copytree(root/'assets/fonts',folder/'polices',dirs_exist_ok=True)
    shutil.copytree(build/'runtime-licenses/rust',folder/'licences-runtime/rust',dirs_exist_ok=True)
    if platform=='windows':
        shutil.copytree(build/'runtime-licenses/mingw',folder/'licences-runtime/mingw',dirs_exist_ok=True)
        instructions='''Windows 10/11, processeur Intel ou AMD 64 bits (x86_64).
Décompressez toute l’archive dans un dossier, puis double-cliquez sur FEC-Libre.exe.
Aucune installation de Rust n’est nécessaire. Exécutable non signé.
La ligne de commande est facultative : fec-libre-cli.exe "C:\\chemin\\123456789FEC20241231.xml"
'''
    else:
        instructions='''Linux x86_64 (Intel/AMD), construit sur Debian 12.
Utilisez une distribution avec glibc 2.36 ou plus récente, par exemple Debian 12/13 ou Ubuntu 24.04.
Depuis un terminal dans le dossier décompressé : ./FEC-Libre
Aucune installation de Rust n’est nécessaire. L’archive conserve le droit d’exécution.
Une session graphique X11 ou Wayland avec OpenGL est nécessaire.
Sur Debian/Ubuntu, si une bibliothèque manque :
  sudo apt install libxkbcommon0 libxkbcommon-x11-0 libx11-6 libxcursor1 libxi6 libxrandr2 libgl1 libegl1 libwayland-client0 xdg-desktop-portal
Le choix de fichier nécessite aussi le backend du portail de votre bureau (GNOME, KDE ou GTK).
La ligne de commande est facultative : ./fec-libre-cli "/chemin/123456789FEC20241231.xml"
'''
    (folder/'LISEZ-MOI.txt').write_text(f'''FEC Libre {version} — {platform} x86_64

{instructions}
Choisissez le profil comptable, puis déposez un FEC texte ou XML.
Le traitement reste local. Le fichier d’origine n’est pas modifié.
Les résultats s’exportent en texte ou JSON.
Projet indépendant, sans attestation de conformité fiscale ni validation DGFiP.
Les licences sont incluses. Voir VALIDATION.txt pour le niveau de tests effectué.
''')
    (folder/'VALIDATION.txt').write_text((build/'VALIDATION.txt').read_text())
    (folder/'BUILD.json').write_text((build/'BUILD.json').read_text())
    if platform=='windows':
        archive=out/(name+'.zip')
        with zipfile.ZipFile(archive,'w',zipfile.ZIP_DEFLATED) as z:
            for f in sorted(folder.rglob('*')):
                if f.is_file(): z.write(f,f.relative_to(out))
    else:
        archive=out/(name+'.tar.gz')
        with tarfile.open(archive,'w:gz') as t: t.add(folder,arcname=name)
    archives.append(archive)
(out/f'FEC-Libre-{version}-SHA256SUMS.txt').write_text(''.join(f'{hashlib.sha256(f.read_bytes()).hexdigest()}  {f.name}\n' for f in archives))
for archive in archives: print(archive)
