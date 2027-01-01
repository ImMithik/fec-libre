#!/usr/bin/env python3
"""Container-side historical pipeline: original XSD -> Perl XML -> Perl TXT -> PDF."""
import hashlib, json, os, re, shutil, sqlite3, subprocess, tempfile, tarfile
from pathlib import Path
source = Path('/reference')
out = Path('/results')
manifest = json.loads((out/'cases.json').read_text())

def command(args, cwd, prefix):
    try:
        p = subprocess.run(args, cwd=cwd, capture_output=True, timeout=30)
        (prefix.with_suffix('.stdout')).write_bytes(p.stdout)
        (prefix.with_suffix('.stderr')).write_bytes(p.stderr)
        return p.returncode
    except subprocess.TimeoutExpired as e:
        prefix.with_suffix('.stderr').write_bytes((e.stderr or b'') + b'\nTIMEOUT')
        return 124

for case in manifest:
    dest=out/case['id']; dest.mkdir(exist_ok=True)
    result={'case':case['id'], 'profile':case['profile']}
    with tempfile.TemporaryDirectory(prefix='fec-reference-') as tmp:
        root=Path(tmp); scripts=root/'testeur'
        shutil.copytree(source, scripts)
        (root/'rapports').mkdir()
        (scripts/'environnement_alto2.pl').write_text('sub Env_Path { $ENV{ProgramFiles} = "'+tmp+'"; $ENV{ProgramData} = "'+tmp+'"; }\n1;\n')
        # Same table declarations as init_dossier(), extracted without reimplementing them.
        init=(scripts/'init.pl').read_text()
        conn=sqlite3.connect(scripts/'log/altoweb2.db')
        for sql in re.findall(r'"(CREATE TABLE[^";]+)"', init, flags=re.I):
            conn.execute(sql)
        conn.execute("INSERT INTO log_type VALUES (1,'init')")
        conn.execute("INSERT INTO suivi_alim(num_alpage,nom_fichier,date_cloture,db_cree) VALUES ('TEST','fixture','20241231',0)")
        conn.commit(); conn.close()
        xml=dest/'123456789FEC20241231.xml'
        schema=scripts/'xsd'/case['schema']
        with tarfile.open(scripts/'formats_xsd.tar') as tar:
            member=next(m for m in tar.getmembers() if Path(m.name).name==case['schema'])
            schema.write_bytes(tar.extractfile(member).read())
        result['xsd_exit']=command(['xmllint','--nonet','--noout','--schema',str(schema),str(xml)],scripts,dest/'xsd')
        if result['xsd_exit'] == 0:
            dat=root/'123456789FEC20241231.dat'
            result['conversion_exit']=command(['perl',str(scripts/'trt_xml.pl'),'-o',str(dat),'-f',str(xml),'-T','EXERCICE','-t','JOURNAL','-n','1','-e','UTF-8'],scripts,dest/'conversion')
            if result['conversion_exit']==0:
                shutil.copyfile(dat,dest/'converted.dat')
                os.environ['REFERENCE_REPORT']=str(dest/'report.txt')
                (dest/'report.txt').write_text('')
                result['text_exit']=command(['xvfb-run','-a','perl','-I/harness','-MBatch',str(scripts/'trt_txt.pl'),str(dat),'P','123456789','TEST','20241231',str(root/'errors'),'PCG',case['profile'],'Fictif','CTL','1','',''],scripts,dest/'text')
                if (dest/'report.txt').exists():
                    text=(dest/'report.txt').read_text()
                    if 'ne peut être considérée' in text or 'ne peut être considéré' in text:
                        result['verdict']='rejected'
                    elif 'apparaît conforme' in text:
                        result['verdict']='accepted'
                    else:
                        result['verdict']='unrecognized_report'
            conn=sqlite3.connect(scripts/'log/altoweb2.db')
            result['counts']=dict(conn.execute('SELECT type_log, count(*) FROM log_alim GROUP BY type_log').fetchall())
            conn.row_factory=sqlite3.Row
            logs=[dict(r) for r in conn.execute('SELECT l.*, t.fixe_log FROM log_alim l LEFT JOIN log_type t ON t.id_type=l.texte_log ORDER BY id_ligne')]
            (dest/'historical-logs.json').write_text(json.dumps(logs,ensure_ascii=False,indent=2))
            conn.close()
        else:
            result['verdict']='rejected_by_xsd' if result['xsd_exit']==3 else 'blocked_xsd'
        # Evidence that the actual rule and conversion files have not been patched.
        result['source_hashes']={n:hashlib.sha256((scripts/n).read_bytes()).hexdigest() for n in ['trt_xml.pl','trt_txt.pl','alto2_fonctions.pl','alto2_pdf.pl']}
    (dest/'historical.json').write_text(json.dumps(result,ensure_ascii=False,indent=2))
    print(json.dumps(result),flush=True)
