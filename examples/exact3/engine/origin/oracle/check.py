import hashlib, json, os, platform, re, subprocess, sys
from pathlib import Path

env = os.environ
work = Path(env['TMPDIR'])
laser = env['LASER']
files = ['types', 'lib', 'links']
src = '\n'.join(Path(f+'.lsrk').read_text() for f in files)
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
commands = []

def run(*args, cwd=work, bad=False):
    cmd = ' '.join(map(str,args)).replace(laser,'$LASER').replace(str(work),'$WORK').replace(str(Path.cwd()),'.').replace(str(Path(env['CARGO_TARGET_DIR'])),'$CARGO_TARGET_DIR')
    options = dict(env, CCC_OVERRIDE_OPTIONS='x-fuse-ld=lld') if args[:2]==(laser,'test') else env
    p = subprocess.run(args, env=options, cwd=cwd, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if args[0]=='rustc' and '-o' in args:
        cmd=re.sub(r'(-Ldependency=\S+ )+',r'[Cargo artifact search paths] ',cmd)
    commands.append({'command':cmd,'exit':p.returncode})
    if (p.returncode!=0)!=bad:
        print(cmd,p.stdout[-3000:])
        raise RuntimeError(cmd)
    return p.stdout

def rust(file, release=False, extra=()):
    args=['cargo','build','--offline','--locked','-p','exact-engine-origin','--message-format=json']
    if release: args.append('--release')
    log=run(*args,cwd=tree)
    artifacts=[json.loads(line) for line in log.splitlines() if line.startswith('{')]
    libs={r['target']['name']:p for r in artifacts if r['reason']=='compiler-artifact'
          for p in r['filenames'] if p.endswith('.rlib')}
    run('rustc','--edition=2021',Path('oracle',file+'.rs').resolve(),'-o',file,
        *['-Ldependency='+p for p in sorted({str(Path(f).parent) for r in artifacts if r['reason']=='compiler-artifact' for f in r['filenames']})],
        '--extern','exact_engine_origin='+libs['exact_engine_origin'],*extra)
    return run(work/file,cwd=tree)

def literal(b):
    return 'b"'+''.join(f'\\x{n:02x}' for n in b)+'"'

def cases(data):
    fields=bytearray()
    clocks=bytearray()
    for row in data.splitlines():
        tag,x,*v=row.split()
        if tag=='field':
            fields.extend(int(x).to_bytes(4,'little'))
            fields.extend(int(v[0]).to_bytes(4,'little'))
        elif tag=='clock':
            a,b,c,n=v
            clocks.extend([int(x),a=='true',b=='true',c=='true',int(n)])
        else: raise ValueError(row)
    return f'''
@export_abi
pub fn test_eo_fields() -> bool:
	let s={literal(fields)}
	for i in 0..<{len(fields)//8}:
		if eo_field_number(place: s.read_u32_le(i*8))!=s.read_u32_le(i*8+4): return false
	return true

@export_abi
pub fn test_eo_clocks() -> bool:
	let s={literal(clocks)}
	for i in 0..<{len(clocks)//5}:
		let x=i*5
		let c=eo_from_bits(bits: as_u32(s[x]))
		if c.wall!=(s[x+1]!=0) or c.elapsed!=(s[x+2]!=0) or c.wake!=(s[x+3]!=0): return false
		if eo_bits(wall: c.wall, elapsed: c.elapsed, wake: c.wake)!=as_u32(s[x+4]): return false
	return true
'''

def replay(source,tests,bad=False):
    (work/'cases.lsrk').write_text(source+tests)
    log=run(laser,'test','cases.lsrk',bad=bad)
    if bad:
        assert 'FAIL test_eo_' in log, log[:800]
        return
    ok,total=map(int,re.search(r'(\d+)/(\d+) passed',log).groups())
    assert ok==total==tests.count('pub fn test_'),log[:400]
    return ok

def library():
    (work/'origin.lsrk').write_text(src)
    log=run(laser,'build','origin.lsrk','--release','--lean','--emit-abi','abi','--static-lib','liborigin.a')
    ok,n,left=map(int,re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual',log).groups())
    assert ok+left==n
    return dict(approved=ok,sites=n,residual=left,sha256=hashlib.sha256(src.encode()).hexdigest())

vectors=Path('oracle/vectors.txt')
if mode=='replay':
    print(replay(src,cases(vectors.read_text())))
    sys.exit()
tree=Path(env['RUST_TREE'])
rustc=run('rustc','--version').strip()
assert rustc.startswith('rustc 1.100.1 ')
lean=library()
if mode=='bench':
    original=(tree/'engine/origin/src/lib.rs').read_text()
    field=re.search(r'pub const fn field_number.*?\n}',original,re.S)[0]
    (work/'field.rs').write_text(field)
    env.update(EO_ABI=str(work/'abi/origin.rs'),EO_FIELD=str(work/'field.rs'))
    run('rustc','--edition=2021','-O',Path('oracle/bench.rs').resolve(),'-L','.', '-lstatic=origin','-o','bench')
    print(run(work/'bench'),end='')
    sys.exit()
data=rust('reference')
if vectors.exists(): assert vectors.read_text()==data
else: vectors.write_text(data)
tests=cases(data)
passed=replay(src,tests)
mutations=[('place+1','place+2'),('bits&4','bits&2'),('bits|2','bits|4')]
for original,wrong in mutations:
    assert src.count(original)==1
    replay(src.replace(original,wrong),tests,True)
evidence=dict(host=platform.platform(),rustc=rustc,compiler=env['LASER_PIN'],exact3=env['EXACT3_PIN'],
              rung1=lean,rung2=dict(vectors=len(data.splitlines()),passed=passed,mutations=len(mutations)),
              rung3=None,commands=commands)
Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
print(lean,evidence['rung2'])
