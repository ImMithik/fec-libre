"""Crée des fichiers fictifs et vérifie uniquement leur validation XSD avec xmllint."""
from pathlib import Path
import json, copy, subprocess
A=Path(__file__).resolve().parent
C=A/'corpus'; C.mkdir(exist_ok=True)
cases=[]
header='JournalCode JournalLib EcritureNum EcritureDate CompteNum CompteLib CompAuxNum CompAuxLib PieceRef PieceDate EcritureLib Debit Credit EcritureLet DateLet ValidDate Montantdevise Idevise'.split()
base=[['AC','Achats','1','20241231','401','Fournisseurs','','','P001','20241231','Achat fictif','100,00','0','','','20241231','',''],['AC','Achats','1','20241231','607','Achats','','','P001','20241231','Achat fictif','0','100,00','','','20241231','','']]
def flat(name, ids, expected, mutate=None, sep='|', newline='\n', encoding='utf-8', profile='BIC', names=None, payload=None):
 h=list(names or header); rows=copy.deepcopy(base)
 if mutate: mutate(h,rows)
 raw=payload if payload is not None else (newline.join([sep.join(h)]+[sep.join(r) for r in rows])+newline).encode(encoding)
 d=C/name;d.mkdir(exist_ok=True)
 p=d/'123456789FEC20241231.txt';p.write_bytes(raw)
 cases.append(dict(id=name,controles=ids,profil=profile,fichier=str(p.relative_to(A)),attendu_cible=expected,statut='Prévu ; application Perl/Rust non exécutée'))
flat('txt_reference',['F07','F39'],'Référence BIC sans anomalie attendue')
flat('txt_tab',['F02'],'Même résultat que référence',sep='\t')
flat('txt_crlf',['F03'],'Même résultat que référence',newline='\r\n')
flat('txt_cr',['F03'],'Même résultat que référence',newline='\r')
flat('txt_bom',['F04'],'Même résultat que référence',encoding='utf-8-sig')
flat('txt_vide',['F12'],'E fichier vide ou arrêt en détection initiale ; caractériser le parcours complet',payload=b'')
flat('txt_entete_seule',['F12'],'E fichier sans données',payload=('|'.join(header)+'\n').encode())
def field(column,value):
 return lambda h,r:r[0].__setitem__(h.index(column),value)
flat('txt_point_decimal',['F20'],'E format numérique',field('Debit','100.00'))
flat('txt_milliers',['F21'],'E séparateur de milliers',field('Debit','1 000,00'))
flat('txt_nombre_invalide',['F22'],'E format numérique',field('Debit','ABC'))
flat('txt_date_impossible',['F25'],'Pas de E calendaire dans la branche texte historique ; erreur proposée en Rust',field('EcritureDate','20240230'))
flat('txt_mois_zero',['F25'],'Pas de E calendaire dans la branche texte historique ; erreur proposée en Rust',field('EcritureDate','20240001'))
flat('txt_mois_13',['F25'],'E date calendaire',field('EcritureDate','20241301'))
flat('txt_annee_2100',['F26'],'A année hors période',field('EcritureDate','21000101'))
flat('txt_compte_court',['F18'],'A numéro de compte',field('CompteNum','40'))
flat('txt_double_montant',['F27'],'A deux côtés renseignés',field('Credit','20,00'))
flat('txt_montants_nuls',['F27'],'A deux côtés nuls',field('Debit','0'))
flat('txt_desequilibre',['F29'],'Pas de diagnostic dédié équilibre global',field('Debit','120,00'))
flat('txt_valeur_requise_vide',['F16'],'E EcritureNum vide',field('EcritureNum',''))
flat('txt_validdate_vide',['F17'],'V ValidDate vide',field('ValidDate',''))
flat('txt_ligne_courte',['F14'],'E nombre de colonnes',lambda h,r:r[0].pop())
flat('txt_colonne_absente',['F08'],'O EcritureNum absent',lambda h,r:(h.pop(2),[v.pop(2) for v in r]))
flat('txt_colonne_optionnelle_absente',['F09'],'Bilan incomplet depuis 2013 même si pas de O',lambda h,r:(h.pop(6),[v.pop(6) for v in r]))
flat('txt_permutation',['F05','F43'],'Mapping par nom ; absence de contrôle strict de position',lambda h,r:(h.reverse(),[v.reverse() for v in r]))
flat('txt_doublon_entete',['F11'],'Comportement historique à mesurer ; rejet systématique proposé',lambda h,r:h.__setitem__(7,'CompAuxNum'))
for profile,extra in [('COM',[]),('BAT',['DateRglt','ModeRglt','NatOp']),('BNCT',['DateRglt','ModeRglt','NatOp','IdClient'])]:
 vals=['20241231','Virement','Achat','CLIENT-FICTIF'][:len(extra)]
 flat('txt_reference_'+profile.lower(),['F07'],f'Référence profil {profile}',lambda h,r:[v.extend(vals) for v in r],profile=profile,names=header+extra)
# 12 fixtures XML : pour chaque schéma, un valide et deux violations isolées.
xml_results=[]
for schema in sorted((A/'xsd').glob('*.xsd')):
 extra=''
 if 'VIII-5' in schema.name or 'VIII-7' in schema.name:
  extra='<DateRglt>2024-12-31</DateRglt><ModeRglt>Virement</ModeRglt><NatOp>Achat</NatOp>'
 if 'VIII-7' in schema.name: extra+='<IdClient>CLIENT-FICTIF</IdClient>'
 line1='<ligne><CompteNum>401</CompteNum><CompteLib>Fournisseurs</CompteLib><Debit>100.00</Debit></ligne>'
 line2='<ligne><CompteNum>607</CompteNum><CompteLib>Achats</CompteLib><Credit>100.00</Credit></ligne>'
 xml=f'''<?xml version="1.0" encoding="UTF-8"?>
<comptabilite xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xsi:noNamespaceSchemaLocation="{schema.name}"><exercice><DateCloture>2024-12-31</DateCloture><journal><JournalCode>AC</JournalCode><JournalLib>Achats</JournalLib><ecriture><EcritureNum>1</EcritureNum><EcritureDate>2024-12-31</EcritureDate><EcritureLib>Achat fictif</EcritureLib><PieceRef>P001</PieceRef><PieceDate>2024-12-31</PieceDate><ValidDate>2024-12-31</ValidDate>{extra}{line1}{line2}</ecriture></journal></exercice></comptabilite>'''
 for variant,content,valid in [('valide',xml,True),('une_ligne',xml.replace(line2,''),False),('date_impossible',xml.replace('<EcritureDate>2024-12-31','<EcritureDate>2024-02-30'),False)]:
  name='xml_'+schema.stem+'_'+variant
  p=C/(name+'.xml');p.write_text(content)
  run=subprocess.run(['/usr/bin/xmllint','--nonet','--noout','--schema',str(schema),str(p)],capture_output=True,text=True)
  actual=run.returncode==0
  assert actual==valid,(p,run.stderr)
  xml_results.append(dict(id=name,attendu_valide_xsd=valid,observe_valide_xsd=actual,code_sortie=run.returncode))
  cases.append(dict(id=name,controles=['F31','F32','F33'],fichier=str(p.relative_to(A)),schema=str(schema.relative_to(A)),attendu_cible='XSD valide' if valid else 'XSD invalide',statut='XSD vérifié ; conversion Perl et moteur Rust non exécutés'))
(C/'cas.json').write_text(json.dumps(cases,ensure_ascii=False,indent=2)+'\n')
(A/'verification-xsd.json').write_text(json.dumps(xml_results,ensure_ascii=False,indent=2)+'\n')
print(f'{len(cases)} fichiers fictifs ; {len(xml_results)} validations/rejets XSD conformes aux attentes')
