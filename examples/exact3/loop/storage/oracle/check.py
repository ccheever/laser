import hashlib, json, os, platform, re, shutil, subprocess, sys, tempfile
from pathlib import Path

root = Path.cwd()
work = Path(os.environ['CARGO_TARGET_DIR']).resolve() / 'storage'
tree = Path(os.environ['RUST_TREE']).resolve()
laser = os.environ['LASER']
mode = sys.argv[1:] or ['check']
data = Path('oracle/vectors.json')
commands = []

def run(cmd, cwd=root, reject=False, **env):
    cmd = list(map(str,cmd))
    commands.append(' '.join(cmd).replace(laser,'laser').replace(str(work),'$WORK'))
    print(commands[-1],flush=True)
    p = subprocess.run(cmd,cwd=cwd,text=True,stdout=subprocess.PIPE,stderr=subprocess.PIPE,
                       env=dict(os.environ,**env))
    if bool(p.returncode) != reject:
        print(p.stdout[-2500:],p.stderr[-2500:])
        raise RuntimeError(p.returncode)
    return p.stdout

def overlay(kind):
    dest = work / kind
    dest.mkdir(exist_ok=True)
    for p in tree.iterdir():
        if p.name not in ('.git','loop','target') and not (dest/p.name).is_symlink():
            (dest/p.name).symlink_to(p)
    if (dest/'loop').exists():
        shutil.rmtree(dest/'loop')
    src=tree/'loop'
    dst=dest/'loop'
    def link_dir(a,b,children):
        b.mkdir()
        for item in a.iterdir():
            if item.name in children:
                link_dir(item,b/item.name,children[item.name])
            elif item.name in ('build.rs','logs.rs','storage.rs','lib.rs','hourly.rs'):
                shutil.copyfile(item,b/item.name)
            else:
                (b/item.name).symlink_to(item)
    link_dir(src,dst,{'src':{'hourly':{}}})
    return dest

cargo = ['cargo','test','--offline','--locked','-p','exact-loop']

def harvest():
    dest = overlay('reference')
    (work/'vectors.json').unlink(missing_ok=True)
    folder = dest/'loop/src/hourly'
    with (folder/'logs.rs').open('a') as f:
        f.write('\n'+Path('oracle/harvest.rs').read_text())
    result = run(cargo+['--config','profile.test.package.exact-loop.codegen-units=15','--lib','--','storage_vectors'], dest, STORAGE_VECTORS=str(work/'vectors.json'))
    assert '1 passed' in result,result
    v = (work/'vectors.json').read_bytes()
    if mode==['record']:
        data.write_bytes(v)
    assert v==data.read_bytes()

def lit(s):
    return 'b"'+''.join(chr(x) if 32<=x<127 and x not in (34,92) else f'\\x{x:02x}' for x in s.encode())+'"'

def tests():
    for i,(kind,*a) in enumerate(json.loads(data.read_text())):
        yield f'pub fn test_lo_storage_{i}() -> bool:'
        if kind=='name':
            yield '\tvar dst: FixedArray[u8,256]=fixed_new()'
            yield f'\tlet n=lo_storage_filename(unit: {a[0]}, text: {lit(a[1])}, edit dst: dst.as_mut_slice())'
            yield f'\treturn n=={len(a[2].encode())} and dst.as_slice().eq_at(0,{lit(a[2])})'
        elif kind=='status':
            yield f'\treturn lo_storage_failed({lit(a[0])})=={str(a[1]).lower()}'
        else:
            raise ValueError(kind)

def check_k(folder):
    source = '\n'.join(Path(p).read_text() for p in Path('order').read_text().split())
    (folder/'storage.lsrk').write_text(source)
    builds={}
    for name,flags in [('native',['--emit-abi','abi','--static-lib','libstorage.a']),('wasm32',['--target=wasm32','-o','storage.wasm'])]:
        r=json.loads(run([laser,'build','storage.lsrk','--release','--lean',*flags,'--json'],folder))
        assert r['ok'] and r['verification_mode']=='lean4'
        builds[name]=dict(approved=r['lean_approved'],residual=r['lean_total']-r['lean_approved'])
    replay='\n'.join(tests())
    def play(src, reject=False):
        (folder/'replay.lsrk').write_text(src+'\n'+replay+'\n')
        r=json.loads(run([laser,'test','replay.lsrk','--json'],folder,reject))
        assert not r['entry_errors'] and len(r['entries'])==1 and r['entries'][0]['status']=='complete'
        if reject:
            assert not r['ok'] and r['failed']>0
        else:
            assert r['ok'] and r['passed']==replay.count('fn test_lo_storage_') and len(r['arms'])==3
        return r
    r=play(source)
    mutations=['%2F','timed-out']
    for m in mutations:
        assert m in source
        play(source.replace(m,m[:-1]+'X',1),True)
    return builds,dict(tests=r['passed'],arms=r['arms'],mutations=len(mutations))

if __name__=='__main__':
    version=run([laser,'--version'])
    pin=run(['git','rev-parse','HEAD'],tree).strip() if (tree/'.git').exists() else os.environ['EXACT3_PIN']
    ev=dict(host=platform.platform(),exact3=pin,laser=re.search(r'git=(\w+)',version)[1],
            rustc=run(['rustc','--version']).strip(),commands=commands,passed=False)
    assert ev['laser']==os.environ['LASER_PIN']
    assert (tree/'rust-toolchain.toml').read_text().split('"')[1] in ev['rustc']
    try:
        if mode!=['replay']:
            harvest()
        ev['vectors']=len(json.loads(data.read_text()))
        ev['rung1'],ev['rung2']=check_k(work)
        ev['passed']=True
    finally:
        Path('evidence.json').write_text(json.dumps(ev,indent=2)+'\n')
