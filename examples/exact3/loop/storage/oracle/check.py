import hashlib, json, os, platform, re, shutil, subprocess, sys, tempfile
from pathlib import Path
import traces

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
    with (folder/'storage.rs').open('a') as f:
        f.write('\n'+Path('oracle/walk.rs').read_text())
    result = run(cargo+['--config','profile.test.package.exact-loop.codegen-units=15','--lib','--','storage_vectors'], dest, STORAGE_WALK=str(work/'walk.json'), STORAGE_VECTORS=str(work/'vectors.json'))
    assert '2 passed' in result,result
    v=json.dumps(json.loads((work/'vectors.json').read_text())+json.loads((work/'walk.json').read_text()),ensure_ascii=False,separators=(',',':')).encode()
    if mode==['record']:
        data.write_bytes(v)
    assert v==data.read_bytes()

def lit(s):
    return 'b"'+''.join(chr(x) if 32<=x<127 and x not in (34,92) else f'\\x{x:02x}' for x in s.encode())+'"'

def tests():
    yield from traces.tests(lit)
    for i,(kind,*a) in enumerate(json.loads(data.read_text())):
        yield f'pub fn test_lo_storage_{i}() -> bool:'
        if kind=='name':
            yield '\tvar dst: FixedArray[u8,256]=fixed_new()'
            yield f'\tlet n=lo_storage_filename(unit: {a[0]}, text: {lit(a[1])}, edit dst: dst.as_mut_slice())'
            yield f'\treturn n=={len(a[2].encode())} and dst.as_slice().eq_at(0,{lit(a[2])})'
        elif kind=='status':
            yield f'\treturn lo_storage_failed({lit(a[0])})=={str(a[1]).lower()}'
        elif kind=='excerpt':
            yield '\tvar dst: FixedArray[u8,32000]=fixed_new()'
            yield f'\tlet n=lo_storage_failure_log(log: {lit(a[0])}, prefix: {lit(a[1])}, edit dst: dst.as_mut_slice())'
            yield f'\treturn n=={len(a[2].encode())} and dst.as_slice().eq_at(0,{lit(a[2])})'
        elif kind=='floor':
            yield f'\treturn lo_storage_minimum()=={a[0]}'
        elif kind=='space':
            yield f'\treturn lo_storage_available(blocks: {a[0]}, size: {a[1]})=={a[2]}'
        elif kind=='walk':
            name,kind,live,boundary,dirs,left,partial,workload,exists=a
            arg='\x02'+'\0'*15+chr(live)+'\0'*7+(name+'\0' if live else '')
            scans,visits,unlinks=workload
            yield f'\treturn lo_storage_fixture(input: {lit(arg)}, name: {lit(name)}, kind: {kind}, boundary: {int(boundary)}, dirs: {dirs}, left: {left}, partial: {partial}, scans: {scans}, visits: {visits}, unlinks: {unlinks}, exists: {int(exists)})'
        elif kind=='window':
            n,head,notice,tail=a
            sample='λ'+'t'*(n-16777216+48)
            yield '\tvar s: FixedArray[u64,64]=fixed_new()'
            yield '\tvar b: FixedArray[u8,64]=fixed_new()'
            yield f'\tlet m=lo_storage_window(output: {lit(sample)}, length: {n}, offset: 4194303, edit s: s.as_mut_slice(), edit b: b.as_mut_slice())'
            if notice=='λ':
                yield f'\treturn m==0 and s[22]=={head+2+tail} and s[23]=={n}'
            else:
                yield f'\treturn m=={len(notice)} and b.as_slice().eq_at(0,{lit(notice)}) and s[22]=={head} and s[23]=={n-tail}'
        else:
            raise ValueError(kind)

def stage(folder):
    for p in Path('vendor/base').glob('*.lsrk'):
        shutil.copy(p,folder)
    process = Path(os.environ.get('LO_STORAGE_POLICY','../process/policy.lsrk'))
    (folder/'process.lsrk').write_text(process.read_text().split('\n',1)[1])

def check_k(folder):
    stage(folder)
    source = '\n'.join(Path(p).read_text() for p in Path('order').read_text().split())
    (folder/'storage.lsrk').write_text(source)
    builds={}
    for name,flags in [('native',['--emit-abi','abi','--static-lib','libstorage.a']),('wasm32',['--target=wasm32','-o','storage.wasm'])]:
        r=json.loads(run([laser,'build','storage.lsrk','--release','--lean',*flags,'--json'],folder))
        assert r['ok'] and r['verification_mode']=='lean4'
        builds[name]=dict(approved=r['lean_approved'],residual=r['lean_total']-r['lean_approved'])
    replay=Path('oracle/replay.lsrk').read_text()+'\n'+'\n'.join(tests())
    def play(src, reject=False):
        (folder/'replay.lsrk').write_text(src+'\n'+replay+'\n')
        r=json.loads(run([laser,'test','replay.lsrk','--pilot-fuel','50000000','--json'],folder,reject))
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
