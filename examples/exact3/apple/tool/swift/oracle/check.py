from pathlib import Path
import json, os, platform, re, shutil, subprocess, sys

here = Path.cwd()
work = Path(os.environ["TMPDIR"]).resolve()
tree = Path(os.environ["RUST_TREE"]).resolve()
copy = work/"exact3"
tool = copy/"apple/tool"
laser = os.environ["LASER"]
sdk = Path("/Library/Developer/CommandLineTools/SDKs/MacOSX26.sdk")
mode = sys.argv[1:]
commands = []

def run(*args, cwd=work, env=None):
    commands.append(" ".join(map(str, args)))
    print(commands[-1], flush=True)
    p = subprocess.run(args, cwd=cwd, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    if p.returncode:
        print(p.stdout[-4000:])
        raise SystemExit(p.returncode)
    return p.stdout

def prepare():
    if not copy.exists():
        shutil.copytree(tree, copy, symlinks=True, ignore=lambda d,n: {'.git','target'} if Path(d)==tree else set())
    examples = tool/"examples"
    examples.mkdir(exist_ok=True)
    shutil.copyfile('oracle/reference.rs', examples/'at_swift.rs')

def compare(path, data):
    if mode in (["record"],["slice"]):
        Path(path).write_text(data)
    assert data == Path(path).read_text(), path

def source():
    from join import join
    return join(work)

def test_source():
    tests = []
    for line in Path('oracle/catalogue.txt').read_text().splitlines():
        mask, name = line.split()
        bits = ['true' if int(mask)&(1<<b) else 'false' for b in range(5)]
        args = ', '.join(k+': '+v for k,v in zip('vectors scene_admission native_hints typography images'.split(),bits))
        tests.append(f'''@export_abi
pub fn test_name_{mask}() -> bool:
	var dst: FixedArray[u8, 40]=fixed_new()
	let n=at_scene_catalogue({args}, edit dst: dst.as_mut_slice())
	if n!={len(name)} or not dst.as_slice().eq_at(0,b"{name}"): return false
	return at_scene_catalogue({args}, edit dst: dst.as_mut_slice().take_mut({len(name)-1}))== -{len(name)}
''')
    return '\n'.join(tests)

def main():
    version=run(laser,'--version').strip()
    evidence=dict(compiler_pin=re.search(r'git=(\w+)',version)[1], compiler=version,
                  host=platform.platform(), commands=commands)
    (work/'swift.lsrk').write_text(source())
    build=run(laser,'build','swift.lsrk','--release','--lean','--static-lib','libswiftk.a','--emit-abi','abi')
    print(build[-500:])
    a,t=map(int,(re.search(r"LEAN (\d+)/(\d+)",build) or re.search(r"(\d+)/(\d+) CheckIr",build)).groups())
    evidence["rung1"]=dict(approved=a,residual=t-a)
    if mode==["build"]: return
    if mode==['bench']:
        from baseline import benchmark
        return benchmark(tree,work,run)
    if mode==['slice']:
        src=(tree/'apple/tool/src/build/swift_hooks.rs').read_text()
        a=src.index("pub fn scene_catalogue(")
        ref=Path("oracle/reference.rs").read_text().split('\n',1)[1]
        (work/'slice.rs').write_text(src[a:src.index('\n}',a)+2]+'\n'+ref)
        run("rustc","--edition=2021","slice.rs")
        rust=run("./slice")
    else:
        prepare()
        rust=run("cargo","run","--offline","--locked","--quiet","-p","exact-apple-tool","--example","at_swift",cwd=copy)
    compare("oracle/catalogue.txt",rust)
    evidence.update(exact3_pin=os.environ['EXACT3_PIN'],rustc=run("rustc","--version").strip())
    (work/'survey.lsrk').write_text(source()+'\n'+test_source())
    env=dict(os.environ,SDKROOT=str(sdk)) if sdk.exists() else os.environ
    result=json.loads(run(laser,"test","survey.lsrk","--json",env=env))
    assert result['ok'] and result['passed']==32 and [e['status'] for e in result['entries']]==['complete']
    evidence['differential']=result['passed']
    evidence["commands"]=[x.replace(laser,"laser") for x in commands]
    Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
if __name__=='__main__': main()
