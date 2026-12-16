import collections, hashlib, json, os, platform, re, shutil, struct, subprocess, sys
from pathlib import Path

root = Path.cwd()
work = Path(os.environ['CARGO_TARGET_DIR']).resolve()/'dispatch'
laser = os.environ['LASER']
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
vectors = root/'oracle/vectors.jsonl'
cargo = ['cargo','test','--locked','--offline','-p','exact-loop','--lib','--']
order = Path("order").read_text().splitlines()[:5]

def run(args, cwd=None, env=None, fail=False):
    if cwd is None: cwd=work
    result = subprocess.run(args, cwd=cwd, env=env, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if bool(result.returncode)!=fail:
        print(result.stdout[-4000:], flush=True)
        raise RuntimeError(str(args))
    return result.stdout

def stage():
    work.mkdir(exist_ok=True, parents=True)
    loop=Path(os.environ.get('LO_PARENT','..'))
    shutil.copy(loop/'types.lsrk',work)
    shutil.copy(loop/'shared/unit_catalog.lsrk',work)
    for path in Path('vendor/base').glob('*.lsrk'): shutil.copy(path,work)
    source = '\n'.join(Path(path).read_text() for path in order)
    (work/'dispatch.lsrk').write_text(source)
    return source

def overlay(tree):
    dest = work/'fixture'
    dest.mkdir(exist_ok=True)
    for p in tree.iterdir():
        if p.name in ['loop','.git','target']: continue
        if not (dest/p.name).is_symlink(): (dest/p.name).symlink_to(p)
    if (dest/'loop').exists(): shutil.rmtree(dest/'loop')
    shutil.copytree(tree/'loop',dest/'loop',symlinks=True)
    return dest

def harvest(tree):
    fixture = overlay(tree)
    with (fixture/'loop/src/hourly/subset.rs').open('a') as f:
        f.write('\n'+Path('oracle/adapter/catalog.rs').read_text()+'\n'+Path('oracle/harvest.rs').read_text())
    fixture_case=(tree/'loop/src/hourly/platform_tests.rs').read_text().split('fn hourly_partition_keeps_the_order_of_commands_and_grouped_rows()')[1].split('r#"')[1].split('"#')[0]
    (fixture/'loop/src/hourly/dispatch_rows.txt').write_text(fixture_case)
    fresh = work/'vectors.jsonl'
    fresh.unlink(missing_ok=True)
    cmd = cargo+['lo_dispatch_vectors']
    log = run(cmd,fixture,dict(os.environ,LO_VECTORS=str(fresh)))
    assert '1 passed' in log
    if mode=='capture':
        assert fresh.read_bytes().startswith(vectors.read_bytes())
        shutil.copy(fresh,vectors)
    assert fresh.read_bytes()==vectors.read_bytes()
    return ' '.join(cmd)

from replay import body

def tests():
    yield Path('oracle/cases.in').read_text()
    for i,line in enumerate(vectors.read_text().splitlines()):
        row=json.loads(line)
        parts=list(body(*row))
        assert parts,row[0]
        yield f'pub fn test_lo_dispatch_{row[0]}_{i}()->bool:'
        yield '\tfacets fuel'
        for part in parts: yield '\t'+part

def exercise(source,fail=False):
    (work/'cases.lsrk').write_text('from "digest.lsrk" import base_sha256\n'+source+'\n'+'\n'.join(tests())+'\n')
    result=json.loads(run([laser,'test','cases.lsrk','--json'],fail=fail))
    if fail:
        assert not result['ok'] and result['failed']>0
        return
    assert result['ok'] and len(result['arms'])==3 and not result['entry_errors']
    assert [e['status'] for e in result['entries']]==['complete'] and result['passed']>0
    return {k:result[k] for k in ('arms','passed','failed','entry_errors')}

def build():
    builds={}
    for target,args in [('native',['--emit-abi','abi','--static-lib','libdispatch.a']),
                        ('wasm32',['--target=wasm32','-o','dispatch.wasm'])]:
        cmd=['build','dispatch.lsrk','--lean','--release','--json']+args
        b=json.loads(run([laser]+cmd))
        assert b['ok'] and b['verification_mode']=='lean4'
        builds[target]=dict(command='laser '+' '.join(cmd),approved=b['lean_approved'],
                            residual=b['lean_total']-b['lean_approved'])
    return builds

def main():
    source=stage()
    if mode=='fault':
        exercise(source)
        return
    tree=Path(os.environ['RUST_TREE']).resolve()
    version=run([laser,'--version']).strip()
    pin=run(['git','rev-parse','HEAD'],tree).strip() if (tree/'.git').exists() else os.environ['EXACT3_PIN']
    rustc=run(['rustc','--version']).strip()
    assert rustc.split()[1] in (tree/'rust-toolchain.toml').read_text()
    evidence=dict(exact3=pin,laser=re.search('git=([0-9a-f]+)',version)[1],rustc=rustc,host=platform.platform(),
                  group='dispatch',passed=False)
    if mode=='bench':
        build()
        body=(tree/'loop/src/hourly/subset.rs').read_text().split('fn closure(')[1].split('#[cfg(test)]')[0]
        (work/'shipping.rs').write_text('fn closure('+body)
        shutil.copy('oracle/bench.rs',work)
        run(['rustc','--edition=2021','-Copt-level=3','bench.rs','-L','.','-lstatic=dispatch'])
        raw=run(['./bench'])
        Path('oracle/bench.csv').write_text(raw)
        print(raw,end='')
        return
    evidence['oracle']=harvest(tree)
    if mode=='capture': return
    evidence['rung1']=build()
    checks=exercise(source)
    checks.update(command='laser test cases.lsrk --json',vectors=len(vectors.read_text().splitlines()))
    exercise(source.replace('keep[id]=1','keep[id]=2',1),True)
    checks['refused']=1
    evidence['rung2']=checks
    evidence['passed']=True
    Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
    print(evidence,flush=True)

if __name__=='__main__': main()
