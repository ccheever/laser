#!/usr/bin/env python3
"""[inferred] Propose promoted/cleaned LR origins on the checked demand graph.
@ref LLP 0002.003#34-producers — origins are proposals; Lean checks every edge.
"""
from pathlib import Path
import collections,json,re,hashlib,sys
raw=Path('raw/clean')
analysis=json.loads((raw/'analysis.json').read_text())
certificate=json.loads((raw/'certificate.json').read_text())
rows={(r['context'],r['index']):r for r in analysis['rows']}
known={key:None for key in rows};pending=collections.deque()
def merge(key,incoming):
 previous=known[key]
 result=dict(incoming) if previous is None else {k:v for k,v in previous.items() if incoming.get(k)==v}
 if previous!=result:known[key]=result;pending.append(key)
merge((0,0),{30:0})
iterations=0
while pending:
 key=pending.popleft();iterations+=1
 row=rows[key];state=dict(known[key]);text=certificate['rows'][key[1]]['source']
 if text.startswith('bl '):state[30]=key[1]+1
 match=re.fullmatch(r'(ldr|str) x30, \[x6(?:, #(0x[0-9a-f]+|\d+))?\]',text)
 if match:
  slot=100000+(int(match[2],0) if match[2] else 0)
  destination,operand=(30,slot) if match[1]=='ldr' else (slot,30)
  if operand in state:state[destination]=state[operand]
  else:state.pop(destination,None)
 for successor in row['successors']:merge(tuple(successor),state)
output=[];failures=[]
for row in analysis['rows']:
 key=(row['context'],row['index']);state=known[key]
 if certificate['rows'][key[1]]['source']=='ret' and state is not None:
  parent=analysis['contexts'][key[0]]['parent'];expected=parent[1]+1 if parent else 0
  if state.get(30)!=expected:failures.append(dict(key=key,expected=expected,actual=state.get(30)))
 output.append(dict(context=key[0],index=key[1],reachable=state is not None,known=sorted((state or {}).items())))
base=json.loads(Path('../validator-promote/raw/promote/certificate.json').read_text())
result=dict(rows=output,links=[fn['link'] for fn in base['functions']],iterations=iterations,failures=failures)
payload=json.dumps(result,indent=2)+'\n';(raw/'links.json').write_text(payload)
print(json.dumps(dict(rows=len(output),reachable=sum(r['reachable'] for r in output),iterations=iterations,failures=failures)))
assert not failures
path=Path('SClean/Links.lean')
if path.exists() and '--inputs-only' not in sys.argv:
 text=path.read_text();text=re.sub(r'\n-- Origin proposal SHA-256: [a-f0-9]+\n?$','\n',text)
 path.write_text(text.rstrip()+'\n\n-- Origin proposal SHA-256: '+hashlib.sha256(payload.encode()).hexdigest()+'\n')
