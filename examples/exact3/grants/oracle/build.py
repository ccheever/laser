"""Join private modules and pack transport fields for Pilot and native tests."""
from pack import rows
import json,os,pathlib,struct,collections,sys
from pathlib import Path
S=Path(os.environ['GR_WORK'])
names=Path('order').read_text().split()
lib='\n'.join(Path(n+'.lsrk').read_text() for n in names)
(S/'grants.lsrk').write_text(lib)
tags='service local metadata name component windows path cover sha line validate spawn admit spawns process twice presence presence_line under origin single sub permit parse fixture map policy resolve binding load ota diff projection typed rawop executor ceiling diffhas position publicwords prefix target biometry package'.split()
def raw(x):return x.encode() if isinstance(x,str) else bytes.fromhex(x['hex'])
def lit(data):return 'b"'+''.join(chr(c) if 32<=c<127 and c not in (34,92) else '\\x%02x'%c for c in data)+'"'
groups=collections.defaultdict(list)
missing=collections.Counter()
events=[]
for i,line in enumerate(open('oracle/vectors.jsonl')):
    case,tag,a,b,n,z=json.loads(line)
    if tag not in tags:
        missing[tag]+=1
        continue
    if tag in ("single","sub","permit","projection"):a={"hex":rows(a).hex()}
    if tag in ("single","sub"):b={"hex":rows(b).hex()}
    if tag=='ota':
        labels,ent,limits=b.split('\0')
        fields='maxCalls maxRequestBytes maxResponseBytes maxBytesOut maxConcurrent'.split()
        store=dict(app=[dict(zip(['cap','target'],item.split(' ',1))) for item in ent.splitlines()],
                   limits={k:{key:v for key,v in zip(fields,vs) if v is not None} for k,*vs in json.loads(limits)})
        block=rows(labels)
        b={'hex':(struct.pack('<I',len(block))+block+json.dumps(store).encode()).hex()}
    a,b,z=map(raw,(a,b,z))
    # Structural bytes are outside UTF-8. The reference vectors have no
    # embedded delimiters. The typed adapter also exercises those strings.
    if tag=='diff': z=z.replace(b'\t',b'\xfe').replace(b'\n',b'\xff')
    if tag=='ota' or (tag=='resolve' and not z[0]): z=z.replace(b'\n',b'\xff')
    if tag=='resolve' and z[0]:
        c,r,allowed=z[1:].split(b'\n',2)
        z=z[:1]+bytes.fromhex((c+r).decode())+b''.join((x+'\0'+y+'\0').encode() for x,ys in json.loads(allowed).items() for y in ys)
    payload=struct.pack('<IIIII',i+1,n,len(a),len(b),len(z))+a+b+z
    groups[tag].append(payload)
    events.append(i+1)
(S/'events.json').write_text(json.dumps(events))
tests=[lib,Path('oracle/grants.lsrk').read_text(),Path('oracle/policy.lsrk').read_text(),Path('oracle/replay.lsrk').read_text()]
for tag,rows in groups.items():
    for k in range(0,len(rows),32):
        data=b''.join(rows[k:k+32])
        tests.append(f'pub fn test_gr_{tag}_{k//32}() -> u32:\n\tfacets no_gc, fuel\n\treturn gr_replay(id: {tags.index(tag)+1},s: {lit(data)})\n')
assert not missing, missing
tests.append(Path('private_tests.lsrk').read_text())
(S/'test.lsrk').write_text('\n'.join(tests))
print('events',len(events),'tests',len(tests)-5,'pending',dict(missing))
from audit import audit
audit((S/'test.lsrk').read_text())
