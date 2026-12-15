"""Check the group's join.list with the lead's assembler and current siblings."""
import hashlib, json, os, re, sys, shutil
from pathlib import Path
import check

here=Path.cwd()
os.chdir('..')
sys.path.insert(0,str(Path('oracle').resolve()))
import combined

order=[]
body=combined.assemble(combined.manifest(),order)
assert set('state/'+f for f in (here/'join.list').read_text().splitlines())<=set(order)
assert order.count('types.lsrk')==1
if sys.argv[1:]==['--vendors']:
    # Diagnostic only. At 95645d51d three groups lack vendor join lists.
    # Pull the actual missing definitions from their checked-in snapshots.
    present=set(re.findall(r'^(?:pub )?(?:record|fn|const|sum) (\w+)',body,re.M))
    candidates={}
    for group in ['fields','windows','native']:
        for path in sorted(Path(group,'vendor').rglob('*.lsrk')):
            for block in check.join.declarations(path.read_text())[1:]:
                name=re.match(r'(?:pub )?\w+ (\w+)',block)[1]
                if name not in present:
                    candidates[name]=(str(path),block.split('\n@export_abi')[0])
    missing={}
    need={'base_fnv64','base_sha256','base_padded','sc_rel_has','sc_symbol','SC_SHORT'}-present
    while need:
        for name in sorted(need):
            missing[name]=candidates[name]
        code='\n'.join(missing[n][1] for n in need)
        need=set(re.findall(r'\b\w+\b',re.sub(r'//.*','',code))) & candidates.keys()-missing.keys()
    print('Additional declarations', sorted(missing))
    check.report['additional']={k:v[0] for k,v in missing.items()}
    extra='\n'.join(block for _,block in missing.values())
    body=re.sub(r'(?m)^(  )+',lambda m:'\t'*(len(m[0])//2),extra)+'\n'+body
os.chdir(here)
check.report.update(order=order,joined_sha256=hashlib.sha256(body.encode()).hexdigest())
# Native development probe imports the frozen declarations as a sibling.
probe=check.tmp/'ring'
probe.mkdir(exist_ok=True)
shutil.copyfile('../types.lsrk',probe/'types.lsrk')
parts=Path('../engine/queue.lsrk').read_text()+'\n'+Path('clock_arm.lsrk').read_text()
names=sorted(set(re.findall(r'pub record (\w+)', Path('../types.lsrk').read_text())) & set(re.findall(r'\b\w+\b',parts)))
source='from "types.lsrk" import '+', '.join(names)+'\n'+check.join.deps(parts)+'\n'+parts+'\n'+Path('oracle/ring.lsrk').read_text()
path=probe/'ring.lsrk'
path.write_text(source)
text=check.run(check.laser,'test',path)
print(text[-300:])
assert '1/1 passed' in text
check.report['ring']=dict(passed=1,imports=names)
check.build('combined',body)
(check.tmp/'combined.json').write_text(json.dumps(check.report,indent=2)+'\n')
