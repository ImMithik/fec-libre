#!/usr/bin/env python3
"""Collect notices for the locked dependency graph, including desktop platforms."""
import json, pathlib, shutil, subprocess
root = pathlib.Path(__file__).resolve().parents[1]
meta = json.loads(subprocess.check_output([str(pathlib.Path.home()/'.cargo/bin/cargo'), 'metadata', '--locked', '--all-features', '--format-version', '1'], cwd=root))
out = root/'third-party-licenses'
out.mkdir(exist_ok=True)
rows = ['# Third-party dependency notices', '', 'Generated from Cargo.lock with all desktop features. Some packages are target-specific.', '', '| Package | SPDX declaration | Notices |', '|---|---|---|']
missing=[]
for p in sorted(meta['packages'], key=lambda p:p['name']):
    if not p['source']: continue
    key=p['name']+'-'+p['version']; base=pathlib.Path(p['manifest_path']).parent
    dest=out/key; dest.mkdir(exist_ok=True)
    files=[f for f in base.rglob('*') if f.is_file() and any(f.name.lower().startswith(n) for n in ('license','licence','copying','notice','copyright'))]
    for f in files:
        rel=f.relative_to(base); target=dest/rel; target.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(f,target)
    if not files and not any(dest.iterdir()):
        missing.append(key)
        for name in ['README.md', 'Cargo.toml', 'AUTHORS']:
            if (base/name).exists(): shutil.copyfile(base/name, dest/name)
        (dest/'LICENSE-DECLARATION.txt').write_text(f"Package: {key}\nDeclared license: {p.get('license')}\nRepository: {p.get('repository')}\nThe registry package contains no separate license file. See its authors and source notices.\n")
        if (base/'src').exists(): shutil.copytree(base/'src', dest/'source-notices', dirs_exist_ok=True)
    rows.append(f"| {key} | {p.get('license') or 'See package'} | {len(list(dest.rglob("*")))} |")
(out/'README.md').write_text('\n'.join(rows)+'\n')
print('Packages:',len(rows)-6,'Missing notices:',missing)
