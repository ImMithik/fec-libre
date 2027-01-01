#!/usr/bin/env python3
"""Differential regression: embedded validator versus xmllint/libxml2, no network."""
import json, pathlib, subprocess, tempfile
root=pathlib.Path(__file__).resolve().parents[1]
exe=root/'target/debug/fec-libre'
checked=0
with tempfile.TemporaryDirectory() as tmp:
    path=pathlib.Path(tmp)/'123456789FEC20241231.xml'
    for suffix,profile in [('VII-1','BIC'),('VIII-3','COM'),('VIII-5','BAT'),('VIII-7','BNCT')]:
        schema=root/'schemas'/f'formatA47A-I-{suffix}.xsd'
        base=(root/'tests/fixtures'/f'xml_formatA47A-I-{suffix}_valide.xml').read_text()
        cases=[('reference',base)]
        for variant in ['une_ligne','date_impossible']:
            cases.append((variant,(root/'tests/fixtures'/f'xml_formatA47A-I-{suffix}_{variant}.xml').read_text()))
        for date in ['2024-02-29','2023-02-29','2024-12-31Z','2024-12-31T23:59:59+01:00','2024-12-31T25:00:00','20241231']:
            cases.append((date,base.replace('2024-12-31',date)))
        for amount in ['0','-0.01','1e2','1.25E-2','INF','NaN','100,00','--1','']:
            cases.append(('amount '+amount,base.replace('100.00',amount)))
        cases.extend([
            ('missing journal',base.replace('<JournalCode>AC</JournalCode>','')),
            ('missing account',base.replace('<CompteNum>401</CompteNum>','')),
            ('bad account',base.replace('<CompteNum>401</CompteNum>','<CompteNum>AA1</CompteNum>')),
            ('empty date',base.replace('<ValidDate>2024-12-31</ValidDate>','<ValidDate/>')),
            ('wrong order',base.replace('<JournalCode>AC</JournalCode><JournalLib>Achats</JournalLib>','<JournalLib>Achats</JournalLib><JournalCode>AC</JournalCode>')),
            ('duplicate field',base.replace('<EcritureNum>1</EcritureNum>','<EcritureNum>1</EcritureNum><EcritureNum>2</EcritureNum>')),
            ('attributes',base.replace('<journal>','<journal extra="1">')),
            ('nested value',base.replace('<CompteLib>Achats</CompteLib>','<CompteLib><nested/></CompteLib>')),
            ('aux alias',base.replace('<CompteLib>Achats</CompteLib>','<CompteLib>Achats</CompteLib><CompAuxNum>F01</CompAuxNum>')),
            ('lax extra',base.replace('</ligne>','<extra>ok</extra></ligne>')),
            ('montant sens',base.replace('<Debit>100.00</Debit>','<Montant>100.00</Montant><Sens>D</Sens>')),
            ('invalid sens',base.replace('<Debit>100.00</Debit>','<Montant>100.00</Montant><Sens>?</Sens>')),
        ])
        for label,xml in cases:
            path.write_text(xml)
            oracle=subprocess.run(['xmllint','--nonet','--noout','--schema',str(schema),str(path)],capture_output=True)
            result=subprocess.run([str(exe),str(path),'--profile',profile,'--format','json'],capture_output=True)
            report=json.loads(result.stdout)
            rust_valid=report['analysis_complete'] and 'XML_SCHEMA' not in report['counts_by_code']
            assert rust_valid==(oracle.returncode==0),(profile,label,report['diagnostics'],oracle.stderr.decode())
            checked+=1
print(f'{checked} comparisons with xmllint: all agree')
