"""Build just the selected file and its committed comparisons for each fault."""
import csv,hashlib,json,os,shutil,subprocess,sys,tempfile
from pathlib import Path

def digest(data):
    return hashlib.sha256(data).hexdigest()

def trial():
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as d:
        src=Path('subject.lsrk').read_text()+Path('tests.inc').read_text()
        Path(d,'tests.lsrk').write_text(src)
        subprocess.run([os.environ['LASER'],'build','tests.lsrk','--dev','--lean','--target=wasm32','-o','tests.wasm'],check=True,cwd=d)
        subprocess.run(['node',str(Path('wasm.js').resolve()),str(src.count('pub fn test_at_lists_'))],cwd=d,check=True)

def audit(root,work,version,suites):
    store=Path('oracle/survey.json')
    existing=json.loads(store.read_text()) if store.exists() else {}
    results={}
    cmd='if [ -n "${CHECK_SHELL_INIT:-}" ]; then . "$CHECK_SHELL_INIT"; fi; python3 -B survey.py trial'
    for path,(tests,rows) in suites.items():
        identity=dict(compiler=version,implementation=digest(Path(path).read_bytes()),
                      tests=digest(tests.encode()),vectors=digest(json.dumps(rows).encode()),
                      script=digest(Path(__file__).read_bytes()),wasm=digest(Path('oracle/wasm.js').read_bytes()))
        if existing.get(path,{}).get('identity')==identity:
            results[path]=existing[path]
            continue
        with tempfile.TemporaryDirectory(dir=work) as tmp:
            d=Path(tmp)
            shutil.copyfile(path,d/'subject.lsrk')
            shutil.copyfile(__file__,d/'survey.py')
            shutil.copyfile('oracle/wasm.js',d/'wasm.js')
            (d/'tests.inc').write_text(tests)
            report=work/(path+'.tsv')
            report.unlink(missing_ok=True)
            p=subprocess.run(['kmutate','subject.lsrk','--root','.','--max','3','--jobs','1',
                              '--timeout','600','--seed','1','--run',cmd,'--out',str(report)],cwd=d)
            if p.returncode not in [0,1] or not report.exists(): raise RuntimeError(path)
            faults=list(csv.DictReader(report.read_text().splitlines(),delimiter='\t',quoting=csv.QUOTE_NONE))
            assert faults
            for f in faults: f.pop('seconds',None)
            results[path]=dict(identity=identity,mutations=faults)
            print(path,faults,flush=True)
            store.write_text(json.dumps({**existing,**results},indent=2)+'\n')
    assert set(results)==set(suites)
    survivors=[(k,f) for k,v in results.items() for f in v['mutations'] if f['result']!='refused']
    if survivors: raise ValueError(survivors)
    return sum(len(v['mutations']) for v in results.values())

if __name__=='__main__':
    if sys.argv[1:]==['trial']: trial()
    else:
        import check
        from collections import defaultdict
        groups={'flick':'cadence','paging':'walk','recycle':'requests parent',
                'measurements':'sessions counts corpus','engine':'width chrome','trees':'trees',
                'probes':'child scroll symbol probe wake'}
        suites={}
        for path in Path('order').read_text().splitlines():
            if path=='patch.lsrk':
                from patches import make
                rows=json.loads(Path('oracle/sources.json').read_text())['rows']
                suites[path]=make(rows).replace('pub fn test_', '@export_abi\npub fn test_'),rows
                continue
            kinds=groups[Path(path).stem].split()
            rows=[r for r in map(json.loads,Path('oracle/vectors.jsonl').read_text().splitlines()) if r[0] in kinds]
            tests=''.join(f'\n@export_abi\npub fn test_at_lists_{kind}_{i}() -> bool:\n\tfacets fuel\n\t{check.case(kind,args)}\n'
                        for i,(kind,*args) in enumerate(rows))
            extra=Path('oracle')/(Path(path).stem+'_misuse.lsrk')
            if extra.exists(): tests+=extra.read_text().replace('pub fn test_', '@export_abi\npub fn test_')
            suites[path]=tests,rows
        print(audit(check.root,check.work,check.run([check.laser,'--version']).strip(),suites))
