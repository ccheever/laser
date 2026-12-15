"""Rebuild both targets, compare the pinned Rust oracle, then run its callers."""
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
import os
import platform
import shlex
import struct
import subprocess
import sys
from pathlib import Path
from bench import benchmark
from integration import run_tests, trace, abi_test
from join import source
from mutate import mutants

env = os.environ
work = Path(env['TMPDIR'])
rust = Path(env['RUST_TREE'])
laser = env['LASER']
wasm_rel = 'wasm32-unknown-unknown/release/exact_web_motion.wasm'
wasm = work/'k'/wasm_rel
arms = ['native-o3','native-asan-ubsan','pilot']
def identify():
    try:
        return subprocess.check_output(
            ['git', '-C', Path(laser).resolve().parent, 'rev-parse', 'HEAD'],
            text=True, stderr=subprocess.DEVNULL).strip()
    except subprocess.CalledProcessError:
        return (Path(env['KPORT'])/'compiler-pin').read_text().strip()


evidence = dict(rust_pin=env['EXACT3_PIN'], compiler_pin=identify(),
                rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
                host=platform.platform(), failures=[])
stage = evidence['rung1'] = {'commands': []}


def run(*args, reject=False, **kw):
    cmd=shlex.join(list(map(str,args)))
    for key in ['LASER','TMPDIR','RUST_TREE','CARGO_TARGET_DIR']:
        cmd=cmd.replace(env[key],'$'+key)
    if 'env' in kw:
        cmd=' '.join(k+'='+v.replace(str(work),'$TMPDIR').replace(str(rust),'$RUST_TREE')
                     for k,v in kw['env'].items() if env.get(k)!=v)+' '+cmd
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
    v=json.loads(run(laser,'test',src,'--json',reject=mutant))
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
    stats=json.loads(run('node','oracle/wasm.mjs',ref,wasm,captured))
    assert stats['exports']==39 and captured.read_bytes()==Path('oracle/wasm.jsonl').read_bytes()
    stage['wasm32']=dict(**stats,trap_pairs=1,rust_bytes=Path(ref).stat().st_size,k_bytes=wasm.stat().st_size)
    stage['vectors']['abi']=stats['calls']
    return ref,abi_test(captured.read_text().splitlines())


def replay(body):
    global stage
    stage=evidence['rung2']={'commands':[],'vectors':{},'arms':arms,'passed':0,'refused':[]}
    log=cargo('test')
    assert '13 passed; 0 failed; 0 ignored' in log
    stage['stock_tests']=13
    libs=stock()
    tests=harvest('node',libs)+harvest('codec',libs)
    rows=run_tests(run,cargo,rust,work,env,True)
    assert [r.rstrip() for r in rows]==Path('oracle/trace.txt').read_text().splitlines()
    stage['vectors']['session']=len(rows)
    stage['reply_words']=sum(int(row.split()[1]) for row in rows)
    run('rustc','--edition=2021','oracle/compare.rs','-L',work,'-lstatic=wm','-o',work/'compare',
        env=dict(env,BINDINGS=str(work/'webmotion.rs')))
    run(work/'compare','oracle/trace.txt')
    ref,abi=wasm_oracle()
    print('Rust vectors',stage['vectors'],flush=True)
    # Build the Wasm mutation suite while the replay runs.
    with ThreadPoolExecutor(max_workers=1) as tests_pool:
        builds=tests_pool.submit(mutants,work,laser,ref)
        three_arm(work/'replay.lsrk',body+tests+trace(rows)+abi+Path('oracle/private.lsrk').read_text()+Path('oracle/codec_private.lsrk').read_text()+Path('oracle/abi_private.lsrk').read_text())
        codec=Path('codec.lsrk').read_text()
        for line in Path('oracle/mutations.tsv').read_text().splitlines():
            label,before,after=line.split('\t')
            assert codec.count(before)==1 and before!=after,label
            three_arm(work/'mutant.lsrk',codec.replace(before,after)+tests,True)
            stage['refused'].append(label)
        print('codec mutations',len(stage['refused']),flush=True)
        results=builds.result()
    stage['commands'].extend([
        'Instrument each oracle/behavior.tsv edit once at its source line via oracle/mutate.py',
        '$LASER build $TMPDIR/mutations.lsrk --release --lean --target=wasm32 --wasm-ld-arg -zstack-size=1048576 --wasm-shim $TMPDIR/mutations.c -o $TMPDIR/mutations.wasm',
        'For each i in 0..33 run WM_FAULT=i UV_THREADPOOL_SIZE=1 node --v8-pool-size=1 oracle/wasm.mjs $CARGO_TARGET_DIR/'+wasm_rel+' $TMPDIR/mutations.wasm'])
    stage['refused'].extend(k for k,v in results.items() if v)
    stage['survived']=[k for k,v in results.items() if not v]
    assert not stage['survived'],stage['survived']


def integrate():
    global stage
    stage=evidence['rung3']={'commands':[]}
    run_tests(run,cargo,rust,work,env,False)
    stage['adapter_tests']=13
    stage['additional_tests']=5
    consumer=rust/'web/tests/motion-gesture-e2e.test.mjs'
    e=dict(env,CARGO_TARGET_DIR=str(work/'k'))
    stage['commands'].append('CARGO_TARGET_DIR=$TMPDIR/k bun test $RUST_TREE/web/tests/'+consumer.name)
    result=subprocess.run(['bun','test',consumer],env=e,text=True,capture_output=True)
    log=result.stdout+result.stderr
    print(log)
    assert result.returncode==0 and '1 pass' in log and '0 fail' in log and '22 expect()' in log, log
    stage.update(dependent='web/src/motion-runtime.js',tests=1,assertions=22)


def main():
    src=work/'webmotion.lsrk'
    body=source()
    src.write_text(body)
    stage['sha256']=hashlib.sha256(body.encode()).hexdigest()
    native=(laser,'build',src,'--release','--lean','--emit-abi',work,'--static-lib',work/'libwm.a')
    if sys.argv[1:]==['bench']:
        run(*native)
        benchmark(run,work,env,stock())
        return
    assert not sys.argv[1:]
    wasm.parent.mkdir(parents=True,exist_ok=True)
    browser=(laser,'build',src,'--release','--lean','--target=wasm32','--wasm-ld-arg',
             '-zstack-size=1048576','--wasm-shim','oracle/adapter/wasm.c','-o',wasm)
    with ThreadPoolExecutor(max_workers=2) as pool:
        jobs=[pool.submit(run,*native),pool.submit(run,*browser),
              pool.submit(verify,src,'native64'),pool.submit(verify,src,'wasm32')]
        for job in jobs:
            job.result()
    replay(body)
    integrate()


try:
    main()
except Exception as error:
    evidence['failures'].append(repr(error))
    raise
finally:
    if not sys.argv[1:]:
        Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
