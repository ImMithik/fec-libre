#!/usr/bin/env python3
"""Freeze local reference results for the same fictional inputs on other systems."""
from pathlib import Path
import hashlib, json, shutil, subprocess
root=Path(__file__).resolve().parents[3]
out=root/'dist/build-windows-linux'; cases=[]
fixtures=json.loads((root/'audit-fec/corpus/cas.json').read_text())
for row in fixtures:
    profile=row.get('profil') or {'xsd/formatA47A-I-VII-1.xsd':'BIC','xsd/formatA47A-I-VIII-3.xsd':'COM','xsd/formatA47A-I-VIII-5.xsd':'BAT','xsd/formatA47A-I-VIII-7.xsd':'BNCT'}[row['schema']]
    cases.append((row['id'],profile,root/'audit-fec'/row['fichier']))
for row in json.loads((root/'audit-fec/comparaison-xml-0.4.1/cases.json').read_text()):
    cases.append(('compare_'+row['id'],row['profile'],root/'audit-fec/comparaison-xml-0.4.1'/row['id']/'123456789FEC20241231.xml'))
manifest=[]
for name,profile,source in cases:
    folder=out/'cases'/name;folder.mkdir(parents=True,exist_ok=True)
    target=folder/('123456789FEC20241231'+source.suffix)
    shutil.copyfile(source,target)
    result=subprocess.run([str(root/'fec-rs/target/release/fec-libre'),str(target),'--profile',profile,'--format','json'],capture_output=True,check=False)
    report=json.loads(result.stdout);report['file']='<input>'
    (folder/'expected.json').write_text(json.dumps(report,ensure_ascii=False,indent=2))
    manifest.append({'id':name,'profile':profile,'file':str(target.relative_to(out)),'exit':result.returncode,'sha256':hashlib.sha256(target.read_bytes()).hexdigest()})
(out/'platform-cases.json').write_text(json.dumps(manifest,indent=2))
print(f'{len(manifest)} cas préparés')
