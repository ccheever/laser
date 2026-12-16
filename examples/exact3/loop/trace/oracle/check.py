import codec
import sys, os, json, shutil, subprocess, platform, re
from pathlib import Path

root = Path.cwd()
tree = Path(os.environ['RUST_TREE']).resolve()
work = Path(os.environ['CARGO_TARGET_DIR']).resolve()/'trace'
laser = os.environ['LASER']
evidence = dict(host=platform.platform(), exact3=os.environ['EXACT3_PIN'], laser=os.environ['K_PIN'])

def run(args, cwd=work, **kwargs):
    proc = subprocess.run(args, cwd=cwd, stdout=subprocess.PIPE, text=True, **kwargs)
    if proc.returncode:
        print(proc.stdout[-2500:])
        proc.check_returncode()
    return proc.stdout

def overlay(dest):
    dest.mkdir(exist_ok=True)
    for f in tree.iterdir():
        if f.name not in ('.git','loop','target') and not (dest/f.name).is_symlink():
            (dest/f.name).symlink_to(f)
    if (dest/'loop').exists():
        shutil.rmtree(dest/'loop')
    shutil.copytree(tree/'loop',dest/'loop')
    return dest/'loop'

def stage():
    for f in Path('vendor/base').glob('*.lsrk'):
        snapshot = sorted(Path('../../base/snapshot').glob('[0-9]*'))[-1]
        assert f.read_bytes()==(snapshot/f.name).read_bytes()
        print(f.name, snapshot.name)
        shutil.copy(f,work)
    shutil.copy('../types.lsrk',work)
    shutil.copy('../shared/unit_catalog.lsrk',work)
    shutil.copy('../units/catalog.lsrk',work/'units.lsrk')
    paths = [Path(p) for p in Path('order').read_text().splitlines()]
    imports, body = {}, []
    for p in paths:
        for line in p.read_text().splitlines():
            m=re.fullmatch(r'from "([^"]+)" import (.+)',line)
            if not m:
                body.append(line)
            elif m[1] not in [f.name for f in paths]:
                imports.setdefault(m[1],set()).update(m[2].split(', '))
    head=[f'from "{k}" import '+', '.join(sorted(v)) for k,v in imports.items()]
    text = '\n'.join(head+body)+'\n'
    (work/'trace.lsrk').write_text(text)

def build():
    evidence['rustc']=run(['rustc','--version']).strip()
    assert re.search(r'channel\s*=\s*"'+re.escape(evidence['rustc'].split()[1])+'"',(tree/'rust-toolchain.toml').read_text())
    evidence['rung1']={}
    for name,args in [('native',['--static-lib','libtrace.a','--emit-abi','abi']),('wasm',['--target=wasm32','-o','trace.wasm'])]:
        cmd=['build','trace.lsrk','--release','--lean','--json']+args
        r=json.loads(run([laser]+cmd))
        assert r['ok'] and r['verification_mode']=='lean4'
        evidence['rung1'][name]=dict(command='laser '+' '.join(cmd),approved=r['lean_approved'],residual=r['lean_total']-r['lean_approved'])
    assert evidence['laser'][:12] in (work/'abi/trace.rs').read_text().splitlines()[0]

def harvest(mode):
    dest=work/'reference'
    crate=overlay(dest)
    shutil.copy('oracle/harvest.rs',crate/'src/hourly/trace_oracle.rs')
    with (crate/'src/hourly.rs').open('a') as f:
        f.write('\npub mod trace_oracle;\n')
    (crate/'examples').mkdir(exist_ok=True)
    shutil.copy('oracle/compare.rs',crate/'examples/trace.rs')
    env=dict(os.environ,TRACE_BINDINGS=str(work/'abi/trace.rs'))
    b=crate/'build.rs'
    b.write_text(b.read_text().replace('fn main() {','fn main() {\n    println!("cargo:rustc-link-search=native='+str(work)+'");\n    println!("cargo:rustc-link-lib=static:-bundle=trace");'))
    cmd=['cargo','run','--offline','--locked','--release','-p','exact-loop','--example','trace','--',mode]
    evidence['oracle']=' '.join(cmd)
    return run(cmd,cwd=dest,env=env)

def literal(s):
    return 'b"'+''.join('\\x%02x'%b for b in s.encode())+'"'

def replay(lines):
    rows=list(map(json.loads,lines.splitlines()))
    body=['from "trace.lsrk" import lo_trace_message, lo_trace_parse, lo_trace_pretty, lo_trace_recording',
          'fn lo_trace_check(kind: u32, id, expected: Slice[u8]) -> bool:',
          '\tfacets no_gc, fuel','\tvar dst: FixedArray[u8,512]=fixed_new()',
          '\tlet n=lo_trace_message(kind:, id:, edit dst: dst.as_mut_slice().take_mut(expected.len))',
          '\tif n!=expected.len or not dst.as_slice().eq_at(0,expected): return false',
          '\treturn lo_trace_message(kind:, id:, edit dst: dst.as_mut_slice().take_mut(n-1))==0xffffffff']
    for i in range(0,len(rows),24):
        body+=['pub fn test_lo_trace_messages_%d() -> bool:'%i,'\tfacets no_gc, fuel']
        for kind,ident,answer in rows[i:i+24]:
            body.append(f'\tif not lo_trace_check(kind: {kind}, id: {literal(ident)}, expected: {literal(answer)}): return false')
        body.append('\treturn true')
    body.extend(codec.cases(literal))
    (work/'test.lsrk').write_text('\n'.join(body)+'\n')
    cmd=['test','test.lsrk','--json']
    r=json.loads(run([laser]+cmd))
    assert r['ok'] and len(r['arms'])==3 and r['passed'] and not r['entry_errors']
    assert [e['status'] for e in r['entries']]==['complete']
    assert all(t['status']=='passed' for t in r['entries'][0]['tests'])
    evidence['differential']=dict(command='laser '+' '.join(cmd),vectors=len(rows),tests=r['passed'],arms=r['arms'])

if __name__=='__main__':
    stage()
    build()
    mode=sys.argv[1] if sys.argv[1:] else 'vectors'
    data=harvest(mode)
    if mode=='bench':
        print(data,end='')
        sys.exit()
    file=Path('oracle/messages.jsonl')
    if mode=='record': file.write_text(data)
    assert data==file.read_text()
    parse=subprocess.run([work.parent/'release/examples/trace','parse'],text=True,capture_output=True)
    if parse.returncode: print(parse.stderr)
    parse.check_returncode()
    assert parse.stdout==Path('oracle/parse.jsonl').read_text()
    counts=re.search(r'generated (\d+) accepted (\d+) refused',parse.stderr)
    assert sum(map(int,counts.groups()))>=1000000
    evidence['parser']=dict(command='trace parse',accepted=int(counts[1]),refused=int(counts[2]),fixed=len(parse.stdout.splitlines()))
    replay(data)
    print(evidence)
    Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
