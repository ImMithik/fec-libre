#!/usr/bin/env python3
"""Execute release CLI binaries and compare their full reports to the Mac build."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import argparse, hashlib, json, subprocess
out=Path('/output'); rows=json.loads((out/'platform-cases.json').read_text())
parser=argparse.ArgumentParser()
parser.add_argument('--platform',choices=['linux','windows-wine','both'],default='both')
parser.add_argument('--windows-smoke', action='store_true', help='Limit Wine checks to ten representative cases on emulated hosts')
args=parser.parse_args()
platforms=['linux','windows-wine'] if args.platform=='both' else [args.platform]
results=[]
for platform in platforms:
    selected=rows
    if platform=='windows-wine' and args.windows_smoke:
        names={'txt_reference','txt_date_impossible','compare_BIC_reference','compare_COM_reference','compare_BAT_reference','compare_BNCT_reference','compare_BIC_PieceRef_vide','compare_BIC_devise_infini','compare_BIC_desequilibre','compare_BIC_date_impossible'}
        selected=[r for r in rows if r['id'] in names]
        assert len(selected)==10
    def check(row):
        path=out/row['file']
        if platform=='linux':
            args=[str(out/'linux/fec-libre'),str(path)]
        else:
            args=['/usr/lib/wine/wine64',str(out/'windows/fec-libre.exe'),'Z:'+str(path).replace('/','\\')]
        run=subprocess.run(args+['--profile',row['profile'],'--format','json'],capture_output=True,timeout=60)
        folder=path.parent
        (folder/f'{platform}.stderr').write_bytes(run.stderr)
        (folder/f'{platform}.json').write_bytes(run.stdout)
        report=json.loads(run.stdout);report['file']='<input>'
        assert run.returncode==row['exit'], (platform,row['id'],run.returncode)
        assert report==json.loads((folder/'expected.json').read_text()), (platform,row['id'],'different report')
        assert hashlib.sha256(path.read_bytes()).hexdigest()==row['sha256']
        return {'platform':platform,'case':row['id'],'exit':run.returncode,'same_report':True}
    # Wine/Rosetta is unreliable with concurrent processes. Keep Wine serial.
    workers=1 if platform=='windows-wine' else 4
    with ThreadPoolExecutor(max_workers=workers) as pool:
        for i, result in enumerate(pool.map(check, selected),start=1):
            results.append(result)
            if i%20==0 or platform=='windows-wine':
                print(f'{platform}: {i}/{len(selected)} cas identiques',flush=True)
(out/'platform-results.json').write_text(json.dumps(results,indent=2))
print(f'{len(results)} exécutions : mêmes rapports, mêmes codes de sortie, sources intactes.',flush=True)
