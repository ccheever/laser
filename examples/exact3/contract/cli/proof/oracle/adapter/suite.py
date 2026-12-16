from hits import instrument, probe
import os, shutil, subprocess
from pathlib import Path

def stock(work,tree):
    dest=work/'integration'
    if not dest.exists():
        shutil.copytree(tree,dest,symlinks=True,ignore=lambda p,files:['target','.git'] if Path(p)==tree else [])
        subprocess.run(['git','init','-q'],cwd=dest,check=True)
        subprocess.run(['git','add','-f','.'],cwd=dest,check=True)
    # An interrupted add leaves index.lock and no index. Source scans such as
    # icon_path_readers then read no tracked file, so rebuild the index.
    if not (dest/'.git/index').exists():
        (dest/'.git/index.lock').unlink(missing_ok=True)
        subprocess.run(['git','add','-f','--','.',':!target'],cwd=dest,check=True)
    for f in ('document.rs','packet.rs','ty.rs'):
        (dest/'contract/cli/src/lean'/f).unlink(missing_ok=True)
    for f in ['lean.rs','lean/components.rs','lean/sharing.rs']:
        path=Path('contract/cli/src')/f
        shutil.copyfile(tree/path,dest/path)
    return dest

cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p','contract','-p','contract-difftest','--','--test-threads=2']
def suite(dest,log,extra=None):
    env=dict(os.environ,CARGO_TARGET_DIR=str(dest/'target'),CARGO_PROFILE_TEST_DEBUG='0')
    if extra: env.update(extra)
    with log.open('wb') as out:
        return subprocess.run(cmd,cwd=dest,env=env,stdout=out,stderr=subprocess.STDOUT).returncode

def install(work):
    import hashlib
    dest=work/'integration'
    adapter=Path(__file__).resolve().parent
    lib=work/'libcli_proof_k.rlib'
    source=instrument(work,adapter)
    subprocess.run(['rustc','--edition=2024','--crate-type=rlib','--crate-name','cli_proof_k',
                    '-O','abi/bridge.rs','-L','.','-lstatic=queries','-lstatic=proof','-o',str(lib)],cwd=work,check=True)
    src=dest/'contract/cli/src'
    for f in ('components.rs','sharing.rs'):
        (src/'lean'/f).unlink(missing_ok=True)
    for f in ('document.rs','packet.rs','ty.rs'):
        shutil.copyfile(adapter/f,src/'lean'/f)
    (src/'lean.rs').write_text(source+'\n// '+hashlib.sha256(lib.read_bytes()).hexdigest()+'\n')
    return dict(PROOF_WORK=str(work), RUSTC_WRAPPER=str(adapter/'compiler.py'),
                RUSTDOCFLAGS=f'-L dependency={work} --extern cli_proof_k={lib}')

def public(dest,work,env,paths,stage):
    import hashlib
    probe=dest/'contract/cli/examples/proof_public.rs'
    probe.parent.mkdir(exist_ok=True)
    shutil.copyfile(Path(__file__).resolve().parents[1]/'public.rs',probe)
    options=dict(os.environ,CARGO_TARGET_DIR=str(dest/'target'),CARGO_PROFILE_DEV_DEBUG='0')
    options.update(env)
    command=['cargo','run','--offline','--locked','--quiet','-p','contract','--example','proof_public','--']
    try:
        with (work/(stage+'-public.log')).open('wb') as log, (work/(stage+'-public.err')).open('wb') as err:
            proc=subprocess.run(command+paths,env=options,cwd=dest,stdout=log,stderr=err)
        lines=(work/(stage+'-public.log')).read_bytes().splitlines()
        return dict(code=proc.returncode,count=len(lines),ok=sum(l.startswith(b'Ok(') for l in lines),
                    command=' '.join(command)+' <corpus paths>',sha256=hashlib.sha256(b'\n'.join(lines)).hexdigest())
    finally: probe.unlink()

def results(work,stage):
    import re
    data=(work/(stage+'.log')).read_text()
    failures=sorted(re.findall(r'^test (\S+) \.\.\. FAILED$',data,re.M))
    passed=re.findall(r'^test (\S+) \.\.\. ok$',data,re.M)
    dependent=data.split('Running unittests src/lib.rs (target/debug/build/contract-difftest/')[-1]
    dep_counts=None
    if dependent!=data:
        dep_counts={key:len(re.findall(r'^test \S+ \.\.\. '+key,dependent,re.M)) for key in ['ok','FAILED','ignored']}
    return dict(dependent=dep_counts,passed=len(passed),failed=len(failures),failures=failures,
        ignored=len(re.findall(r'^test \S+ \.\.\. ignored',data,re.M)),
        aborted=data.count('fatal runtime error: stack overflow, aborting'),
        errors=re.findall('^error: test failed, to rerun pass (.*)$',data,re.M))

def derive_results(tree,log):
    import re
    source=(tree/'contract/cli/tests/it/shared_derives.rs').read_text()
    names=set(re.findall(r'#\[test\]\s+fn (\w+)\(',source))
    assert names
    seen=dict(re.findall(r'^test shared_derives::(\w+) \.\.\. (ok|FAILED|ignored)$',log.read_text(),re.M))
    return dict(expected=len(names),passed=sum(r=='ok' for r in seen.values()),
                cases=seen,missing=sorted(names-seen.keys()),extra=sorted(seen.keys()-names))

def integrated(work,tree):
    import json,re
    temp=work.parent.parent/'proof-fixtures'
    temp.mkdir(exist_ok=True)
    os.environ['TMPDIR']=str(temp)
    dest=stock(work,tree)
    paths=sorted((dest/'semantics/corpus').rglob('*.contract'))+sorted((dest/'contract/corpus/derive-form').glob('*.contract'))+sorted((work/'inputs').glob('*.contract'))
    summary={}
    for stage in ('stock','adapt'):
        env={} if stage=='stock' else install(work)
        print(stage,'suite',flush=True)
        code=suite(dest,work/(stage+'.log'),env)
        info=results(work,stage)
        info.update(code=code,command=' '.join(cmd))
        focused=cmd[:5]+['-p','contract','--test','it','--','shared_derives::','lean_','every_entry_point_sees_the_clock','--test-threads=1']
        options=dict(os.environ,CARGO_TARGET_DIR=str(dest/'target'),CARGO_PROFILE_TEST_DEBUG='0')
        options.update(env)
        label=stage+'-focused'
        with (work/(label+'.log')).open('wb') as log:
            res=subprocess.run(focused,env=options,cwd=dest,stdout=log,stderr=subprocess.STDOUT)
        info['focused']=dict(results(work,label),code=res.returncode,command=' '.join(focused))
        info['shared_derives']=derive_results(tree,work/(label+'.log'))
        info['public']=public(dest,work,env,paths,stage)
        print(stage,info['passed'],info['failed'],info['public'],flush=True)
        info['hits']=probe(dest,work,env,stage)
        summary[stage]=info
        (work/'integration.json').write_text(json.dumps(summary,indent=2))
    summary['only_stock']=sorted(set(summary['stock']['failures'])-set(summary['adapt']['failures']))
    summary['only_adapt']=sorted(set(summary['adapt']['failures'])-set(summary['stock']['failures']))
    a,b=[(work/(s+'-public.log')).read_bytes().splitlines() for s in ('stock','adapt')]
    summary['expected_public']=len(paths)*8+4
    summary['public_differences']=[(paths[i//8].name if i//8<len(paths) else 'missing path')+' '+str(i%8) for i,(x,y) in enumerate(zip(a,b)) if x!=y]
    (work/'integration.json').write_text(json.dumps(summary,indent=2))
    return summary

if __name__=='__main__':
    integrated(Path.cwd(), Path(os.environ['RUST_TREE']))
