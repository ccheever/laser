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
    return funcs

def save(name,vectors):
    p=Path('oracle',name+'.tsv')
    if mode=='harvest': p.write_text(vectors)
    assert vectors==p.read_text(), name+' Rust results changed'
    stage[name]=dict(vectors=len(vectors.splitlines()),sha256=hashlib.sha256(vectors.encode()).hexdigest())

def literal(data):
    return 'b"'+''.join('\\x%02x'%c for c in data)+'"'

def tests():
    lines=[]
    for i,line in enumerate(Path('oracle/headers.tsv').read_text().splitlines()):
        s,w,h=line.split('\t')
        b=bytes.fromhex(s)
        if not b.startswith(b'GIF'): continue
        lines.append(f'\tif web_img_dims_decode({literal(b)})!={(int(w)<<32)+int(h)}: return {i+1}')
    return '\npub fn test_web_images_decode() -> u32:\n'+'\n'.join(lines)+'\n\treturn 0\n'

def stage_k():
    src=work/'webimages.lsrk'
    src.write_text(Path('img_dims.lsrk').read_text())
    stage['sha256']=hashlib.sha256(src.read_bytes()).hexdigest()
    for target,flags in [('native',['--emit-abi',work,'--static-lib',work/'libwebimages.a']),
                         ('wasm32',['--target=wasm32','-o',work/'webimages.wasm'])]:
        log=run(laser,'build',src,'--release','--lean',*flags)
        a,t=map(int,re.search(r'(?:LEAN )?(\d+)/(\d+)',log).groups())
        stage[target]=dict(approved=a,residual=t-a)
    return src.read_text()

def replay(src):
    cases=tests()
    p=work/'replay.lsrk'
    p.write_text(src+cases)
    result=json.loads(run(laser,'test',p,'--json'))
    assert result['arms']==['native-o3','native-asan-ubsan','pilot']
    assert result['ok'] and result['passed']==cases.count('pub fn test_')>0
    stage['replay']=result
    print(result,flush=True)
    faults=[('gif width','read_u16_le(6)','read_u16_le(7)')]
    stage['refused']=[]
    for name,a,b in faults:
        assert src.count(a)==1,a
        p.write_text(src.replace(a,b)+cases)
        r=json.loads(run(laser,'test',p,'--json',reject=True))
        assert not r['ok'] and r['failed']>0
        stage['refused'].append(name)

def main():
    global stage
    src=stage_k()
    if mode=='k': return
    stage=evidence['rung2']=dict(commands=[])
    evidence['rustc']=run('rustc','--version').strip()
    assert evidence['rustc'].split()[1] in (Path(env['RUST_TREE'])/'rust-toolchain.toml').read_text()
    headers()
    replay(src)

if __name__=='__main__':
    try: main()
    except Exception as e:
        evidence['failure']=clean(str(e))
        raise
    finally:
        if mode in ('harvest','check'):
            Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
