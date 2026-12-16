"""Use a fresh copy, leave the pinned tests alone, compare even a red suite."""
from build import *
import runpy
from probe import tree, capture
src=Path(os.environ['RUST_TREE']).resolve()
suite=['cargo','test','--offline','--locked','--no-fail-fast','-p','exact-apple-session','-p','exact-apple-origin']
spec=runpy.run_path(str(root/'oracle/unit.py'))

def reset():
    # Recheck every byte of a warm disposable tree and remove stale examples.
    # The checksum pass avoids recopying an entire workspace on a loaded host.
    if tree.is_dir() and not tree.is_symlink() and shutil.which('rsync'):
        assert tree.parent==work and tree.name=='ref' and tree.resolve()!=src
        run(['rsync','-a','--checksum','--delete','--delete-excluded','--exclude=.git','--exclude=target',str(src)+'/',str(tree)+'/'])
        return
    if tree.exists():shutil.rmtree(tree)
    shutil.copytree(src,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))

def install():
    apple=tree/'apple'
    (apple/'build.rs').write_text(f'fn main(){{println!("cargo:rustc-link-search=native={work}");println!("cargo:rustc-link-lib=static=apple_text");}}\n')
    with (apple/'src/lib.rs').open('a') as f:
        print(f'#[allow(dead_code,unused_imports)] #[path="{work}/abi/unit.rs"] mod k_text;',file=f)
    spec['install'](apple)
    for p in (src/'apple/tests').glob('*.rs'):
        assert p.read_bytes()==(apple/'tests'/p.name).read_bytes()
    assert (src/'apple/src/mac_text.rs').read_text().split('#[cfg(test)]')[-1]==(apple/'src/mac_text.rs').read_text().split('#[cfg(test)]')[-1]

def results(name,execute=True):
    log=work/(name+'.log')
    if execute:
        with log.open('w') as f:
            code=subprocess.run(suite,cwd=tree,stdout=f,stderr=subprocess.STDOUT).returncode
    data=log.read_text()
    if not execute:code=101 if 'FAILED' in data else 0
    ok=sorted(re.findall(r'^test (.+) \.\.\. ok$',data,re.M))
    failed=sorted(re.findall(r'^test (.+) \.\.\. FAILED$',data,re.M))
    if not ok or (code and not failed) or re.search('^error(\\[|: could not compile)',data,re.M):
        print(data[-2400:])
        raise RuntimeError(name)
    diag=[s.replace(str(tree),'$TREE') for s in data.splitlines() if 'Swift has ' in s or 'contains process state:' in s]
    commands.append(dict(command=' '.join(suite),exit=code,workspace=name))
    print(name,len(ok),failed,diag,flush=True)
    return dict(passed=len(ok),failed=failed,diagnostics=sorted(diag),exit=code),ok

def integrated(stock):
    install()
    adapted=results('adapted')
    assert adapted==stock
    assert {'every_run_reaches_the_c_callback','intrinsic_offers_survive_the_styled_callback'}<=set(adapted[1])
    assert sum('mac_text::tests::' in t for t in adapted[1])==3
    capture()
    return dict(stock=stock[0],adapted=adapted[0])

if __name__=='__main__':
    print(integrated(results('stock',False)))

def restore():
    for path in spec['paths']+['src/lib.rs']:
        shutil.copy2(src/'apple'/path,tree/'apple'/path)
    (tree/'apple/build.rs').unlink(missing_ok=True)

def tier(name):
    program=tree/'apple/examples/tier_probe.rs'
    program.parent.mkdir(exist_ok=True)
    shutil.copyfile(root/'oracle/tier.rs',program)
    args=['cargo','run','--offline','--locked','-p','exact-apple-session','--features','tier2-stress-lab','--example','tier_probe']
    env=dict(os.environ,RUSTFLAGS='--cfg exact_core_product --cfg exact_core_dynamic --cfg exact_tier2_text --cfg exact_host_appkit')
    out=work/(name+'.wire')
    with out.open('w') as sink:
        subprocess.run(args,env=env,cwd=tree,stdout=sink,check=True)
    commands.append(dict(command=' '.join(args),rustflags=env['RUSTFLAGS'],workspace=name,exit=0))
    program.unlink()
    return out

def compare_tier(stock):
    import hashlib
    adapted=tier('adapted')
    a=stock.read_bytes()
    b=adapted.read_bytes()
    assert a==b, 'Tier-2 wire mismatch, see stock.wire and adapted.wire'
    assert a.count(b'font ')>0
    return dict(fonts=a.count(b'font '),reflows=a.count(b'wire '),revisions=a.count(b'revision '),preparations=a.count(b'count '),
                normalized_sha256=hashlib.sha256(a).hexdigest())
