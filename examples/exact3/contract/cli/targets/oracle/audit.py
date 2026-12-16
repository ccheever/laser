"""Probe the joined, vector-backed wasm tests. Retain the actual sampled rows."""
from pathlib import Path
import csv
import json
import shutil
import sys
import check as c
from join import join


def audit(cases, files=None):
    root = c.work/'audit'
    root.mkdir(exist_ok=True)
    source = join(c.here,root)
    prefix = source[:source.index((c.here/'module_targets.lsrk').read_text().expandtabs(2))]
    (root/'prefix').write_text(prefix)
    (root/'tests').write_text(cases)
    names = (c.here/'ORDER').read_text().split()
    for f in [*(c.here/f for f in names), c.here/'ORDER',c.oracle/'mutate.py',c.oracle/'wasm.js']:
        shutil.copyfile(f,root/f.name)
    command = 'if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; exec python3 mutate.py'
    for name in files or names:
        table=c.work/(name+'.tsv')
        table.unlink(missing_ok=True)
        args=['kmutate',name,'--root','.','--run',command,'--max','4','--seed','1',
              '--timeout','240','--jobs','2','--out',table]
        output=c.run(2,'audit_'+name,args,cwd=root,audit=True)
        print(output[-750:],flush=True)
        rows=list(csv.DictReader(table.open(),delimiter='\t'))
        assert len(rows)==4 and all(r['result'] in ('refused','SURVIVED') for r in rows)
        item=c.evidence['rungs']['2'][-1]
        item['mutations']=len(rows)
        item['refused']=sum(r['result']=='refused' for r in rows)
        item['survivors']=[r for r in rows if r['result']=='SURVIVED']
        c.save()


if __name__=='__main__':
    from driver import tests
    c.log=c.work/'audit.json'
    audit(tests()[0],sys.argv[1:])
