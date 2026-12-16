"""Rebuild private Rust oracle and replay the recorded rows in three K builds."""
import csv
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import subprocess
import sys

here = Path.cwd()
oracle = here / 'oracle'
env = os.environ
rust = Path(env['RUST_TREE']).resolve() if env.get('RUST_TREE') else None
target = Path(env['CARGO_TARGET_DIR']).resolve()
w = target / 'cli-modules'
w.mkdir(exist_ok=True, parents=True)
env['TMPDIR'] = str(w)
laser = env['LASER']
evidence = dict(exact3_pin=env['EXACT3_PIN'], compiler_pin=env['K_PIN'],
                host=platform.platform(), rungs={'1':[], '2':[], '3':[]})

def clean(s):
    s=s.replace(sys.executable,'python3')
    for path, name in [(w,'WORK'),(rust,'RUST_TREE'),(here,'GROUP'),(here.parent,'CLI'),
                       (laser,'LASER'),(target,'CARGO_TARGET_DIR')]:
        if path:
            s=s.replace(str(path),'$'+name)
    return s

def run(rung, name, args, cwd=w, refuse=False, bypass=False, substitute=False, discard=False, records=None):
    print(name,flush=True)
    p=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (w/(name+'.log')).write_bytes(p.stdout)
    s=p.stdout.decode(errors='replace')
    item=dict(name=name,command=clean(shlex.join(map(str,args))),cwd=clean(str(cwd)),exit=p.returncode)
    if records is None:
        records=evidence['rungs'][str(rung)]
    records.append(item)
    if m:=re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean',s):
        item.update(approved=int(m[1]),residual=int(m[2])-int(m[1]))
    if m:=re.search(r'LEAN (?:CHECKED \(.*?ms, )?(\d+)/(\d+)',s):
        item.update(approved=int(m[1]),residual=int(m[2])-int(m[1]))
    if args[:2]==[laser,'test']:
        report=json.loads(s)
        entry,=report['entries']
        assert report['test_report_version']==2 and report['entry_errors']==0
        assert entry['path']==args[2] and entry['status']=='complete' and entry['error'] is None
        assert report['arms']==['native-o3','native-asan-ubsan','pilot']
        assert report['fuel_exhausted']==0
        expected=re.findall(r'(?m)^(?:pub )?fn (test_\w+)\(', (cwd/args[2]).read_text())
        tests=entry['tests']
        assert expected and [t['name'] for t in tests]==expected
        assert all(t['status'] in ('passed','failed') for t in tests)
        failed=[t['name'] for t in tests if t['status']=='failed']
        assert report['failed']==len(failed) and report['passed']==len(tests)-len(failed)
        assert report['ok']==(not failed) and p.returncode==int(bool(failed))
        item.update(passed=report['passed'],tests=len(tests),status=entry['status'],arms=report['arms'])
        if refuse:
            item['failed_tests']=failed
            item['refused']=any(t.startswith('test_cli_') for t in failed)
    if substitute or discard:
        reason='discarded K answer for op 3' if discard else 'no K call for op 3'
        item['refused']=bool(p.returncode and reason in s)
        if name.endswith('_verified'):
            item['matching_rows']=sum(line.count('\t')==5 for line in s.splitlines())
    if bypass:
        item["refused"]=bool(p.returncode and "assertion `left == right` failed" in s and "4294967295" in s)
    if not (item['refused'] if (refuse or bypass or substitute or discard) else p.returncode==0):
        item['error']=clean(s[-1600:])
        print(s[-2500:])
        raise RuntimeError(name)
    return s

def reference():
    if rust is None:
        raise SystemExit('set RUST_TREE to the pinned Exact3 checkout')
    version=subprocess.check_output(['rustc','--version'],text=True).strip()
    evidence['rustc_version']=version
    assert version.split()[1] in (rust/'rust-toolchain.toml').read_text()
    log=run(2,'artifacts',['cargo','build','--offline','--locked','--message-format=json','-p','contract','--lib'],rust)
    files=[Path(f) for line in log.splitlines() if line.startswith('{')
           for f in json.loads(line).get('filenames',[]) if f.endswith(('.rlib','.so','.dylib'))]
    args=['--edition=2024','-O','harvest.rs','-o','harvest']
    for lib in ['contract','contract_syntax','exact_kernel_style','serde_json']:
        file=next(f for f in files if f.name.split('-')[0].split('.')[0]=='lib'+lib)
        args.extend(['--extern',lib+'='+str(file)])
    for directory in sorted({p.parent for p in files}):
        args.extend(['-L','dependency='+str(directory)])
    (w/'rust.args').write_text('\n'.join(args)+'\n')
    src=rust/'contract/cli/src'
    # Capture the source strings built by the pinned test code. Only
    # the fixture copy is instrumented. The reference bodies stay intact.
    test=(src/'modules.rs').read_text().split('mod tests {',1)[1]
    test=test.split('let errors = desugar')[0].replace('use super::*;', 'use contract_syntax::*;')
    test=re.sub(r'#\[test\]\s*fn declare_\w+\(\)', 'pub fn run()',test)
    fmt=(src.parent/'tests/it/modules.rs').read_text().split('let out =')[0]
    fmt=fmt[fmt.index('const HEAD'):].replace('#[test]','')
    (w/'fixture.rs').write_text(fmt+'crate::cases::dotted(&src); }\n'+test+
        'crate::cases::case(&file,&[],false); } fmt_keeps_a_dotted_keyword_tight(); }')
    shutil.copyfile(oracle/'cases.rs',w/'cases.rs')
    for f in ['modules.rs','module_events.rs','shape_schema.rs']:
        shutil.copyfile(src/f,w/f)
    s=(src/'shape_schema.rs').read_text()
    (w/'bounded.txt').write_text(json.loads(re.search(r'contract_syntax::parse\((".*")\)',s)[1]))
    for f in [oracle/'harvest.rs',oracle/'adapter/store.rs']:
        shutil.copyfile(f,w/f.name)
    run(2,'compile_oracle',['rustc','@rust.args'])
    return run(2,'harvest',['./harvest'])

def lit(h):
    return 'b"'+''.join('\\x%02x'%x for x in bytes.fromhex(h))+'"'

def stage():
    from join import join
    code=join()
    (w/'modules.lsrk').write_text(code)
    replay=(oracle/'compare.lsrk').read_text()+'\n'+(oracle/'replay.lsrk').read_text()
    cases=list(csv.reader((oracle/'vectors.tsv').open(),delimiter='\t'))
    evidence['vectors']=len(cases)
    for i,(name,a,c,data,text,expected) in enumerate(cases):
        op=['same','written','schema','reason','expand','bind','outer','missing_scope','invalid_sub'].index(name)
        replay+=f'\npub fn test_cli_modules_{name}_{i}() -> bool:\n\treturn cli_m_replay(op: {op}, a: {a}, c: {c}, data: {lit(data)}, text: {lit(text)}, expected: {lit(expected)})\n'
    joined=code+'\n'+replay
    names=re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) (\w+)',joined,re.M)
    assert len(set(names))==len(names), 'duplicate declaration in joined K'
    evidence['declarations']=len(names)
    (w/'tests.lsrk').write_text(joined)
    return code,replay

def versions():
    base=Path('../../../base/snapshot')
    latest=max(x for x in base.iterdir() if x.is_dir())
    files={}
    for path in sorted(Path('vendor/base').rglob('*.lsrk')):
        rel=path.relative_to('vendor/base')
        assert (latest/rel).read_bytes()==path.read_bytes(), 'stale base '+str(rel)
        files[str(rel)]=latest.name
    print('base snapshot',latest.name,', '.join(files))
    evidence['base']=files

def build():
    versions()
    code,replay=stage()
    (w/'abi').mkdir(exist_ok=True)
    run(1,'check',[laser,'check','modules.lsrk'])
    run(1,'build',[laser,'build','modules.lsrk','--release','--lean','--static-lib','libmodules.a','--emit-abi','abi'])
    return code,replay

def test_command(path):
    return [laser,'test',path,'--json','--native-timeout-ms','3600000']

def faults(code,replay,slots):
    def seed(row):
        name,before,after=row
        assert code.count(before)==1, before
        path='fault_'+name+'.lsrk'
        records=[]
        with slots:
            (w/path).write_text(code.replace(before,after)+'\n'+replay)
            run(2,'fault_'+name,test_command(path),refuse=True,records=records)
        return records[0]
    with ThreadPoolExecutor(max_workers=4) as pool:
        rows=list(csv.reader((oracle/'faults.tsv').open(),delimiter='\t'))
        assert len({row[0] for row in rows})==len(rows)
        evidence['rungs']['2'].extend(pool.map(seed,rows))

def mutations(code,replay,slots):
    from audit import audit
    results=[]
    def key(r):
        return tuple(r[k] for k in ('file','line','was','became'))
    known={key(r):r['reason'] for r in csv.DictReader(Path('mutation-survivors.tsv').open(),delimiter='\t')}
    for record in audit(w,code,replay,slots):
        results.append(record)
        print(record['name'], [r['result'] for r in record['results']],flush=True)
        for r in record['results']:
            if r['result']=='SURVIVED' and key(r) in known:
                r['equivalent']=known[key(r)]
            elif r['result']!='refused':
                evidence['failed_steps'].append(record['name'])
        if not any('test' in r['replay'] for r in record['results']):
            evidence['failed_steps'].append(record['name']+' no failing test')
    return results

def main(mode):
    import native
    import suites
    evidence['failed_steps']=[]
    if mode=='harvest':
        reference()
        return
    if mode!='k':
        assert reference()==(oracle/'vectors.tsv').read_text(), 'Rust reference changed'
    code,replay=build()
    if mode=='k':
        run(2,'replay',test_command('tests.lsrk'))
        return
    native.compile_native(w,oracle,rust,run)
    output=run(2,'benchmark',['./native','bench'])
    Path('baseline.txt').write_text(output)
    if mode=='bench':
        print(output,end='')
        return
    checked=native.adapter_vectors(w,oracle,run)
    evidence['rungs']['2'][-1]['cases']=checked
    wide=run(2,'wide',['./verified','wide'])
    timings=[dict(zip(('keys','rust_ns','k_ns'),map(int,line.split()))) for line in wide.splitlines() if line[:1].isdigit()]
    assert [t['keys'] for t in timings]==[10000,20000,40000]
    evidence['rungs']['2'][-1]['timings']=timings
    from threading import Semaphore
    slots=Semaphore(1)
    def integrate():
        try:
            return suites.integrate(w,oracle,target,evidence,clean)
        finally:
            slots.release(2)
    with ThreadPoolExecutor(max_workers=2) as pool:
        # Cargo has two jobs. Run at most two separate K processes alongside it.
        integrated=pool.submit(integrate)
        audit=pool.submit(mutations,code,replay,slots)
        native.bypass(w,oracle,run)
        cycles=run(2,'cycles',['./native','cycles'])
        assert cycles==(oracle/'cycles.tsv').read_text()
        evidence['rungs']['2'][-1]['cases']=len(cycles.splitlines())
        run(2,'replay',test_command('tests.lsrk'))
        assert evidence['rungs']['2'][-1]['passed']==replay.count('pub fn test_cli_')
        n=native.wasm(w,oracle,laser,run)
        evidence['rungs']['2'][-1]['passed']=n
        counts=native.generated(w,oracle,laser,run)
        evidence['generated']=dict(line.split(' ',1) for line in counts.splitlines())
        assert set(evidence['generated'])=={'debug','color','utf8','json'}
        evidence['json']=evidence['generated']['json']
        slots.release()
        faults(code,replay,slots)
        if not integrated.result():
            evidence['failed_steps'].append('integration')
        evidence['rungs']['2'].extend(audit.result())
    if evidence['failed_steps']:
        print('Failed:',', '.join(evidence['failed_steps']))
        raise SystemExit(1)

if __name__=='__main__':
    mode=sys.argv[1:] or ['all']
    if mode not in (['all'],['bench'],['harvest'],['k']):
        raise SystemExit('usage: ./check.sh [bench|k|harvest]')
    try:
        main(mode[0])
    except Exception as e:
        evidence.setdefault('failed_steps',[]).append(clean(str(e)))
        raise
    finally:
        if mode==['all']:
            Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
