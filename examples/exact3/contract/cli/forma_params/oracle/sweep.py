import csv, hashlib, json, os, shutil, subprocess,sys,tempfile
from pathlib import Path
import check as c

base=['words','index','levels','answers','queries']
all_modules=c.modules+['flow_rows','node_ids','name_rows']
def sweep(name,update):
    with tempfile.TemporaryDirectory(dir=c.work) as d:
        root=Path(d)
        if name in ('instances','node_ids'):
            import nodes
            shutil.copy('node_ids.lsrk',root)
            subset=base+['uses','spans','instances']
            tests=nodes.tests(c.oracle,c.literal)
        elif name in ('plan_reads','flow_rows'):
            import plan
            shutil.copy('flow_rows.lsrk',root)
            subset=['width']+base+['reads','sites','plan_reads']
            (root/'width.lsrk').write_text(Path('vendor/core-eval/wire.lsrk').read_text().splitlines()[0]+'\n')
            tests=plan.tests(c.oracle,c.literal,name)
        elif name=='reads':
            import bytecode
            subset=['width','reads']
            (root/'width.lsrk').write_text(Path('vendor/core-eval/wire.lsrk').read_text().splitlines()[0]+'\n'+next(l for l in Path('index.lsrk').read_text().splitlines() if l.startswith('const CLI_FP_NONE'))+'\n')
            tests=bytecode.tests(c.oracle,c.literal)
        elif name=='spans':
            import spans
            subset=base+['uses','spans']
            tests=spans.tests(c.oracle,c.literal)
        elif name=='policy':
            import providers,policy
            providers.stage(root)
            subset=base+['params','policy']
            tests=policy.tests(c.oracle,c.literal)
        elif name in ('diagnostic','projection'):
            import providers,diagnostic,projection
            providers.stage(root)
            subset=base+['params']+(['policy','components'] if name=='projection' else [])+[name]
            tests=(projection if name=='projection' else diagnostic).tests(c.oracle,c.literal)
        elif name in ('name_rows','steps'):
            import steps
            shutil.copy('name_rows.lsrk',root)
            subset=base+['steps']
            tests=steps.tests(c.oracle,c.literal)
        elif name=='library':
            import library
            subset=base+['library']
            tests=library.tests(c.oracle,c.literal)
        elif name=='visitors':
            import visitors
            subset=base+['visitors']
            tests=visitors.tests(c.oracle,c.literal)
        elif name=='components':
            import components
            subset=base+['components']
            tests=components.tests(c.oracle,c.literal)
        elif name=='sites':
            import sites
            subset=base+['sites']
            tests=sites.tests(c.oracle,c.literal)
        elif name in ['params','uses']:
            import providers,extra
            subset=base+['params','uses']
            providers.stage(root)
            tests=extra.tests(c.oracle,c.literal)
        else:
            subset=base[:1] if name=='words' else base
            tests=c.cases()
            if name=='words': tests=tests.split('fn cli_fp_case(')[0]
            else: tests='fn cli_fp_case('+tests.split('fn cli_fp_case(',1)[1]
        for f in (c.here/'vendor/base').glob('*.lsrk'):
            if name=='reads' or (f.stem=='fields' and name in base): continue
            shutil.copy(f,root)
        if name not in ['words','reads']: shutil.copy(c.here.parent/'shared.lsrk',root)
        for f in subset:
            if f!='width': shutil.copy(f+'.lsrk',root)
        for f in ('fault.py','wasm.js'): shutil.copy(c.oracle/f,root)
        if name in ('components','sites','spans','flow_rows','plan_reads','diagnostic','projection','visitors','name_rows','steps','library'):
            runner=root/'fault.py'
            runner.write_text(runner.read_text().replace('args,text=True','args,text=True,timeout=8 if args[0]=="node" else 90'))
        (root/'vectors').write_text(tests)
        (root/'order').write_text(''.join(m+'.lsrk\n' for m in subset)+'vectors\n')
        archive=c.oracle/'sweeps'
        archive.mkdir(exist_ok=True)
        record=archive/(name+'.json')
        log=archive/(name+'.tsv')
        pin=subprocess.check_output([c.laser,'--version'],text=True).strip()
        hashes={p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(root.iterdir())}
        cmd=['kmutate',name+'.lsrk','--root','.','--fast','python3 fault.py fast','--run','python3 fault.py full','--max','40','--jobs','2','--out','$LOG']
        evidence=dict(compiler=pin,files=hashes,command=cmd)
        if not record.exists() or any(json.loads(record.read_text()).get(k)!=v for k,v in evidence.items()):
            assert update, 'stale sweep '+name
            subprocess.run(["python3","fault.py","fast"],cwd=root,check=True)
            log.unlink(missing_ok=True)
            assert subprocess.run(cmd[:-1]+[str(log)],cwd=root).returncode in (0,1)
        rows=list(csv.DictReader(log.open(),delimiter='\t'))
        assert rows
        evidence.update(sha256=hashlib.sha256(log.read_bytes()).hexdigest(),seeded=len(rows),refused=sum(x['result']=='refused' for x in rows))
        if update: record.write_text(json.dumps(evidence,indent=2)+'\n')
        assert evidence==json.loads(record.read_text())
        return evidence
if __name__=='__main__':
    for m in sys.argv[1:] or all_modules: sweep(m,True)

def verify():
    leftovers=set()
    summary={}
    for name in all_modules:
        record=sweep(name,False)
        summary[name]={k:record[k] for k in ('command','seeded','refused','sha256')}
        with (c.oracle/'sweeps'/(name+'.tsv')).open() as f:
            for r in csv.DictReader(f,delimiter='\t'):
                assert r['result'] in ('refused','SURVIVED')
                if r['result']=='SURVIVED':
                    leftovers.add((r['file'],r['line'],r['became']))
        assert record['seeded']=={'flow_rows':34,'node_ids':23}.get(name,40) and record['refused']>0
    with open('mutation-survivors.tsv') as f:
        ledger={(r['file'],r['line'],r['change']) for r in csv.DictReader(f,delimiter='\t') if r['reason']}
    assert leftovers==ledger, (leftovers-ledger,ledger-leftovers)
    return summary
