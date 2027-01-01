#!/usr/bin/env python3
"""Compare Rust to the recovered historical XML pipeline on fictional inputs.
Build the local image first: docker build -t fec-libre-reference:local scripts/reference
"""
import argparse, hashlib, json, subprocess
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
p=argparse.ArgumentParser(); p.add_argument('--output', type=Path, default=ROOT/'audit-fec/comparaison-xml-0.4.1'); p.add_argument('--binary',type=Path,default=ROOT/'fec-rs/target/debug/fec-libre'); args=p.parse_args()
out=args.output.resolve(); out.mkdir(parents=True,exist_ok=True)
def replace(xml, field, content):
    start=xml.index(f'<{field}>'); end=xml.index(f'</{field}>',start)+len(field)+3
    return xml[:start]+f'<{field}>{content}</{field}>'+xml[end:]
cases=[]
for profile, suffix in [('BIC','VII-1'),('COM','VIII-3'),('BAT','VIII-5'),('BNCT','VIII-7')]:
    schema=f'formatA47A-I-{suffix}.xsd'
    base=(ROOT/f'fec-rs/tests/fixtures/xml_formatA47A-I-{suffix}_valide.xml').read_text()
    variants={'reference':base}
    for tag in ['JournalCode','JournalLib','EcritureNum','EcritureLib','PieceRef','CompteLib']:
        variants[f'{tag}_vide']=replace(base,tag,'')
    variants['PieceRef_espaces']=replace(base,'PieceRef','   ')
    variants['PieceRef_cdata']=replace(base,'PieceRef','<![CDATA[   ]]>')
    variants['optionnels_vides']=base.replace('</CompteLib>','</CompteLib><CompAuxNum/><CompAuxLib/><Montantdevise/><Idevise/>')
    for value, label in [('ABC','texte'),('INF','infini'),('12.34','decimal'),('1e2','exposant'),('12,34','virgule')]:
        variants['devise_'+label]=base.replace('</CompteLib>',f'</CompteLib><Montantdevise>{value}</Montantdevise>')
    variants['montants_nuls']=base.replace('100.00','0')
    variants['montant_sens']=base.replace('<Debit>100.00</Debit>','<Montant>100.00</Montant><Sens>D</Sens>').replace('<Credit>100.00</Credit>','<Montant>100.00</Montant><Sens>C</Sens>')
    variants['montant_exposant']=base.replace('100.00','1e2')
    variants['montant_infini']=base.replace('100.00','INF')
    variants['date_impossible']=base.replace('2024-12-31','2024-02-30')
    variants['date_vide']=replace(base,'PieceDate','')
    variants['compte_prefixe']=replace(base,'CompteNum','ABC401')
    variants['desequilibre']=base.replace('<Debit>100.00</Debit>','<Debit>101.00</Debit>')
    variants['validation_anterieure']=replace(base,'ValidDate','2024-01-01')
    for label,xml in variants.items():
        ident=profile+'_'+label; folder=out/ident; folder.mkdir(exist_ok=True)
        path=folder/'123456789FEC20241231.xml'; path.write_text(xml)
        result=subprocess.run([str(args.binary.resolve()),str(path),'--profile',profile,'--format','json'],capture_output=True,check=False)
        report=json.loads(result.stdout)
        (folder/'rust.json').write_bytes(result.stdout)
        cases.append({'id':ident,'profile':profile,'schema':schema,'input_sha256':hashlib.sha256(path.read_bytes()).hexdigest(),'rust_exit':result.returncode,'rust_status':report['status'],'rust_codes':report['counts_by_code']})
metadata={
    'reference_commit':subprocess.check_output(['git','-C',str(ROOT/'upstream-test-compta-demat'),'rev-parse','HEAD'],text=True).strip(),
    'rust_version':subprocess.check_output([str(args.binary.resolve()),'--version'],text=True).strip(),
    'binary_sha256':hashlib.sha256(args.binary.read_bytes()).hexdigest(),
    'cargo_lock_sha256':hashlib.sha256((ROOT/'fec-rs/Cargo.lock').read_bytes()).hexdigest(),
    'docker_image':subprocess.check_output(['docker','image','inspect','--format','{{.Id}}','fec-libre-reference:local'],text=True).strip(),
}
(out/'environment.json').write_text(json.dumps(metadata,indent=2))
(out/'cases.json').write_text(json.dumps(cases,ensure_ascii=False,indent=2))
subprocess.run(['docker','run','--rm','--network','none','-v',f'{ROOT}/upstream-test-compta-demat/src/testeur:/reference:ro','-v',f'{ROOT}/fec-rs/scripts/reference:/harness:ro','-v',f'{out}:/results','fec-libre-reference:local','python3','/harness/run.py'],stdout=(out/'execution.jsonl').open('w'),check=True)
results=[]
for case in cases:
    old=json.loads((out/case['id']/'historical.json').read_text())
    for name,digest in old['source_hashes'].items():
        assert hashlib.sha256((ROOT/'upstream-test-compta-demat/src/testeur'/name).read_bytes()).hexdigest()==digest
    assert old.get('verdict') in {'accepted','rejected','rejected_by_xsd'}, old
    if old['xsd_exit']==0:
        assert old.get('text_exit') in {0,1} and old.get('conversion_exit')==0, old
        logs=json.loads((out/case['id']/'historical-logs.json').read_text())
        assert any('Fin de Contrôle' in (r['fixe_log'] or '') for r in logs), old
    rust_rejected=case['rust_exit']!=0
    old_rejected=old['verdict']!='accepted'
    results.append({**case,'historical_verdict':old['verdict'],'historical_counts':old.get('counts',{}),'same_verdict':rust_rejected==old_rejected})
assert {r['id'] for r in results if not r['same_verdict']} == {'BIC_desequilibre','COM_desequilibre'}, 'Unexpected verdict differences'
(out/'results.json').write_text(json.dumps(results,ensure_ascii=False,indent=2))
lines=['# Comparaison XML avec les scripts historiques','',f'{len(results)} cas fictifs exécutés ; {sum(r["same_verdict"] for r in results)} verdicts acceptation/rejet identiques. Les alertes et leur nombre sont comparés séparément dans results.json.','', 'Les deux différences de verdict sont BIC_desequilibre et COM_desequilibre : le contrôle ajouté ENTRY_UNBALANCED rejette ces fichiers acceptés par le moteur historique. Les contrôles de contenu ajoutés concordent sur les cas de ce corpus.', '', 'Les moteurs trt_xml.pl et trt_txt.pl sont inchangés. Le banc initialise SQLite comme init.pl, fournit le profil et lance xmllint puis les deux scripts. Batch.pm neutralise la boîte modale et la pause ; il capture le texte du rapport au lieu de dessiner le PDF, incompatible avec la version PDF::Table installée. Le calcul original du verdict dans faire_pdf() est exécuté. Ce n’est pas un essai de l’interface complète ni de l’archive binaire officielle.','','| Cas | Historique | Rust | Codes Rust |','|---|---|---|---|']
for r in results:
    lines.append(f'| {r["id"]} | {r["historical_verdict"]} | {r["rust_status"]} | {", ".join(r["rust_codes"])} |')
(out/'RAPPORT.md').write_text('\n'.join(lines)+'\n')
print(f'{len(results)} cas comparés, {sum(r["same_verdict"] for r in results)} verdicts identiques. Rapport : {out}/RAPPORT.md')
