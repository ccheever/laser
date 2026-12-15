import os, sys, json, shutil, subprocess, shlex, platform, hashlib
from pathlib import Path

env = os.environ
tmp = Path(env['TMPDIR'])
laser = env['LASER']
mode = sys.argv[1:] or ['check']
commands = []
def run(*args, reject=False):
    label = shlex.join(list(map(str,args)))
    for key in ('LASER','RUST_TREE','TMPDIR','CARGO_TARGET_DIR','HOME'):
        if env.get(key):
            label = label.replace(env[key], '$'+key)
    commands.append(label)
    p = subprocess.run(args,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
    if bool(p.returncode) != reject:
        raise RuntimeError(label+'\n'+p.stdout[-1600:]+p.stderr[-1600:])
    return p.stdout

def literal(h):
    return 'b"'+''.join(chr(i) if 32<=i<127 and i not in (34,92) else '\\x%02x'%i for i in bytes.fromhex(h))+'"'

def tests(lines):
    for i,line in enumerate(lines):
        op,a,b,n,s = line.split('\t')
        assert op=='parts'
        yield f'''pub fn test_web_hooks_{i}() -> bool:
	facets no_gc, fuel
	var d: FixedArray[u8, 256]=fixed_new()
	let n=web_hooks_parts(template: {literal(a)}, pairs: {literal(b)}, edit dst: d.as_mut_slice())
	return n=={n} and d.as_slice().eq_at(0, {literal(s if int(n)>=0 else '')})
'''

def reference():
    src=Path(env['RUST_TREE'])/'web/src'
    raw=(src/'events.rs').read_text()
    start=raw.index('pub(crate) fn replace_once(')
    (tmp/'replace.rs').write_text(raw[start:raw.index('\n}',start)+2])
    run('rustc','--edition=2024','-O','oracle/reference.rs','-o',tmp/'ref')
    return run(tmp/'ref')

def replay(body, cases):
    file=tmp/'replay.lsrk'
    file.write_text(body+'\n'+cases)
    return json.loads(run(laser,'test',file,'--json'))

shutil.copy('vendor/base/006/text.lsrk',tmp)
if Path('../types.lsrk').exists():
    shutil.copy('../types.lsrk',tmp)
body='\n'.join(p.read_text() for p in sorted(Path('.').glob('*.lsrk')))
file=tmp/'hooks.lsrk'
file.write_text(body)
lines=Path('oracle/vectors.tsv').read_text().splitlines()
cases='\n'.join(tests(lines))
if mode==['replay']:
    print(replay(body,cases))
    sys.exit()
e=dict(host=platform.platform(),rustc=run('rustc','--version').strip(),compiler_pin=env['K_PIN'],
       rust_pin=env['EXACT3_PIN'],k_sha256=hashlib.sha256(body.encode()).hexdigest())
build=json.loads(run(laser,'build',file,'--release','--lean','--emit-abi',tmp/'abi','--static-lib',tmp/'libhooks.a','--json'))
assert build['verification_mode']=='lean4'
e['rung1']=dict(commands=commands,approved=build['lean_approved'],residual=build['lean_total']-build['lean_approved'])
commands=[]
assert reference().splitlines()==lines
if mode==['bench']:
    run('rustc','--edition=2021','-O','oracle/bench.rs','-L',tmp,'-lstatic=hooks','-o',tmp/'bench')
    print(run(tmp/'bench'))
    sys.exit()
result=replay(body,cases)
print(result,flush=True)
assert result['ok']
mutant=body.replace('if found==buf.len: return -4','if found==buf.len: return 0')
assert mutant!=body
(tmp/'mutant.lsrk').write_text(mutant+'\n'+cases)
failed=json.loads(run(laser,'test',tmp/'mutant.lsrk','--json',reject=True))
assert failed['failures']
e['rung2']=dict(commands=commands,vectors=len(lines),tests=result,mutations_refused=1)
Path('evidence.json').write_text(json.dumps(e,indent=2)+'\n')
