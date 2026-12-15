import os, json, hashlib, subprocess, platform, shutil, sys, re, shlex
from pathlib import Path

env = os.environ
work = Path(env['TMPDIR'])
laser = env['LASER']
mode = (sys.argv[1:] or ['check'])[0]
evidence = dict(host=platform.platform(),compiler_pin=env['K_PIN'], rust_pin=env['EXACT3_PIN'])
stage = evidence['rung1'] = dict(commands=[])

def clean(s):
    for k in ['TMPDIR','LASER','RUST_TREE','CARGO_TARGET_DIR','HOME']:
        if env.get(k):
            s = s.replace(env[k],'$'+k)
    return s

def run(*cmd, reject=False, **kwargs):
    label = clean(shlex.join(list(map(str,cmd))))
    stage['commands'].append(label)
    print(label[:128],flush=True)
    p = subprocess.run(cmd, text=True, capture_output=True, **kwargs)
    if bool(p.returncode)!=reject:
        raise RuntimeError(label+'\n'+p.stdout[-1500:]+p.stderr[-2500:])
    return p.stdout

def part(source,start,end):
    a=source.index(start)
    return source[a:source.index(end,a)]

def headers():
    # Crate-private pure functions and fixture constructors copied verbatim.
    src=(Path(env['RUST_TREE'])/'web/src/img_dims.rs').read_text()
    funcs=part(src,'const MAX_DIM','pub(crate) struct')+part(src,'fn valid','/// Resolve geometry')
    cases=part(src,'    fn minimal_png','    #[test]\n    fn seeded_tx_img_geometry')
    cases=cases.replace('    #[test]','').replace('decode(', 'captured(')
    wrapper='fn captured(data:&[u8])->Option<(u32,u32)>{emit(data);decode(data)}\n'
    rust=work/'headers.rs'
    rust.write_text(funcs+wrapper+cases+Path('oracle/headers.rs').read_text())
    run('rustc','--edition=2021','-O',rust,'-o',work/'headers')
    vectors=run(work/'headers')
    save('headers',vectors)
    return funcs+cases.split('fn seeded_tx_img_dims_decoders')[0]

def save(name,vectors):
    p=Path('oracle',name+'.tsv')
    if mode=='harvest': p.write_text(vectors)
    assert vectors==p.read_text(), name+' Rust results changed'
    stage[name]=dict(vectors=len(vectors.splitlines()),sha256=hashlib.sha256(vectors.encode()).hexdigest())

def literal(data):
    return 'b"'+''.join('\\x%02x'%c for c in data)+'"'

def tests():
    from struct import pack
    data=bytearray()
    for line in Path('oracle/headers.tsv').read_text().splitlines():
        s,w,h=line.split(chr(9))
        b=bytes.fromhex(s)
        data+=pack('<III',len(b),int(w),int(h))+b
    return """
pub fn test_web_images_decode() -> u32:
	facets fuel
	let data="""+literal(data)+"""
	var i: u32=0
	var n: u32=0
	while i<data.len:
		let size=data.read_u32_le(i)
		let expected=(as_u64(data.read_u32_le(i+4))<<32)|as_u64(data.read_u32_le(i+8))
		i+=12
		n+=1
		if web_img_dims_decode(data.tail(i).take(size))!=expected: return n
		i+=size
	return 0
"""

def stage_k():
    src=work/'webimages.lsrk'
    latest=max(Path('../../base/snapshot').glob('[0-9]*'))
    for f in Path('vendor/base').glob('*/*.lsrk'):
        assert f.read_bytes()==(latest/f.name).read_bytes(),f
        shutil.copyfile(f,work/f.name)
    stage['base']=latest.name
    print('base snapshot',latest.name)
    shutil.copyfile('../types.lsrk',work/'types.lsrk')
    src.write_text('\n'.join(Path(name).read_text() for name in Path('order').read_text().split()))
    stage['sha256']=hashlib.sha256(src.read_bytes()).hexdigest()
    for target,flags in [('native',['--emit-abi',work,'--static-lib',work/'libwebimages.a']),
                         ('wasm32',['--target=wasm32','-o',work/'webimages.wasm'])]:
        log=run(laser,'build',src,'--release','--lean',*flags)
        a,t=map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
        stage[target]=dict(approved=a,residual=t-a)
    return src.read_text()

def replay(src):
    from fixtures import fixtures, flows
    cases=tests()+fixtures(literal)+flows(literal)+Path('oracle/state.lsrk').read_text()
    p=work/'replay.lsrk'
    p.write_text(src+cases)
    result=json.loads(run(laser,'test',p,'--pilot-fuel','50000000','--json'))
    assert result['arms']==['native-o3','native-asan-ubsan','pilot']
    assert result['ok'] and result['passed']==cases.count('pub fn test_')>0
    stage['replay']=result
    print(result,flush=True)
    faults=[('gif width','read_u16_le(6)','read_u16_le(7)')]
    if mode=='replay': return
    stage['refused']=[]
    for name,a,b in faults:
        assert src.count(a)==1,a
        p.write_text(src.replace(a,b)+cases)
        r=json.loads(run(laser,'test',p,'--pilot-fuel','50000000','--json',reject=True))
        assert not r['ok'] and r['failed']>0
        stage['refused'].append(name)

def main():
    global stage
    src=stage_k()
    if mode=='k': return
    if mode in ('linked','full'):
        from integration import run_suites
        stage=evidence['rung3']=dict(commands=[])
        return run_suites(work,run,stage,clean,mode=='full')
    if mode=='replay': return replay(src)
    stage=evidence['rung2']=dict(commands=[])
    evidence['rustc']=run('rustc','--version').strip()
    assert evidence['rustc'].split()[1] in (Path(env['RUST_TREE'])/'rust-toolchain.toml').read_text()
    if mode!='bench':
        from tree import harvest
        save('fixtures',harvest(work,run))
        save('flow',(work/'flow.tsv').read_text())
    from native import compare
    compare(mode,run,work,stage,headers())
    if mode!='bench': replay(src)

if __name__=='__main__':
    try: main()
    except Exception as e:
        evidence['failure']=clean(str(e))
        raise
    finally:
        if mode in ('linked','full'): (work/(mode+'.json')).write_text(json.dumps(evidence,indent=2))
        if mode in ('harvest','check'):
            Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
