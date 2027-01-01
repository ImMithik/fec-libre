#!/usr/bin/env python3
"""Check and export publishable working-tree files; never include ignored evidence."""
from pathlib import Path
import hashlib, json, re, subprocess, zipfile
ROOT=Path(__file__).resolve().parents[1]
raw=subprocess.check_output(['git','ls-files','--cached','--others','--exclude-standard','-z'],cwd=ROOT)
files=sorted(set(x.decode() for x in raw.split(b'\0') if x))
errors=[]; manifest={}
for name in files:
 p=ROOT/name
 if not p.is_file() or p.is_symlink():
  errors.append(name+': unsupported file');continue
 if any(x in p.relative_to(ROOT).parts for x in ('.git','target','dist','__pycache__','upstream-test-compta-demat','comparaison-xml-0.4.1')) or name.endswith('.bundle'):
  errors.append(name+': excluded material');continue
 if p.stat().st_size>10*1024*1024:errors.append(name+': unexpectedly large')
 data=p.read_bytes();manifest[name]=hashlib.sha256(data).hexdigest()
 try:s=data.decode('utf-8')
 except UnicodeDecodeError:continue
 # Deliberately excludes license text from personal-path checks, never from token checks.
 if 'third-party-licenses/' not in name and re.search(r'/(?:Users|home)/[\w.-]+/',s):errors.append(name+': host-specific path')
 if re.search(r'gh[pousr]_[A-Za-z0-9]{30,}|-----BEGIN (?:RSA |EC |OPENSSH )?PRIVATE KEY-----',s):errors.append(name+': possible credential')
 if p.suffix=='.md' and 'third-party-licenses/' not in name:
  for link in re.findall(r'\]\(([^)]+)\)',s):
   if '://' in link or link.startswith(('mailto:','#')):continue
   target=(p.parent/link.split('#')[0]).resolve()
   if not target.exists():errors.append(name+': missing link '+link)
   elif target.is_file() and target.is_relative_to(ROOT) and target.relative_to(ROOT).as_posix() not in files:errors.append(name+': link to excluded file '+link)
if errors:raise SystemExit('\n'.join(errors))
out=ROOT/'dist/publication';out.mkdir(parents=True,exist_ok=True)
archive=out/'FEC-Libre-0.4.1-depot.zip'
with zipfile.ZipFile(archive,'w',zipfile.ZIP_DEFLATED) as z:
 for name in files:z.write(ROOT/name,'fec-libre/'+name)
 z.writestr('fec-libre/PUBLICATION-MANIFEST.json',json.dumps(manifest,indent=2,ensure_ascii=False)+'\n')
with zipfile.ZipFile(archive) as z:
 if z.testzip():raise SystemExit('Corrupt archive')
 for name,digest in manifest.items():
  if hashlib.sha256(z.read('fec-libre/'+name)).hexdigest()!=digest:raise SystemExit('Archive mismatch: '+name)
(out/'SHA256SUMS.txt').write_text(hashlib.sha256(archive.read_bytes()).hexdigest()+'  '+archive.name+'\n')
print(json.dumps({'files':len(files),'archive':archive.name,'bytes':archive.stat().st_size,'checks':'paths, selected credential patterns, local Markdown links, ZIP CRC and SHA-256'},ensure_ascii=False))
