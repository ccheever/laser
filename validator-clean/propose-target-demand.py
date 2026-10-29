#!/usr/bin/env python3
"""[inferred] Propose target liveness; Lean rechecks all consumed facts.
@ref LLP 0002.003#34-producers — no optimizer or image search is added.
"""
import json,sys
from pathlib import Path
sys.path.insert(0,str(Path('../showcase/lexer/arm-d/experiments').resolve()))
import image,optimize
j=json.loads(Path('raw/clean/analysis.json').read_text()); rows=json.loads(Path('raw/clean/certificate.json').read_text())['rows']; source={(r['context'],r['index']):r for r in j['rows']}
def before(text,out):
 if text is None:return set(out)
 op=image.mnemonic(text);uses,defs=optimize.effects(text);uses.discard(30);defs.discard(30)
 mem=image.private_memory(text)
 if op in ('bl','ret'):uses,defs={6},set()
 elif mem:
  load,reg,offset,size=mem;assert size==8
  if reg==30:uses,defs={6},set()
  elif load:uses,defs={6}|({100000+offset} if reg in out else set()),{reg}
  else:uses,defs={6}|({reg} if 100000+offset in out else set()),{100000+offset}
 elif op.startswith('ldr'):
  if text.startswith('ldr x') and out&defs:uses.update(100000+off for off in j['taken'])
 elif op.startswith(('str','b','cb','tb','adr')):pass
 elif not out&defs:uses=set()
 return uses|(out-defs)
fail=[]; loadfail=[]; result=[]
for n,b in enumerate(j['blocks']):
 out=set(b['out']);target=[]
 for i in reversed(range(b['start'],b['stop'])):
  row=rows[i]; src=source[b['context'],i];txt=row['target']
  if txt and txt.startswith('ldr') and not image.private_memory(txt):
   _,defs=optimize.effects(txt)
   if out&defs and not set(src['out'])&defs:loadfail.append((n,i))
  target.append({'index':i,'out':sorted(out),'live':sorted(before(txt,out))});out=before(txt,out)
 if out-set(b['live']):fail.append((n,sorted(out-set(b['live']))))
 result.append(list(reversed(target)))
Path('raw/clean/target-demand.json').write_text(json.dumps(result))
print('entry subset failures',len(fail),fail[:30]);print('target-only live loads',len(loadfail),loadfail[:30])
