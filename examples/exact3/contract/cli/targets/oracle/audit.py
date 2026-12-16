"""Probe the joined, vector-backed wasm tests. Retain the actual sampled rows."""
import csv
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
    if files is None or 'diagnostics' in files:
        diagnostic_faults(root)
    for name in files or names:
        if name=='diagnostics':
            continue
        table=c.work/(name+'.tsv')
        table.unlink(missing_ok=True)
        args=['kmutate',name,'--root','.','--run',command,'--max','4','--seed','1',
              '--timeout','240','--jobs','2','--out',table]
        output=c.run(2,'audit_'+name,args,cwd=root,audit=True)
        print(output[-750:],flush=True)
        rows=list(csv.DictReader(table.open(),delimiter='\t'))
        assert len(rows)==4 and all(r['result'] in ('refused','SURVIVED') for r in rows)
        item=c.evidence['rungs']['2'][-1]
        item['sample'] = [{k: row[k] for k in ('line','was','became','result')} for row in rows]
        item['mutations']=len(rows)
        item['refused']=sum(r['result']=='refused' for r in rows)
        item['survivors']=[r for r in rows if r['result']=='SURVIVED']
        c.save()

def diagnostic_faults(root):
    # A bypass at the entry point would not test consumption of the rows.
    for file, label, old, new in [
        ('plan_target.lsrk','target_omit','return cli_diagnostic_push(', 'return rows.len==0 or cli_diagnostic_push('),
        ('plan_target.lsrk','target_id','contract-module-target-unsupported','contract-module-target-unsupportex'),
        ('diagnostic.lsrk','compile_omit','if not cli_diagnostic_push(', 'if rows.len!=0 and not cli_diagnostic_push('),
        ('diagnostic.lsrk','compile_id','id:,message:,span: 0','id: message,message:,span: 0'),
    ]:
        path = root/file
        original = path.read_text()
        assert original.count(old)==1
        path.write_text(original.replace(old,new))
        try:
            output=c.run(2,label,['python3','mutate.py'],cwd=root,negative=True)
            result=c.evidence['rungs']['2'][-1]
            result.update(file=file,was=old,became=new)
            c.save()
        finally:
            path.write_text(original)


def verify():
    bad=[x['name'] for x in c.evidence['rungs']['2'] if x.get('survivors')]
    if bad:
        raise SystemExit('surviving mutations in '+', '.join(bad))


if __name__=='__main__':
    from driver import tests
    c.log=c.work/'audit.json'
    audit(tests()[0],sys.argv[1:] or None)
    verify()
