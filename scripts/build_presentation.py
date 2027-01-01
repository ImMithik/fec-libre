#!/usr/bin/env python3
"""Render the editable presentation with ReportLab (development-only dependency)."""
from pathlib import Path
import re, html, argparse
from reportlab.pdfgen import canvas
from reportlab.platypus import SimpleDocTemplate, Paragraph, Spacer, PageBreak, Table, TableStyle, KeepTogether
from reportlab.lib.styles import ParagraphStyle
from reportlab.lib.colors import HexColor, white
from reportlab.lib.enums import TA_LEFT
from reportlab.lib.pagesizes import A4
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
ROOT=Path(__file__).resolve().parents[1]
p=argparse.ArgumentParser();p.add_argument('--font-dir',type=Path);args=p.parse_args()
# Portable default: built-in PDF fonts. Optional local TrueType fonts for production.
regular,bold='Helvetica','Helvetica-Bold'
if args.font_dir:
 pdfmetrics.registerFont(TTFont('Body',str(args.font_dir/'Arial.ttf')))
 pdfmetrics.registerFont(TTFont('BodyBold',str(args.font_dir/'Arial Bold.ttf')))
 pdfmetrics.registerFontFamily('Body',normal='Body',bold='BodyBold',italic='Body',boldItalic='BodyBold')
 regular,bold='Body','BodyBold'
navy=HexColor('#162650'); red=HexColor('#D53548'); muted=HexColor('#546179'); pale=HexColor('#F0F3F9')
styles={
 'body':ParagraphStyle('Body',fontName=regular,fontSize=10.1,leading=14.5,textColor=navy,spaceAfter=9),
 'title':ParagraphStyle('Title',fontName=bold,fontSize=43,leading=49,textColor=navy,spaceAfter=18),
 'h2':ParagraphStyle('H2',fontName=bold,fontSize=23,leading=28,textColor=navy,spaceAfter=18),
 'h3':ParagraphStyle('H3',fontName=bold,fontSize=12,leading=17,textColor=navy,spaceBefore=10,spaceAfter=7),
 'small':ParagraphStyle('Small',fontName=regular,fontSize=8.5,leading=11.5,textColor=muted,spaceAfter=6),
 'cell':ParagraphStyle('Cell',fontName=regular,fontSize=8.4,leading=11.3,textColor=navy),
}
def rich(s):
 s=s.replace('—','-').replace('–','-')
 def plain(value):
  return re.sub(r'\*\*(.+?)\*\*',r'<b>\1</b>',html.escape(value))
 pattern=r'\[([^\]]+)\]\((https://[^)]+)\)|(https://[^\s]+)'
 parts=[];pos=0
 for m in re.finditer(pattern,s):
  parts.append(plain(s[pos:m.start()]))
  url=m.group(2) or m.group(3)
  label=m.group(1) or ('Page officielle Test Compta Demat' if 'economie.gouv' in url else 'Documentation DINUM' if 'code.gouv.fr' in url else url)
  parts.append('<link href="'+html.escape(url,quote=True)+'" color="#284EA2">'+plain(label)+'</link>')
  pos=m.end()
 parts.append(plain(s[pos:]))
 return ''.join(parts)
story=[]
def para(s,kind='body'):return Paragraph(rich(s),styles[kind])
for page,section in enumerate((ROOT/'docs/dgfip/PRESENTATION.md').read_text().split('\n---\n')):
 if page:story.append(PageBreak())
 else:
  story.extend([Spacer(1,32),para('CONTRIBUTION LIBRE  /  DOSSIER D’ÉVALUATION','small'),Spacer(1,18)])
 lines=section.strip().splitlines();i=0
 while i<len(lines):
  line=lines[i].strip();i+=1
  if not line:continue
  if line.startswith('|'):
   rows=[line]
   while i<len(lines) and lines[i].startswith('|'):rows.append(lines[i]);i+=1
   rows=[r for r in rows if not re.match(r'^\|[- |]+\|$',r)]
   cells=[[para(c.strip(),'cell') for c in r.strip('|').split('|')] for r in rows]
   t=Table(cells,colWidths=[77,205,205],hAlign='LEFT')
   t.setStyle(TableStyle([('BACKGROUND',(0,0),(-1,0),HexColor('#DFE6F3')),('ROWBACKGROUNDS',(0,1),(-1,-1),[pale,white]),('VALIGN',(0,0),(-1,-1),'TOP'),('LEFTPADDING',(0,0),(-1,-1),9),('RIGHTPADDING',(0,0),(-1,-1),9),('TOPPADDING',(0,0),(-1,-1),9),('BOTTOMPADDING',(0,0),(-1,-1),9)]));story.extend([t,Spacer(1,12)]);continue
  kind='body'
  if line.startswith('### '):kind='h3';line=line[4:]
  elif line.startswith('## '):kind='h2';line=line[3:]
  elif line.startswith('# '):kind='title';line=line[2:]
  if line.startswith('Dans le dépôt :') or line.startswith('Ces pages'):kind='small'
  story.append(para(line,kind))
def frame(c,d):
 w,h=A4
 c.setFillColor(navy);c.rect(0,h-8,w/3,8,fill=1,stroke=0)
 c.setFillColor(HexColor('#EDF0F6'));c.rect(w/3,h-8,w/3,8,fill=1,stroke=0)
 c.setFillColor(red);c.rect(w*2/3,h-8,w/3,8,fill=1,stroke=0)
 c.setFont(bold,8);c.setFillColor(muted);c.drawString(54,h-34,'FEC LIBRE   /   BSSAS')
 c.setStrokeColor(HexColor('#DCE2ED'));c.line(54,44,w-54,44)
 c.setFont(regular,8);c.drawString(54,29,'Projet indépendant · Version 0.4.1 · 01/01/2027')
 c.drawRightString(w-54,29,str(d.page))
out=ROOT/'docs/dgfip/FEC-Libre-presentation-DGFiP.pdf'
SimpleDocTemplate(str(out),pagesize=A4,rightMargin=54,leftMargin=54,topMargin=60,bottomMargin=60,title='FEC Libre - Proposition d’évaluation à la DGFiP',author='BSSAS',subject='Projet indépendant - version 0.4.1').build(story,onFirstPage=frame,onLaterPages=frame)
print(out.name)
