from pathlib import Path
import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys, tempfile

root=Path.cwd()
mode=sys.argv[1] if len(sys.argv)>1 else 'check'
env=os.environ
laser=env['LASER']
rust=Path(env.get('RUST_TREE','')).resolve()
work=Path(env['CARGO_TARGET_DIR']).resolve()/'forma-watch'
work.mkdir(parents=True,exist_ok=True)
if mode=='replay':
    temp=tempfile.TemporaryDirectory(dir=work)
    work=Path(temp.name)
runs=[]
def call(args,rung=0):
    command=shlex.join(args).replace(laser,'$LASER')
    r=subprocess.run(args,cwd=work,text=True,capture_output=True)
    output=r.stdout+r.stderr
    if mode!='replay' or r.returncode: print(command,output[-1100:])
    row=dict(command=command,exit=r.returncode,rung=rung)
    lean=re.search(r'LEAN (\d+)/(\d+)',output)
    if lean: row.update(approved=int(lean[1]),residual=int(lean[2])-int(lean[1]))
    runs.append(row)
    r.check_returncode()
    return r.stdout

def lit(b):
    return 'b"'+''.join('\\x%02x'%x for x in b)+'"'

def tests():
    lines=[]
    for i,line in enumerate(Path('oracle/names.tsv').read_text().splitlines()):
        raw,spans=line.split('\t')
        words=spans.split(',') if spans else []
        lines.extend([f'pub fn test_cli_fw_names_{i}() -> bool:',
                      '\tvar dst: FixedArray[u32,128]=fixed_new()',
                      f'\tif cli_row_names(value: {lit(bytes.fromhex(raw))}, edit spans: dst.as_mut_slice())!={len(words)}: return false'])
        for j,v in enumerate(words): lines.append(f'\tif dst[{j}]!={v}: return false')
        lines.append('\treturn true')
    events=bytes(map(int,Path("oracle/checker.tsv").read_text().split()))
    lines.append(Path("oracle/checker.lsrk").read_text())
    lines.append("pub fn test_cli_fw_checker() -> bool:\n\treturn cli_fw_events("+lit(events)+")")
    return '\n'.join(lines)+'\n'+Path('oracle/guards.lsrk').read_text()

def original():
    source=(rust/'contract/cli/src/forma_walk.rs').read_text()
    (work/'row.rs').write_text(source[source.index('fn row_names('):].split('#[cfg(test)]')[0])
    values=re.findall(r'super::row_names\(("(?:[^"\\]|\\.)*")\)',source)
    assert len(values)==source.count('super::row_names(')>0
    values.extend(['""','"a.. a. .a 0z _ a- x.y(z)"', '"éz /one/ two \'q"','"AZaz09 Z-9. a1 (y)"'])
    (work/'inputs.rs').write_text('['+','.join(values)+']')
    shutil.copy('oracle/names.rs',work)
    call(['rustc','--edition=2021','-O','names.rs','-L','.','-l','static=watch'])
    if mode=='bench':
        samples=call(['./names','bench'])
        Path('oracle/bench.tsv').write_text(samples)
        return
    values=call(['./names'],2)
    runs[-1].update(vectors=len(values.splitlines()),random=1000000)
    if mode=='capture': Path('oracle/names.tsv').write_text(values)
    assert Path('oracle/names.tsv').read_text()==values
    check=(rust/'contract/cli/src/forma_check.rs').read_text()
    body=check[check.index('use std::collections'):check.index('/// What the background build reads')]
    body+=check[check.index('impl Checker {'):check.index('#[cfg(test)]\nmod tests')]
    (work/'checker_body.rs').write_text(body)
    shutil.copy('oracle/checker.rs',work)
    call(['rustc','--edition=2021','-O','checker.rs'])
    events=call(['./checker'],2)
    runs[-1].update(events=len(events.splitlines()))
    if mode=='capture': Path('oracle/checker.tsv').write_text(events)
    assert Path('oracle/checker.tsv').read_text()==events

for p in Path('vendor/base').glob('*.lsrk'):
    if mode!='replay':
        newest=sorted(Path('../../../base/snapshot').glob('[0-9]*'))[-1]
        assert p.read_bytes()==(newest/p.name).read_bytes()
        print(p.name,newest.name)
    shutil.copy(p,work)
source='\n'.join(Path(p).read_text() for p in Path('sources.txt').read_text().splitlines())
(work/'watch.lsrk').write_text(source)
if mode!='replay':
    pin=re.search(r'git=(\w+)',call([laser,'--version']))[1]
    assert pin==env['K_PIN']
    evidence=dict(compiler=pin,exact3=env['EXACT3_PIN'],host=platform.platform(),runs=runs,
                  rustc=call(['rustc','--version']).strip(),sha256=hashlib.sha256(source.encode()).hexdigest())
    call([laser,'build','watch.lsrk','--lean','--release','--static-lib','libwatch.a','--emit-abi','abi'],1)
    if mode!='--k-only': original()
    if mode=='bench': sys.exit()
test=tests()
(work/'tests.lsrk').write_text(source+'\n'+test)
result=json.loads(call([laser,'test','tests.lsrk','--json'],2))
names=re.findall(r'^pub fn (test_cli_\w+)\(\)',test,re.M)
assert result['ok'] and result['passed']==len(names) and [e['status'] for e in result['entries']]==['complete']
runs[-1].update(passed=len(names),arms=['O3','ASan/UBSan','Pilot'])
if mode=='replay': sys.exit()
driver='\n@export_abi\npub fn cli_fw_run() -> u32:\n'
driver+=''.join(f'\tif not {n}(): return {i+1}\n' for i,n in enumerate(names))
(work/'wasm.lsrk').write_text(source+'\n'+test+driver+'\treturn 0\n')
call([laser,'build','wasm.lsrk','--target=wasm32','--lean','--release','--wasm-export','laser_cli_fw_run','-o','tests.wasm'],1)
shutil.copy('oracle/wasm.js',work)
call(['node','wasm.js'],2)
runs[-1].update(passed=len(names))
if mode!='--k-only': Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
