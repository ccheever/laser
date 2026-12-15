import json, os, platform, re, shutil, subprocess, sys
from pathlib import Path
from native import grammar,link,native
from integration import integrate, negative, feed_probe
from gate import assess
from gate_tests import gate_tests
from modules import modules, wasm_tests
from mutate import sample
from targeted import targeted
from bypass import controls
from concurrent.futures import ThreadPoolExecutor
from stage import stage
from join import joined, root
from paint import generate
from ranges import cases, replay

env=os.environ
work=Path(env['TMPDIR']).resolve()
laser=env['LASER']
vector=root/'oracle/shifts.jsonl'
def run(*cmd, cwd=work, stdin=None):
    print('>', ' '.join(map(str,cmd[:8])), flush=True)
    p=subprocess.run(cmd,cwd=cwd,input=stdin,stdout=subprocess.PIPE,text=True)
    if p.returncode:
        print(p.stdout[-2000:], flush=True)
        raise SystemExit(p.returncode)
    return p.stdout

def compiler(tree,profile):
    args=['cargo','build','--offline','--locked','-p','exact-static-web','--message-format=json']
    if profile: args.append('--release')
    docs=run(*args,cwd=tree)
    (work/'artifacts.jsonl').write_text(docs)
    crates={}
    dirs=set()
    for entry in map(json.loads,docs.splitlines()):
        if entry['reason']=='compiler-artifact':
            for path in entry['filenames']:
                dirs.add(str(Path(path).parent))
                if path.endswith('.rlib'):
                    crates[entry['target']['name']]=path
    flags=['rustc','--edition=2021','-O']
    for d in sorted(dirs):
        flags+=['-L','dependency='+d]
    for name in ('contract_syntax','serde','serde_json','exact_static_web'):
        flags+=['--extern',name+'='+crates[name]]
    shutil.copyfile(tree/'web/src/paint_ranges.rs',work/'paint_ranges.rs')
    return flags

def harvest(tree):
    flags=compiler(tree,False)
    shutil.copyfile(root/'oracle/shift.rs',work/'shift.rs')
    run(*flags,'shift.rs','-o','shift')
    inputs=''.join(json.dumps(row)+'\n' for row in cases(tree))
    data=run('./shift',stdin=inputs)
    if 'record' in sys.argv:
        vector.write_text(data)
    assert data==vector.read_text() and data

def tests(program):
    rows=list(map(json.loads,vector.read_text().splitlines()))
    testfile=work/'tests.lsrk'
    paint=json.loads((root/'oracle/paint.json').read_text())
    testfile.write_text(program+'\n'.join(generate(paint))+'\n'+'\n'.join(replay(rows))+'\n')
    result=json.loads(run(laser,'test',testfile,'--json'))
    print(result,flush=True)
    assert result['ok'] and result['passed'] and len(result['arms'])==3
    return {'vectors':len(rows)+len(paint),'command':'laser test tests.lsrk --json',**result}

def main():
    if 'replay' in sys.argv:
        tests(joined(True))
        return
    print(run('python3',root.parent.parent/'base/refresh.py',root/'vendor/base'),flush=True)
    print(run('python3',root.parent.parent/'base/refresh.py',root/'vendor/motion/vendor/base'),flush=True)
    from motion import audit
    audit()
    shared = modules(work)
    (work/'web.lsrk').write_text(joined())
    log=run(laser,'verify','web.lsrk','--lean')
    (work/'verify.log').write_text(log)
    a,n=map(int,re.search(r'LEAN CHECKED .*?([0-9]+)/([0-9]+) sites',log).groups())
    print('Lean',a,n-a)
    run(laser,'build','web.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libweb.a')
    run(laser,'build','web.lsrk','--release','--lean','--target=wasm32','--wasm-export','laser_web_paint_shift')
    wasm_rows=int(run('node',root/'oracle/wasm.mjs',work/'web.wasm',vector))
    assert wasm_rows == len(vector.read_text().splitlines())
    lib=link(work)
    if 'build' in sys.argv: return
    tree=Path(env['RUST_TREE']).resolve()
    if 'bench' in sys.argv:
        report=native(work,tree,lib,True)
        report['workload']='Contract opacity replacement, 10000 calls each, alternating order. Rust and K nanoseconds. Combined process peak RSS.'
        (root/'baseline.json').write_text(json.dumps(report,indent=2)+'\n')
        return
    if 'local' not in sys.argv:
        pool=ThreadPoolExecutor(max_workers=1)
        mutations=pool.submit(sample,work)
        harvest(tree)
        generated=grammar(work,lib)
        scratch=stage(tree,work)
        env['WEB_CAPTURE']=str(work/'paint.json')
        run('cargo','test','--offline','--locked','-p','exact-static-web','--lib','web_edits_capture',cwd=scratch)
        data=(work/'paint.json').read_bytes()
        if 'record' in sys.argv:
            (root/'oracle/paint.json').write_bytes(data)
        assert data==(root/'oracle/paint.json').read_bytes()
    sweep=native(work,tree,lib)
    assert '1000000 cases' in sweep['output']
    result=tests(joined(True))
    suite = wasm_tests(work,result['passed'])
    evidence=dict(shared=shared,wasm_suite=suite,compiler=env['K_PIN'],rust=env['EXACT3_PIN'],rustc=run('rustc','--version').strip(),
                  host=platform.system()+' '+platform.machine(),
                  rung1=dict(command='laser verify web.lsrk --lean',approved=a,residual=n-a),
                  differential=result,range_sweep=sweep,
                  build='laser build web.lsrk --release --lean --emit-abi abi --static-lib libweb.a',
                  wasm=dict(command='laser build web.lsrk --release --lean --target=wasm32 --wasm-export laser_web_paint_shift',
                            replay='node oracle/wasm.mjs web.wasm oracle/shifts.jsonl', passed=wasm_rows))
    if 'local' in sys.argv:
        print(json.dumps(evidence,indent=2))
        return
    evidence['text_sweep']=generated
    evidence['harvest'] = dict(shifts='cargo build --offline --locked -p exact-static-web + rustc -O shift.rs',
                               paint='cargo test --offline --locked -p exact-static-web --lib web_edits_capture',
                               range_vectors=wasm_rows, paint_vectors=result['vectors']-wasm_rows)
    def write():
        (root/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
    write()
    evidence['gate_tests']=gate_tests(work)
    evidence['integration']=integrate(work,tree,lib)
    evidence['integration_gate']=assess(evidence['integration'])
    print('integration gate',evidence['integration_gate'],flush=True)
    write()
    evidence['feed']=feed_probe(work,work/'linked',lib)
    write()
    evidence['bypass']=controls(work,work/'linked',lib)
    write()
    evidence['negative']=negative(work,work/'linked')
    write()
    evidence['semantic_mutations']=targeted(work)
    write()
    evidence['mutations']=mutations.result()
    pool.shutdown()
    write()
    if any(r['outcome']=='matched' for r in evidence['bypass']['skips'].values()):
        raise SystemExit('adapter bypass survived')
    if any(m['refused']+m['equivalent']!=m['tried'] for m in evidence['mutations'].values()):
        raise SystemExit('surviving mutations')
    if evidence['feed']['exit'] or not evidence['feed']['passed']:
        raise SystemExit('feed probe failed')
    gate=evidence['integration_gate']
    if not gate['passed']:
        raise SystemExit('integration regression: '+', '.join(gate['errors']))
    if not gate['rung3']:
        print('Stock controls reproduced the linked failures. Rung 3 remains blocked.',flush=True)
        if 'strict' in sys.argv:
            raise SystemExit('strict integration requires clean suites')

if __name__=='__main__':
    main()
