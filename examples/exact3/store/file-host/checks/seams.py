"""Validate shared imports, typed edits, the Rust overlay and joined wasm32."""
from pathlib import Path
from collections import defaultdict
import csv, gzip, hashlib, json, os, re, subprocess, sys, tempfile

sys.path.insert(0,'oracle')
import links
import replay
import retire

def tests(journal_only=False):
    src='\n'.join(p.read_text() for p in sorted(Path('shared').glob('name_tests.lsrk' if journal_only else '*_tests.lsrk')))
    rows=Path('checks/retire.txt').read_text().splitlines()
    assert len(rows)==525
    for n in range(0,len(rows),35):
        trace=bytes.fromhex(''.join(rows[n:n+35]))
        value=''.join(f'\\x{c:02x}' for c in trace)
        src+=f'\n@export_abi\npub fn test_fh_journal_{n}() -> bool:\n\tfacets fuel\n\treturn probe_journal(b"{value}")\n'
    return src

def imports(src):
    modules=defaultdict(list)
    for line in re.findall(r'^from ".*" import .*$',src,re.M):
        path,names=line.split(' import ')
        for n in names.split(', '):
            if n not in modules[path]:modules[path].append(n)
    header='\n'.join(k+' import '+', '.join(v) for k,v in modules.items())
    return header+'\n'+re.sub(links.IMPORT,'',src,flags=re.M)

def small(journal_only=False):
    deps=[]
    for row in Path('handles/oracle/imports.txt').read_text().splitlines():
        src,name=row.split()
        text=Path(src).read_text()
        i=text.index('fn '+name+'(')
        deps.append(text[i:text.index('\n\n',i)])
    return imports('\n'.join(deps+[Path('handles/retire.lsrk').read_text(),
                     Path('handles/directory.lsrk').read_text(),tests(journal_only)]))

def vectors():
    import group
    rows=Path('oracle/vectors.txt').read_text().splitlines()+Path('core/oracle/vectors.txt').read_text().splitlines()
    with gzip.open('oracle/service.txt.gz','rt') as f:
        rows.extend(s.split(' ',1)[1] for s in f.read().splitlines())
    count=len(rows)
    code=replay.tests(rows)
    for entry in csv.DictReader(open('GROUPS.tsv'),delimiter='\t'):
        name=entry['group']
        if name=='core':continue
        group.group=Path(name)
        group.oracle=group.group/'oracle'
        group.deps.clear()
        sys.argv.append('mutant')
        group.setup()
        sys.argv.pop()
        data=(group.oracle/'vectors.txt').read_text().splitlines()
        count+=len(data)
        if name=='store':count+=len((group.oracle/'ledger.txt').read_text().splitlines())
        code+='\n'+group.check_code(data).replace('test_fh_group_',f'test_fh_{name}_vec_')
    return code,count

def invoke(work,*cmd):
    # A mutated index decrement can leave wasm looping indefinitely.
    # A hung program is a failed test. The ordinary graph has no time cap.
    cap=30 if cmd[0]=='node' and sys.argv[1:2]==['sample'] else None
    p=subprocess.run(cmd,cwd=work,capture_output=True,text=True,timeout=cap)
    if p.returncode:
        (work/'seam-failure.log').write_text(p.stderr+p.stdout)
        raise RuntimeError(p.stderr[:1800]+p.stdout[:1200])
    return p.stdout

def wasm(work,source):
    names=re.findall(r'^pub fn (test_fh_\w+)\(',source,re.M)
    assert len(names)==len(set(names))>0
    digest,modules=links.stage(source,work)
    (work/'portable.lsrk').write_text(source)
    (work/'tests.json').write_text(json.dumps(names))
    invoke(work,os.environ['LASER'],'build','portable.lsrk','--release','--lean','--target=wasm32')
    record=json.loads(invoke(work,'node',Path('oracle/portable.cjs').resolve()))
    assert record['passed']==len(names)
    refused=re.findall(r'^pub fn (refuse_fh_\w+)\(',source,re.M)
    if refused:
        (work/'refusals.json').write_text(json.dumps(refused))
        record.update(json.loads(invoke(work,'node',Path('checks/refusals.cjs').resolve())))
        assert record['contracts']==len(refused)
    return dict(record,sha256=digest,modules=modules,build='wasm32 --release --lean')

def executed(result, source):
    assert result['ok'] and result['passed']==source.count('pub fn test_fh_')>0
    assert set(result['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    if result.get('test_report_version')==2:
        assert not result['entry_errors']
        entry,=result['entries']
        assert entry['status']=='complete' and len(entry['tests'])==result['passed']
        assert all(t['status']=='passed' for t in entry['tests'])
        return entry['path']


def combined(work):
    os.environ['CARGO_TARGET_DIR']=str(work)
    os.environ.setdefault('RUST_TREE',str(work))
    import run
    import runpy
    runpy.run_path('volume/oracle/web_slots.py')
    assert Path('shared/wh_rate.lsrk').read_bytes()==Path('vendor/web-host/rate.lsrk').read_bytes()
    src=small()
    digest,modules=links.stage(src,work)
    (work/'seams.lsrk').write_text(src)
    proof=json.loads(invoke(work,run.laser,'verify','seams.lsrk','--lean','--json'))
    # The single-module scalar falsifier in this compiler cannot load
    # siblings. Require an exact diagnosis for every reported exception.
    # The graph-aware Pilot arm below must still execute every test.
    assert proof["ok"] and proof["lean_certify_ok"]
    unsupported=[]
    if proof["counterexamples"]:
        explain=invoke(work,run.laser,'verify','seams.lsrk','--lean','--explain')
        findings=[line for line in explain.splitlines() if 'FALSIFIED (' in line]
        for line in findings:
            assert 'Unsupported("cross-module call ' in line and 'requires PilotState::new_program")' in line,line
            name=line.split("PBT) ")[1].split(":")[0]
            assert name.startswith(("test_fh_","refuse_fh_")),line
            unsupported.append(name)
        assert len(unsupported)==proof["counterexamples"]
    result=json.loads(invoke(work,run.laser,'test','seams.lsrk','--json'))
    entry=executed(result,src)
    if entry: assert Path(entry).name=='seams.lsrk'
    info=dict(shared=dict(arms=result['arms'],passed=result['passed'],sha256=digest,modules=modules))
    if entry:
        info['shared'].update(report_version=2,completed=Path(entry).name)
    info["fixtures"]=dict(approved=proof["lean_approved_sites"],residual=proof["lean_total_sites"]-proof["lean_approved_sites"],counterexamples=proof["counterexamples"],unsupported_cross_module_probes=unsupported)
    # Reuse only an unchanged per-module proof. The joined test arms,
    # production join, ABI controls and wasm32 replay always run.
    cache=work/'proofs'
    cache.mkdir(exist_ok=True)
    tool_key=hashlib.sha256()
    for env in ('LASER','LASER_LEAN_CHECK'):
        tool_key.update(hashlib.sha256(Path(os.environ[env]).read_bytes()).digest())
    tool_key.update(Path(__file__).read_bytes())
    info['modules']={}
    info['reused_proofs']=[]
    for module in sorted(Path('shared').glob('*.lsrk')):
        if module.stem.endswith('_tests'): continue
        key=tool_key.copy()
        for p in [module,*links.graph(module.read_text()).values()]:
            raw=p.read_bytes()
            assert raw==(work/p.name).read_bytes()
            key.update(p.name.encode()+b'\0'+hashlib.sha256(raw).digest())
        previous=cache/(module.stem+'.json')
        record=json.loads(previous.read_text()) if previous.exists() else {}
        if os.environ.get('FH_RESUME')=='1' and record.get('key')==key.hexdigest():
            proof=record['proof']
            info['reused_proofs'].append(module.name)
        else:
            proof=json.loads(invoke(work,run.laser,'verify',module.name,'--lean','--json'))
        assert proof['ok'] and proof['lean_certify_ok'] and not proof['counterexamples'],(module,proof['counterexamples'])
        previous.write_text(json.dumps(dict(key=key.hexdigest(),proof=proof)))
        info['modules'][module.name]=dict(approved=proof['lean_approved_sites'],residual=proof['lean_total_sites']-proof['lean_approved_sites'])
    if (run.reference/'file-host/src/native/retire.rs').exists():
        # Independent sweeps apply only to the compiler that ran them.
        # Every compiler separately checks all targeted mutations.
        import ledger_sweeps
        saved=json.loads(ledger_sweeps.report.read_text())
        if saved['compiler_sha256']==run.evidence['compiler_sha256']:
            info['store_sweep']=ledger_sweeps.verify(run.pin)
        info['retirement']=retire.compare(work,run.reference)
    import deny
    info['boundary_controls']=deny.confirm()
    code,n=vectors()
    complete=imports((work/'joined.lsrk').read_text()+'\n'+tests()+'\n'+code)
    info['wasm32']=dict(wasm(work,complete),vectors=n,retire_snapshots=525)
    (work/'targets.json').write_text(json.dumps(info,indent=2)+'\n')
    print(info)

if __name__=='__main__':
    if sys.argv[1]=='sample':
        with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as d:
            module=sys.argv[2] if len(sys.argv)>2 else None
            if module and module not in ('name_journal','name_ops','directory'):
                src=Path('shared',module+'_tests.lsrk').read_text()
            else:
                src=small()
            print(wasm(Path(d),src))
    else:
        combined(Path(sys.argv[1]).resolve())
