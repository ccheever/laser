"""Repeat the original one-second assertion in alternating build order."""
import json
import os
from pathlib import Path
import re
import shlex
import shutil
import sys

from controls import scrub
from integration import command, execute

work=Path(os.environ['TMPDIR']).resolve().parent
destination=work/'drawing'
destination.mkdir(exist_ok=True)
trace=work/'calls.tsv'
case='drawing_regressions::a_deep_drawer_record_refuses_at_its_first_nested_field'
report=dict(compiler_pin=os.environ['K_PIN'],rust_pin=os.environ['EXACT3_PIN'],
            case=case,builds=[],runs=[])
out=Path('oracle/drawing-timing.json')
logfile=Path('oracle/failures/drawing-timing.txt')
logfile.write_text('')
# Cargo can use the same output path for two checkouts of this package.
# Save each image immediately after its build, before switching checkouts.
for source in ['reference','oracle-tree']:
    cmd=command('exact-static-web',['--test','caltrain-home','--no-run','--message-format=json'])
    log,exit_code=execute(work,work/source,'image-'+source,cmd)
    assert not exit_code,log[-1200:]
    lines=[json.loads(line) for line in log.splitlines() if line.startswith('{')]
    binary,=[a['executable'] for a in lines if a['reason']=='compiler-artifact'
             and a['target']['name']=='caltrain-home' and a.get('executable')]
    assert Path(os.environ['CARGO_TARGET_DIR']).resolve() in Path(binary).resolve().parents
    shutil.copy2(binary,destination/source)
    report['builds'].append(dict(tree=source,command=scrub(shlex.join(cmd),work).strip()))

guard=[sys.executable,'-B',str(Path('../oracle/offline.py').resolve())] if sys.platform.startswith('linux') else []
for pair in range(6):
    for source in (['oracle-tree','reference'] if pair%2==0 else ['reference','oracle-tree']):
        trace.write_text('')
        cmd=guard+[str(destination/source),'--exact',case,'--nocapture','--test-threads=1']
        log,code=execute(work,work/source/'web','drawing-'+str(pair)+'-'+source,cmd)
        with logfile.open('a') as f:
            print(pair+1,source,file=f)
            print(scrub(log,work),file=f,end='')
        bindings=sorted({line.split('\t')[-1] for line in trace.read_text().splitlines() if line.startswith(case+'\t')})
        assert ('web_census_replacements' in bindings)==(source=='reference'),(source,bindings)
        assert '1 passed; 0 failed' in log if code==0 else '0 passed; 1 failed' in log
        elapsed=re.findall(r'depth (\d+), development=(\w+): (\S+)',log)
        site=re.search(r'panicked at ([^\n]+):\n([^\n]+)',log)
        entry=dict(pair=pair+1,tree=source,exit=code,command=scrub(shlex.join(cmd),work).strip(),
                   passed_steps=elapsed,bindings=bindings)
        if site:
            entry.update(panic=site[1],detail=site[2])
        assert (not code and len(elapsed)==4) or (code and site),entry
        report['runs'].append(entry)
        out.write_text(json.dumps(report,indent=2)+'\n')
        print(pair+1,source,code,entry.get('detail',''),flush=True)
if any(row['exit'] for row in report['runs']):
    sys.exit(1)
