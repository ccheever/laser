"""Rebuild both targets, compare the pinned Rust oracle, then run its callers."""
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
import os
import platform
import re
import shlex
import struct
import subprocess
import sys
from pathlib import Path
from host import test_environment
from numerics import numerics, platform_trace
from bench import benchmark
from scale import scale
from integration import run_tests, trace, abi_test, test_count, bypass
from join import source
from mutate import mutants

env = os.environ
work = Path(env['TMPDIR'])
k_only = sys.argv[1:]==['k']
rust = None if k_only else Path(env['RUST_TREE'])
laser = env['LASER']
wasm_rel = 'wasm32-unknown-unknown/release/exact_web_motion.wasm'
wasm = work/'k'/wasm_rel
arms = ['native-o3','native-asan-ubsan','pilot']
def identify():
    pin=env.get('K_PIN') or env.get('LASER_PIN')
    if not pin:
        pin=subprocess.check_output(
            ['git','-C',Path(laser).resolve().parent,'rev-parse','HEAD'],text=True).strip()
    if not re.fullmatch('[0-9a-f]{40}',pin):
        raise RuntimeError('Expected a full K compiler commit')
    return pin

evidence = dict(compiler_pin=identify(), host=platform.platform(), failures=[],
                native_linker="system" if sys.platform=="darwin" else "lld",
                release_lto=env.get("CARGO_PROFILE_RELEASE_LTO"))
if not k_only:
    evidence.update(rust_pin=env['EXACT3_PIN'],
                    rustc=subprocess.check_output(['rustc','--version'],text=True).strip())
stage = evidence['rung1'] = {'commands': []}


def run(*args, reject=False, **kw):
    cmd=shlex.join(list(map(str,args)))
    for key in ['LASER','TMPDIR','RUST_TREE','CARGO_TARGET_DIR']:
        if env.get(key): cmd=cmd.replace(env[key],'$'+key)
    if 'env' in kw:
        cmd=' '.join(k+'='+v.replace(str(work),'$TMPDIR').replace(str(rust),'$RUST_TREE')
                     for k,v in kw['env'].items() if env.get(k)!=v and k not in ('PATH','WM_CLANG'))+' '+cmd
    stage['commands'].append(cmd)
    p=subprocess.run(args, text=True, capture_output=True, **kw)
    if bool(p.returncode)!=reject:
        raise RuntimeError(cmd+'\n'+p.stdout[-3000:]+p.stderr[-3000:])
    return p.stdout


def cargo(action,*args):
    return run('cargo',action,'--locked','--offline','--manifest-path',rust/'Cargo.toml',
               '-p','exact-web-motion',*args)


def verify(src,target):
    v=json.loads(run(laser,'verify',src,'--lean','--target='+target,'--json'))
    assert v['ok'] and v['lean_certify_ok'] and v['verification_mode']=='lean4',v
    a=v['lean_approved_sites']
    stage[target]=dict(approved=a,residual=v['lean_total_sites']-a,functions=v['total_fns'])
    print(target,stage[target],flush=True)


def stock():
    log=cargo('build','--release','--message-format=json')
    libs=[]
    for row in map(json.loads,log.splitlines()):
        for name in row.get('filenames',[]):
            if name.endswith('.rlib'):
                libs.extend(['-L',str(Path(name).parent)])
                if row['target']['name'] in ['exact_motion','exact_web_motion']:
                    libs.extend(['--extern',row['target']['name']+'='+name])
    return libs


def harvest(name,libs):
    run('rustc','-Cpanic=abort','--edition=2021','oracle/'+name+'.rs',*libs,'-o',work/name)
    rows=run(work/name)
    assert rows==Path('oracle/'+name+'.txt').read_text(), name+' vector drift'
    stage['vectors'][name]=len(rows.splitlines())
    data=b''.join(struct.pack('<Q',int(x,16)) for x in rows.split())
    literal='const WM_'+name.upper()+': Slice[u8]=b"'+''.join('\\x%02x'%x for x in data)+'"\n'
    return literal+Path('oracle/'+name+'.lsrk').read_text()


def three_arm(src,body,mutant=False):
    src.write_text(body)
    v=json.loads(run(laser,'test',src,'--json',reject=mutant,env=test_environment(work)))
    assert v['arms']==arms
    if mutant:
        assert v['failed']>0 and not v['ok'],v
    else:
        assert v['passed'] and v['ok'],v
        stage['passed']+=v['passed']
        print(src.name,v,flush=True)


def wasm_oracle():
    log=cargo('rustc','--release','--target','wasm32-unknown-unknown','--lib',
              '--crate-type','cdylib','--message-format=json')
    ref,=[f for row in map(json.loads,log.splitlines())
          for f in row.get('filenames',[]) if f.endswith('.wasm')]
    captured=work/'wasm.jsonl'
    stats=json.loads(run('node','--v8-pool-size=1','oracle/wasm.mjs',ref,wasm,captured))
    assert stats['exports']==39 and captured.read_bytes()==Path('oracle/wasm.jsonl').read_bytes()
    assert stats['trap_pairs']>0
    stage['wasm32']=dict(**stats,rust_bytes=Path(ref).stat().st_size,k_bytes=wasm.stat().st_size)
    stage['vectors']['abi']=stats['calls']
    return ref,abi_test(captured.read_text().splitlines())


def grammar(libs,ref):
    corpus=work/'corpus.bin'
    generator=work/'generated'
    run('rustc','--edition=2021','-O','-Cpanic=abort','oracle/generated.rs',*libs,
        '-L',work,'-lstatic=wm','-o',generator,env=dict(env,BINDINGS=str(work/'webmotion.rs')))
    names=['node','hit_chain','transitions','gesture_dsl','valid_chains','valid_transitions','valid_gestures']
    counts=list(map(int,run(generator,'1000000',corpus).split()))
    assert len(counts)==len(names) and min(counts[:4])>=1000000
    assert all(0<n<counts[0] for n in counts[4:])
    results=dict(zip(names,counts))
    browser=json.loads(run('node','--v8-pool-size=1','oracle/generated.mjs',ref,wasm,corpus))
    assert browser['m_transitions']==counts[2] and browser['m_gp_register_dsl']==counts[3]
    results.update(browser)
    print('Generated comparisons',results,flush=True)
    return results


def audit_faults():
    ids=[row.split()[0] for row in Path('oracle/audit.tsv').read_text().splitlines()]
    assert len(set(ids))==len(ids) and ids
    for name in ids:
        log=run('python3','-B','oracle/native_replay.py','--browser',name)
        assert name+' refused' in log
        print('Audit fault',name,'refused',flush=True)
    return ids


def replay(body):
    global stage
    stage=evidence['rung2']={'commands':[],'vectors':{},'arms':arms,'passed':0,'refused':[]}
    log=cargo('test')
    stage['stock_tests']=test_count(log)
    libs=stock()
    stage['math']=numerics(run,cargo,work,rust,env)
    stage['node_counts']=[r['nodes'] for r in scale(run,work,env,libs,[1000,4000,16000])]
    stage['commands'].append('Compare $TMPDIR/nodes-rust N and $TMPDIR/nodes-k N via oracle/scale.py for each node count')
    tests=Path('oracle/results.lsrk').read_text()+harvest('node',libs)+harvest('codec',libs)
    platform_rows,original,more,_=run_tests(run,cargo,rust,work,env,'platform')
    rows,stock_tests,extra,_=run_tests(run,cargo,rust,work,env,True)
    assert (stock_tests,extra)==(original,more)
    stage['platform_trace']=platform_trace(rows,platform_rows)
    assert stock_tests==stage['stock_tests']
    stage['extra_tests']=extra
    assert [r.rstrip() for r in rows]==Path('oracle/trace.txt').read_text().splitlines()
    stage['vectors']['session']=len(rows)
    stage['reply_words']=sum(int(row.split()[1]) for row in rows)
    run('rustc','--edition=2021','oracle/compare.rs','-L',work,'-lstatic=wm','-o',work/'compare',
        env=dict(env,BINDINGS=str(work/'webmotion.rs')))
    run(work/'compare','oracle/trace.txt')
    ref,abi=wasm_oracle()
    print('Rust vectors',stage['vectors'],flush=True)
    bridge=run('python3','-B','oracle/abi_bridge.py')
    stage['bridge_vectors']=int(re.search(r'(\d+) ABI vectors passed',bridge)[1])
    assert stage['bridge_vectors']==stage['vectors']['abi']
    # Build the Wasm mutation suite while the replay runs.
    with ThreadPoolExecutor(max_workers=1) as tests_pool:
        builds=tests_pool.submit(mutants,work,laser,ref)
        generated=tests_pool.submit(grammar,libs,ref)
        audit=tests_pool.submit(audit_faults)
        three_arm(work/'replay.lsrk',body+tests+trace(rows)+abi+Path('oracle/private.lsrk').read_text()+Path('oracle/math.lsrk').read_text()+Path('oracle/codec_private.lsrk').read_text()+Path('oracle/abi_private.lsrk').read_text())
        codec=Path('codec.lsrk').read_text()
        for line in Path('oracle/mutations.tsv').read_text().splitlines():
            label,before,after=line.split('\t')
            assert codec.count(before)==1 and before!=after,label
            three_arm(work/'mutant.lsrk',codec.replace(before,after)+tests,True)
            stage['refused'].append(label)
        print('codec mutations',len(stage['refused']),flush=True)
        results=builds.result()
        stage['generated']=generated.result()
        stage['audit_refused']=audit.result()
        assert results.pop('skip browser adapter')
        stage['skipped_browser_refused']=True
    stage['commands'].extend([
        'Instrument each oracle/behavior.tsv edit once at its source line via oracle/mutate.py',
        '$LASER build $TMPDIR/mutations.lsrk --release --lean --target=wasm32 --wasm-ld-arg -zstack-size=1048576 --wasm-shim $TMPDIR/mutations.c -o $TMPDIR/mutations.wasm',
        'For each i in 0..34 run WM_FAULT=i UV_THREADPOOL_SIZE=1 node --v8-pool-size=1 oracle/wasm.mjs $CARGO_TARGET_DIR/'+wasm_rel+' $TMPDIR/mutations.wasm'])
    stage['refused'].extend(k for k,v in results.items() if v)
    stage['survived']=[k for k,v in results.items() if not v]
    assert not stage['survived'],stage['survived']


def integrate():
    global stage
    stage=evidence['rung3']={'commands':[]}
    _,original,extra,libs=run_tests(run,cargo,rust,work,env,False)
    assert original==evidence['rung2']['stock_tests'] and extra==evidence['rung2']['extra_tests']
    stage.update(adapter_tests=original,additional_tests=extra)
    stage['skipped_adapter_failures'],stage['method_operations']=bypass(run,libs,rust,work,env)
    consumer=rust/'web/tests/motion-gesture-e2e.test.mjs'
    e=dict(env,CARGO_TARGET_DIR=str(work/'k'))
    stage['commands'].append('CARGO_TARGET_DIR=$TMPDIR/k bun test $RUST_TREE/web/tests/'+consumer.name)
    result=subprocess.run(['bun','test',consumer],env=e,text=True,capture_output=True)
    log=result.stdout+result.stderr
    print(log)
    assert result.returncode==0 and '0 fail' in log,log
    passed=int(re.search(r'(\d+) pass',log)[1])
    expectations=int(re.search(r'(\d+) expect\(\)',log)[1])
    assert passed>0 and expectations>=22,log
    stage.update(dependent='web/src/motion-runtime.js',tests=passed,assertions=expectations)


def main():
    src=work/'webmotion.lsrk'
    body=source()
    src.write_text(body)
    stage['sha256']=hashlib.sha256(body.encode()).hexdigest()
    native=(laser,'build',src,'--release','--lean','--emit-abi',work,'--static-lib',work/'libwm.a')
    if sys.argv[1:]==['bench']:
        run(*native)
        libs=stock()
        benchmark(run,work,env,libs)
        scale(run,work,env,libs,[1000,4000,16000])
        return
    assert not sys.argv[1:] or k_only
    wasm.parent.mkdir(parents=True,exist_ok=True)
    browser=(laser,'build',src,'--release','--lean','--target=wasm32','--wasm-ld-arg',
             '-zstack-size=1048576','--wasm-shim','oracle/adapter/wasm.c','-o',wasm)
    with ThreadPoolExecutor(max_workers=2) as pool:
        jobs=[pool.submit(run,*native),pool.submit(run,*browser),
              pool.submit(verify,src,'native64'),pool.submit(verify,src,'wasm32')]
        for job in jobs:
            job.result()
    if k_only: return
    replay(body)
    integrate()


try:
    main()
except Exception as error:
    evidence['failures'].append(repr(error))
    raise
finally:
    if not sys.argv[1:] or k_only:
        report=work/('k-only.json' if k_only else 'evidence.json')
        report.write_text(json.dumps(evidence,indent=2)+'\n')
        print('Evidence saved to',report,flush=True)
