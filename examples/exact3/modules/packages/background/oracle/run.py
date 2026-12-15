from pathlib import Path
import json, os, platform, shutil, subprocess, sys

root = Path.cwd()
env = os.environ
laser = env['LASER']
rust = Path(env['RUST_TREE']).resolve()
tmp = Path(env['CARGO_TARGET_DIR']).resolve() / ('bgbench' if sys.argv[1:]==['bench'] else 'background')
tmp.mkdir(exist_ok=True, parents=True)
tree = tmp / 'workspace'
pkg = tree / 'modules/packages/background'
if tree.exists(): shutil.rmtree(tree)
shutil.copytree(rust, tree, dirs_exist_ok=True, symlinks=True, ignore=shutil.ignore_patterns(".git","target"))
(pkg/'examples').mkdir(exist_ok=True)
shutil.copyfile('oracle/vectors.rs',pkg/'examples/bg_vectors.rs')
cargo = ['cargo','run','--offline','--locked','-q','-p','exact-pkg-background','--example','bg_vectors']
vectors = subprocess.check_output(cargo,cwd=tree,text=True) if len(sys.argv)==1 else ''
if vectors: Path('oracle/vectors.jsonl').write_text(vectors)
rows = [json.loads(line) for line in vectors.split('\n') if line]
def lit(s):
    return 'b"' + ''.join(chr(x) if 32<=x<127 and x not in (34,92) else f'\\x{x:02x}' for x in s.encode()) + '"'

def tests():
    for i, (kind, task, ms, result) in enumerate(rows):
        yield f"""pub fn test_bg_{kind}_{i}() -> bool:
	var dst: FixedArray[u8, 96]=fixed_new()
	let n=bg_validate(task: {lit(task)}, ms: {ms}, edit dst: dst.as_mut_slice())
	if n!={len(result.encode())}: return false
	return base_compare(a: dst.as_slice().take(n), b: {lit(result)})==0
"""

src = '\n'.join(Path(p+'.lsrk').read_text() for p in ['vendor/base/text','vendor/base/radix','lib'])
def run(name, args, expect=True):
    proc=subprocess.run(args,cwd=tmp,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (tmp/(name+'.log')).write_text(proc.stdout)
    print(name,proc.stdout[-500:] if name!="verify" else "",flush=True)
    if (proc.returncode==0)!=expect: raise RuntimeError(name)
    return proc.stdout

(tmp/'background.lsrk').write_text(src)
proof=json.loads(run("verify",[laser,"verify","background.lsrk","--lean","--json"]))
assert proof["ok"] and proof["lean_certify_ok"]
run('build',[laser,'build','background.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libbg.a'])
if sys.argv[1:] == ["bench"]:
    from bench import bench
    bench(pkg,tmp.parent,tmp)
    sys.exit()
replay = src+'\n'+'\n'.join(tests())
(tmp/'replay.lsrk').write_text(replay)
run('replay',[laser,'test','replay.lsrk'])
(tmp/'seed.lsrk').write_text(replay.replace('ms>=BG_MIN','ms>BG_MIN'))
run('seed',[laser,'test','seed.lsrk'],False)
evidence=dict(rust="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",laser="dc92ac9bdf9c69cb80b57c2959c232341494323a",host=platform.platform(),
    rung1=dict(command="laser verify background.lsrk --lean",approved=proof["lean_approved_sites"],residual=proof["lean_total_sites"]-proof["lean_approved_sites"]),
    rung2=dict(commands=[' '.join(cargo),'laser test replay.lsrk','laser test seed.lsrk'],vectors=len(rows),seeds=1))
Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
