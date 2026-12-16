"""Probe the joined, vector-backed wasm tests. Retain the actual sampled rows."""
import csv
import shutil
import sys
import check as c
from join import join


def audit(cases, files=None):
    root = c.work/('specific' if files==['specific'] else 'audit')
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
    if files is None or 'specific' in files:
        specific_faults(root)
    for name in files or names:
        if name in ('diagnostics','specific'):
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
    inject(root, [
        ('plan_target.lsrk','target_omit','return cli_diagnostic_push(', 'return rows.len==0 or cli_diagnostic_push('),
        ('plan_target.lsrk','target_id','contract-module-target-unsupported','contract-module-target-unsupportex'),
        ('diagnostic.lsrk','compile_omit','if not cli_diagnostic_push(', 'if rows.len!=0 and not cli_diagnostic_push('),
        ('diagnostic.lsrk','compile_id','id:,message:,span: 0','id: message,message:,span: 0'),
    ])


def specific_faults(root):
    # Output-level changes must reach an assertion, not just fail to build.
    faults=[]
    for file, ids in [
        ('roster', 'manifest-unknown-key contract-use-local manifest-package-unused manifest-package-unlisted'),
        ('preflight', 'manifest-grant-missing manifest-grant-scope-owed manifest-usage-description-missing manifest-android-permission-missing manifest-config-missing contract-module-target-unsupported'),
        ('legacy', 'manifest-config-missing manifest-value'),
        ('entries','manifest-target-unknown'),
        ('plan_target','contract-use-standard-unavailable'),
        ('declarations','contract-use-declaration'),
        ('providers','bake-implementation-ambiguous bake-implementation-missing'),
    ]:
        for code in ids.split():
            faults.append((file+'.lsrk',file+'_'+code,code,code+'-mutated'))
    faults.extend([
        ('module_targets.lsrk','sidecar_path','.admission.json','.admission.jsom'),
        ('paths.lsrk','scope','i!=0 and specifier','i==0 and specifier'),
        ('paths.lsrk','portable','path[end]==58','path[end]==59'),
        ('slices.lsrk','request','schema:', 'schena:'),
        ('entries.lsrk','capture','and not wrist','and wrist'),
        ('entries.lsrk','hosts','dst[n]=as_u8(i)','dst[n]=as_u8(i+1)'),
        ('ordered.lsrk','ordering','if cmp>0:', 'if cmp<0:'),
        ('interface.lsrk','inherit','grant=inherited','grant=MS_NONE'),
        ('diagnostic.lsrk','projection','b"severity"','b"severitx"'),
        ('ranges.lsrk','hyphen','w: hi)>0','w: hi)>=0'),
        ('providers.lsrk','eligibility','b"implementation"','b"implementatiox"'),
        ('sources_preflight.lsrk','primary','return i','return i+1'),
        ('sources_preflight.lsrk','refusal','b"manifest-"','b"manifest_"'),
        ('components.lsrk','closure','count: cursor','count: cursor+1'),
        ('operations.lsrk','imports','if cli_pf_true(s,imported) or','if cli_pf_true(s,imported) and'),
    ])
    inject(root, faults)


def inject(root, faults):
    for file, label, old, new in faults:
        path = root/file
        original = path.read_text()
        assert old in original, (file, old)
        path.write_text(original.replace(old,new))
        try:
            c.run(2,label,['python3','mutate.py'],cwd=root,negative=True)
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
    c.log=c.work/('specific.json' if sys.argv[1:]==['specific'] else 'audit.json')
    audit(tests()[0],sys.argv[1:] or None)
    verify()
