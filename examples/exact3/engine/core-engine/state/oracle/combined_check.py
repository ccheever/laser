"""Check the group's join.list with the lead's assembler and current siblings."""
import hashlib, json, os, re, sys, shutil
from pathlib import Path
import check

here=Path.cwd()
os.chdir('..')
sys.path.insert(0,str(Path('oracle').resolve()))
import combined

order=[]
if sys.argv[1:]==['--vendors']:
    # At 57ddbe47c windows names a missing text snapshot. The lead
    # already projects the other two groups' dependency closures in
    # dependencies.py. Include each once and keep every group module.
    inputs=combined.inputs
    def projected(root):
        files=inputs(root)
        if root.name=='windows':
            text=root/'vendor/base/text.lsrk'
            assert text.read_bytes()==Path('vendor/base/004/text.lsrk').read_bytes()
            files=[text if str(p)=='windows/../vendor/base/002/text.lsrk' else p for p in files]
        if root.name=='fields':
            files=[p for p in files if p.parent==root or p.name in ('digest.lsrk','clock.lsrk','words.lsrk')]
        if root.name=='snapshot':
            files=[p for p in files if p.parent==root]
        return files
    combined.inputs=projected
    check.report['diagnostic']='windows local text + lead selected dependencies for fields and snapshot'
body=combined.assemble(combined.manifest(),order)
assert set('state/'+f for f in (here/'join.list').read_text().splitlines())<=set(order)
assert order.count('types.lsrk')==1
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
