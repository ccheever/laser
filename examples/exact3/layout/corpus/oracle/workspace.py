"""Run the original locked workspace with only local recording or forwarding modules."""
from pathlib import Path
import os
import shutil

OUT = Path(os.environ['TMPDIR'])
RUST = Path(os.environ['RUST_TREE']).resolve()
ARGS = ['cargo','test','--offline','--locked','--release','--no-fail-fast']


def put(path, data):
    if not path.is_file() or path.read_bytes()!=data:
        path.write_bytes(data)


def tree(name):
    # Copy only the two packages being overlaid. Preserve the relative
    # paths to parity tests and to data included from elsewhere in Exact3.
    root=OUT/name
    root.mkdir(exist_ok=True)
    for folder in ('', 'layout'):
        (root/folder).mkdir(exist_ok=True)
        for item in (RUST/folder).iterdir():
            if item.name in {'.git','target','layout','corpus','parity'}: continue
            target=root/folder/item.name
            if item.is_dir():
                if not target.is_symlink(): target.symlink_to(item, target_is_directory=True)
            else:
                put(target,item.read_bytes())
    for package in ('layout/corpus','layout/parity'):
        for item in (RUST/package).rglob('*'):
            dest=root/item.relative_to(RUST)
            if item.is_dir():
                dest.mkdir(parents=True,exist_ok=True)
            elif item.is_file():
                dest.parent.mkdir(parents=True,exist_ok=True)
                if item.suffix=='.rs' and dest.exists() and item.name in {
                        'main.rs','grid_fractions.rs','geometry.rs','box_page.rs','scroll_hosts.rs','ranges.rs'}: continue
                put(dest,item.read_bytes())
    return root


def cases(run):
    root=tree('recording')
    src=root/'layout/corpus/src'
    for name in ('cases','rounds','policies'): (OUT/(name+'.jsonl')).unlink(missing_ok=True)
    put(src/'scroll_tap.rs',Path('oracle/scroll_tap.rs').read_bytes())
    original=RUST/'layout/corpus/src'
    put(src/'main.rs',(original/'main.rs').read_bytes().replace(b'mod scroll_hosts;',b'#[path="scroll_tap.rs"] mod scroll_hosts;'))
    f='controls/grid_fractions.rs'
    put(src/f,(original/f).read_bytes()+b'\n'+Path('oracle/corpus.rs').read_bytes())
    log=run(*ARGS,'-p','exact-layout-corpus','--bin','exact-layout-corpus','lc_oracle','--','--test-threads=1',
            cwd=root,env={'LC_RECORD':str(OUT)})
    assert b'2 passed; 0 failed' in log
    return {n:(OUT/(n+'.jsonl')).read_bytes() for n in ['cases','rounds','policies']}


def adapter():
    root=tree('integrated')
    src=root/'layout/corpus/src'
    for file in Path('oracle/adapter').glob('*.rs'):
        if file.name not in {'ranges.rs','geometry.rs','box_page.rs','scroll_hosts.rs'}: continue
        data=file.read_bytes()
        if file.name=='geometry.rs':
            original=(RUST/'layout/corpus/src/geometry.rs').read_bytes()
            tests=original[original.index(b'#[cfg(test)]\nmod tests'): ]
            data+=b'\n'+tests
        put(src/file.name,data)
    for name in ('layout/corpus/src/main.rs','layout/parity/tests/parity.rs'):
        raw=(RUST/name).read_bytes()
        for lib,module in [('corpus','lc'),('measurements','lc_store')]:
            if 'parity' in name and lib=='measurements': continue
            raw+=f'\n#[link(name="{lib}",kind="static")] extern "C" {{}}\n'.encode()
            raw+=f'#[allow(dead_code,unused_imports)] mod {module} {{ include!(concat!(env!("LC_LIB"),"/{lib}.rs")); }}\n'.encode()
        put(root/name,raw)
    return root


def integrate(run):
    root=adapter()
    env={'LC_LIB':str(OUT),'RUSTFLAGS':f'-Lnative={OUT}'}
    for package in ['parity','corpus']:
        commands=[*ARGS,'-p','exact-layout-'+package,'--','--nocapture','--test-threads=2']
        log=run(*commands,cwd=root,env=env,failure=package=='corpus')
        (OUT/(package+'.log')).write_bytes(log)
        print([line for line in log.splitlines() if b'test result:' in line],flush=True)
