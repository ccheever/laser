from pathlib import Path
import hashlib, re, shlex, json, os, platform, shutil, subprocess, sys

from module import joined
from bridge import workspace, bridge
env = os.environ
laser = str(Path(shutil.which(env['LASER'])).resolve())
def pin(name,checkout):
    value=(env.get("K_PIN") or env.get("LASER_PIN")) if name=="compiler" else env.get("EXACT3_PIN")
    if not value:
        value=subprocess.check_output(["git","-C",checkout,"rev-parse","HEAD"],text=True).strip()
    assert re.fullmatch("[0-9a-f]{40}",value)
    return value

compiler_dir=Path(laser).parent
compiler_pin=pin("compiler",compiler_dir)
compiler_hash=hashlib.sha256(Path(laser).read_bytes()).hexdigest()
mode=sys.argv[1:]
if mode not in ([], ['build'], ['bench']):
    sys.exit('usage: check.sh [build|bench]')
tmp = Path(env['CARGO_TARGET_DIR']).resolve() / ('background' + ('-'+mode[0] if mode else ''))
tmp.mkdir(exist_ok=True, parents=True)
if not mode:
    (tmp/'evidence.json').unlink(missing_ok=True)
def lit(s):
    return 'b"' + ''.join(chr(x) if 32<=x<127 and x not in (34,92) else f'\\x{x:02x}' for x in (s if isinstance(s,bytes) else s.encode())) + '"'

def pack(x):
    return x.to_bytes(4,'little') if isinstance(x,int) else pack(len(x.encode()))+x.encode()

def wire(x):
    return json.dumps(x,ensure_ascii=False,separators=(',',':'))

def tests():
    for i, (kind, *args) in enumerate(rows):
        name=f'pub fn test_bg_{kind}_{i}() -> bool:'
        result=args.pop()
        if kind=='host':
            from host import host_test
            yield host_test(name,result,lit,wire)
            continue
        if kind=='redirect':
            grants,urls=args
            tag,hop,url=result
            assert not tag or urls[hop]==url
            g=lit(b''.join(pack(x) for row in grants for x in row))
            u=lit(b''.join(pack(x) for x in urls))
            yield f"{name}\n\treturn bg_redirect(g: {g}, urls: {u})=={(hop<<32)|tag}\n"
            continue
        locals_k=''
        if kind in ('initial','ids','step','default','settled_reply'):
            result=wire(result)
            param=''
            if args:
                data=wire(args[0])
                param=f's: {lit(data)}, '
                if kind=='step':
                    size=max(len(data.encode()),len(result.encode()))
                    for buf in ('value','tmp'):
                        locals_k+=f'var {buf}: FixedArray[u8, {size}]=fixed_new()\n\t'
                        param+=f'edit {buf}: {buf}.as_mut_slice(), '
            call=f'bg_{kind}({param}edit dst: dst.as_mut_slice())'
        elif kind=='schema':
            call='bg_schema(edit dst: dst.as_mut_slice())'
        elif kind=='validate':
            task,ms=args
            call=f'bg_validate(task: {lit(task)}, ms: {ms}, edit dst: dst.as_mut_slice())'
        else:
            raise ValueError(kind)
        n=len(result.encode())
        yield f"""{name}
	var dst: FixedArray[u8, {max(n,1)}]=fixed_new()
	{locals_k}let n={call}
	if n!={n}: return false
	return base_compare(a: dst.as_slice().take(n), b: {lit(result)})==0
"""

from providers import verify_base
base_snapshot=verify_base()
src = joined()
commands=[]
def run(name, args, expect=True, cwd=tmp):
    commands.append(shlex.join(['$LASER' if a==laser else a.replace(str(tmp),'$WORK') for a in args]).replace("'$LASER'",'$LASER'))
    proc=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT if name=='integrated' else subprocess.PIPE,text=True)
    proc.stderr=proc.stderr or ''
    (tmp/(name+'.log')).write_text(proc.stderr+proc.stdout)
    if (proc.returncode==0)!=expect:
        raise RuntimeError(name+'\n'+proc.stderr[-3000:]+proc.stdout[-2000:])
    print(name,proc.stdout.strip().split('\n')[-1][:150] if name=='node' else 'ok',flush=True)
    return proc.stdout

def sha(s):
    return hashlib.sha256(s).hexdigest()

declared=re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)',src,re.M)
assert len(declared)==len(set(declared))
(tmp/'background.lsrk').write_text(src)
proof=json.loads(run("verify",[laser,"verify","background.lsrk","--lean","--json"]))
assert proof["ok"] and proof["lean_certify_ok"]
run('build',[laser,'build','background.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libbg.a'])
if mode==['build']:
    print(tmp/'libbg.a')
    sys.exit()
rust = Path(env.get('RUST_TREE') or env['EXACT3_BASE']).resolve()
tree = tmp / 'workspace'
pkg = tree / 'modules/packages/background'
if tree.exists(): shutil.rmtree(tree)
workspace(rust,tree)
(pkg/'examples').mkdir(exist_ok=True)
(pkg/'examples/bg_refusals').mkdir(exist_ok=True)
shutil.copyfile('oracle/refusals.rs',pkg/'examples/bg_refusals/mod.rs')
shutil.copyfile('oracle/vectors.rs',pkg/'examples/bg_vectors.rs')
(pkg/'examples/doors').mkdir(exist_ok=True)
shutil.copyfile('oracle/doors.rs',pkg/'examples/doors/mod.rs')
cargo = ['cargo','run','--offline','--locked','-q','-p','exact-pkg-background','--example','bg_vectors']
if mode==['bench']:
    from bench import bench
    bench(pkg,tmp.parent,tmp)
    sys.exit()

evidence=dict(rust_pin=pin("exact3",rust),
    compiler_pin=compiler_pin,
    compiler_sha256=compiler_hash,source_sha256=sha(src.encode()),
    lean_sha256=sha(Path(env['LASER_LEAN_CHECK']).read_bytes()),
    rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),host=platform.platform(),
    rung1=dict(commands=commands,base=base_snapshot,functions=proof['total_fns'],approved=proof["lean_approved_sites"],
        residual=proof["lean_total_sites"]-proof["lean_approved_sites"]))
commands=[]
shutil.copyfile('oracle/debug_table.rs',tmp/'debug_table.rs')
run('table-build',['rustc','--edition=2021','-O','debug_table.rs','-o','debug_table'])
table=run('table',['./debug_table'])
assert table==Path('debug_table.lsrk').read_text(), 'Rust str::Debug table changed'
shutil.copyfile('oracle/scale.rs',pkg/'examples/bg_scale.rs')
scale_cmd=cargo[:-1]+['bg_scale']
scale_reference=run('scale-rust',scale_cmd,cwd=tree)
vectors=run('oracle',cargo,cwd=tree)
(tmp/'vectors.jsonl').write_text(vectors)
assert vectors==Path('oracle/vectors.jsonl').read_text(), 'Rust oracle differs from committed vectors'
rows=[json.loads(line) for line in vectors.split('\n') if line]
cases=list(tests())
private=['pub fn test_bg_'+piece for piece in Path('oracle/private.lsrk').read_text().split('pub fn test_bg_')[1:]]
cases.extend(private)
(tmp/'replay.lsrk').write_text(src+'\n'+'\n'.join(cases))
from test_report import verify_tests
assert len(verify_tests(run,laser,'replay','replay.lsrk',(tmp/'replay.lsrk').read_text()))==len(cases)
from sources import source_replay
from wasm import replay_wasm
from mutations import check_mutations
source_count=source_replay(pkg,cargo,tree,tmp,lit,laser,run)
replay_wasm(tmp,rows,wire,pack,laser,run)
bridge(pkg/'examples/bridge',tmp)
shutil.copyfile('oracle/traits.rs',pkg/'examples/doors/traits.rs')
shutil.copyfile('oracle/generated.rs',pkg/'examples/bg_generated.rs')
run('generated-build',['cargo','rustc','--offline','--locked','--release','--example','bg_generated',
    '--','-Lnative='+str(tmp),'-lstatic=bg'],cwd=pkg)
generated=json.loads(run('generated',['../release/examples/bg_generated']))
entries=set(re.findall(r'@export_abi\npub fn (bg_\w+)\((?!edit )',src))
assert entries==set(generated) and min(generated.values())>=1_000_000,generated
(pkg/'examples/bg_generated.rs').unlink()
refused=check_mutations(src,cases,tmp,laser,run)
evidence['rung2']=dict(commands=commands,vectors=len(rows),vector_sha256=sha(vectors.encode()),
    host_commands=sum(len(row[1]) for row in rows if row[0]=='host'),
    private=len(private),source_searches=source_count,passed_per_arm=source_count+len(cases),
    generated=generated,debug_table_sha256=sha(table.encode()),
    wasm_vectors=len(rows),refused_mutations=refused)
commands=[]
shutil.copyfile('oracle/adapter/limits.rs',tmp/'limits.rs')
shutil.copyfile('oracle/limits_tests.rs',tmp/'limits_tests.rs')
run('limits-build',['rustc','--edition=2021','--test','limits_tests.rs','-o','limits_tests'])
limits=run('limits',['./limits_tests'])
limit_count=int(re.search(r'test result: ok\. (\d+) passed; 0 failed;',limits)[1])
assert limit_count>0
from entries import controls
independent=controls(pkg,tmp,run)
from integration import integrated,swift_probes
counts=integrated(rust,tree,pkg,tmp,run)
swift=swift_probes(tree,run)
from trace_calls import trace
observed=trace(tmp,tree,src,run,cargo,vectors,rust,pkg,scale_cmd,scale_reference)
evidence['rung3']=dict(commands=commands,crates=counts,limit_tests=limit_count,adapter_vectors=len(rows),swift_probes=swift,**observed,**independent)
from sweep import verify_sweeps
evidence["rung2"]["automatic"]=verify_sweeps(compiler_pin)
assert compiler_pin==pin("compiler",compiler_dir)
assert evidence["rust_pin"]==pin("exact3",rust)
assert evidence["compiler_sha256"]==sha(Path(laser).read_bytes())
(tmp/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
print(json.dumps(counts))
print(tmp/'evidence.json')
