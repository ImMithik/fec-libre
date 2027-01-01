#!/usr/bin/env python3
"""Record only verification evidence produced by build.sh and smoke.sh."""
from pathlib import Path
import hashlib, json, re, subprocess, tomllib
root=Path(__file__).resolve().parents[3]; out=root/'dist/build-windows-linux'
rows=json.loads((out/'platform-results.json').read_text())
assert len(rows)==146 and all(r['same_report'] for r in rows)
assert sum(r['platform']=='linux' for r in rows)==136
assert sum(r['platform']=='windows-wine' for r in rows)==10
assert {r['platform'] for r in rows}=={'linux','windows-wine'}
log=(out/'linux-tests.log').read_text()
passed=sum(map(int,re.findall(r'test result: ok\. (\d+) passed',log)))
assert passed==81 and 'test result: FAILED' not in log
smoke=(out/'gui-smoke.txt').read_text()
assert 'Linux startup process exit: 124' in smoke
assert 'Windows/Wine startup process exit:' in smoke
imports=sorted(set(re.findall(r'DLL Name: (\S+)',(out/'windows/pe-headers.txt').read_text())))
assert imports and not any(re.search('libgcc|libstdc|libwinpthread',name,re.I) for name in imports)
assert 'not found' not in (out/'linux/dependencies.txt').read_text()
wine_version=(out/'wine-version.txt').read_text().strip()
version=tomllib.loads((root/'fec-rs/Cargo.toml').read_text())['package']['version']
meta={
 'version':version,'architecture':'x86_64',
 'compiler':(out/'toolchain.txt').read_text(),
 'builder_image':subprocess.check_output(['docker','image','inspect','--format','{{.Id}}','fec-libre-distribution:0.4.1'],text=True).strip(),
 'cargo_lock_sha256':hashlib.sha256((root/'fec-rs/Cargo.lock').read_bytes()).hexdigest(),
 'windows_imports':imports,
 'linux_tests_passed':passed,'cross_platform_reports_checked':len(rows),
 'windows_validation':wine_version+' on Linux x86_64; no native Windows session',
 'gui_validation':'Linux: 10-second startup under Xvfb/Mesa. Windows GUI: inconclusive (Rosetta/Wine errors), native Windows test still required'
 ,'gui_process_status':smoke,
 'binaries':{str(p.relative_to(out)):hashlib.sha256(p.read_bytes()).hexdigest() for p in [out/'linux/fec-libre',out/'linux/fec-libre-gui',out/'windows/fec-libre.exe',out/'windows/fec-libre-gui.exe']},
}
(out/'BUILD.json').write_text(json.dumps(meta,ensure_ascii=False,indent=2))
(out/'VALIDATION.txt').write_text(f'''FEC Libre {version} — vérifications de distribution

Linux x86_64 : {passed} tests Rust réussis, exécutés dans un conteneur Debian 12.
136 fichiers fictifs sous Linux et 10 cas représentatifs sous Windows/Wine :
rapports complets et codes de sortie identiques à la version Mac (146 exécutions).
Le corpus complet Windows n’est pas validé : l’émulation Rosetta/Wine est
instable lors des essais parallèles. Les 10 essais Windows ont été faits en série.
Les fichiers d’entrée sont restés intacts (empreintes vérifiées).

Démarrage de l’interface Linux pendant 10 secondes dans un affichage virtuel
Xvfb/Mesa, puis arrêt volontaire par le banc de test. Les interactions et le
sélecteur de fichiers ne sont pas vérifiés sur tous les bureaux et pilotes.
L’essai de l’interface Windows sous Wine est NON CONCLUANT : des erreurs
Rosetta apparaissent, même si le processus reste actif. Un essai sur un vrai
PC Windows reste nécessaire. La validation Wine porte sur le moteur CLI.

Windows : exécutable PE x86_64 compilé avec MinGW, support compilateur statique.
Exécution vérifiée sous {wine_version} ; pas de test dans une session Windows native.
Linux : exécutable ELF x86_64, glibc et bibliothèques graphiques système.
Les deux exécutables sont non signés. Aucun envoi de fichiers n’est effectué.
''')
print('BUILD.json et VALIDATION.txt enregistrés à partir des vérifications réussies.')
