from pathlib import Path
import os, json, platform, re, subprocess as sp, sys, shutil
env = os.environ
work = Path(env["CARGO_TARGET_DIR"]).resolve() / "at_haptics"
work.mkdir(parents=True, exist_ok=True)
tree = work / "tree"
root = Path(env["RUST_TREE"]).resolve()
tool = tree / "apple/tool"
laser = env["LASER"]
native = env.copy()
if sys.platform=="darwin":
    sdk = Path(sp.check_output(["xcrun","--show-sdk-path"],text=True).strip()).parent / "MacOSX26.sdk"
    if not sdk.exists():
        pkg="com.apple.pkg.CLTools_SDK_macOS_LMOS"
        def pkgutil(flag):
            return sp.run(["pkgutil",flag,pkg],capture_output=True,text=True).stdout.splitlines()
        location=next((v.split(": ",1)[1] for v in pkgutil("--pkg-info") if v.startswith("location: ")),"")
        relative=next((v for v in pkgutil("--files") if re.search(r"SDKs/MacOSX26[.0-9]*\.sdk$",v)),"")
        if location and relative: sdk=Path(location)/relative
    if sdk.exists(): native["SDKROOT"]=str(sdk)
evidence = dict(host=platform.platform(), compiler=sp.check_output([laser,"--version"],text=True).strip(),
                rustc=sp.check_output(["rustc","--version"],text=True).strip(),
                exact3_pin=env["EXACT3_PIN"], compiler_pin=env["K_PIN"], checks=[])
assert env["K_PIN"] in evidence["compiler"]
def run(cmd, name, cwd=work, expected=True):
    proc = sp.run(cmd,cwd=cwd,env=native if cmd[0]==laser else env,
                  stdout=sp.PIPE,stderr=sp.STDOUT,text=True)
    (work/(name+".log")).write_text(proc.stdout)
    row=dict(command=" ".join(map(str,cmd)).replace(laser,"laser").replace(str(work),"$WORK"),
             exit=proc.returncode)
    evidence["checks"].append(row)
    if (proc.returncode==0)!=expected:
        row["output"]=proc.stdout[-2200:].replace(str(work),"$WORK")
        raise RuntimeError(row)
    return proc.stdout,row

def workspace():
    if not tree.exists():
        shutil.copytree(root,tree,symlinks=True,ignore=lambda path,names:{".git","target"} if Path(path)==root else set())
        sp.run(["git","init","-q"],cwd=tree,check=True)
    for name in ["haptics","ahap"]:
        rel=Path("apple/tool/src/build")/(name+".rs")
        shutil.copyfile(root/rel,tree/rel)
    (tool/"build.rs").unlink(missing_ok=True)
    with (tool/"src/build/haptics.rs").open("a") as f:
        f.write(Path("oracle/hooks.rs").read_text())

cargo=["cargo","test","--offline","--locked","-p","exact-apple-tool","--lib","--"]
def harvest():
    workspace()
    log,row=run(cargo+["haptic_vectors","--nocapture","--test-threads=1"],"harvest",tree)
    vectors=[json.loads(x.split("VECTOR ",1)[1]) for x in log.splitlines() if "VECTOR " in x]
    assert vectors
    row["vectors"]=len(vectors)
    actual="".join(json.dumps(v,ensure_ascii=False)+"\n" for v in vectors)
    path=Path("oracle/vectors.jsonl")
    if "--refresh" in sys.argv: path.write_text(actual)
    assert path.read_text()==actual
    return vectors

def lit(s):
    return 'b"'+''.join(chr(x) if 32<=x<=126 and x not in (34,92) else f'\\x{x:02x}' for x in s.encode())+'"'

def case(v):
    op,a,b,value=v
    args=f"universal: {str(a).lower()}, selected: {str(b).lower()}"
    if op=="prefix":
        slot=["exact_session_","exact_clock_shown_","exact_origin_view_","exact_worker_"].index(value)
        return f"return at_haptics_prefix(origin: false, captured: {str(a).lower()}, worker: {str(b).lower()})=={slot}"
    assert op=="press"
    return f"""var dst: FixedArray[u8, 256]=fixed_new()
	let n=at_haptics_press({args}, edit dst: dst.as_mut_slice())
	return n=={len(value)} and dst.as_slice().eq_at(0,{lit(value)})"""

def assemble():
    return "\n".join(Path(p).read_text() for p in Path("order").read_text().splitlines())
def build(source):
    (work/"haptic.lsrk").write_text(source)
    log,row=run([laser,"build","haptic.lsrk","--release","--lean","--static-lib","libhaptic.a","--emit-abi","abi"],"lean")
    a,b=map(int,re.search(r"(\d+)/(\d+) CheckIr sites approved by Lean",log).groups())
    row.update(approved=a,residual=b-a)
    print("Lean",a,b-a,flush=True)
def replay(source, vectors):
    tests="".join(f"\npub fn test_{v[0]}_{i}() -> bool:\n\tfacets no_gc, fuel\n\t{case(v)}\n" for i,v in enumerate(vectors))
    (work/"replay.lsrk").write_text(source+tests)
    log,row=run([laser,"test","replay.lsrk"],"replay")
    print(log[-500:],flush=True)
    row["passed"]=int(re.search(r"(\d+)/\d+ passed",log)[1])
    assert "3-arm parity" in log and row["passed"]==len(vectors)
def main():
    source=assemble()
    build(source)
    replay(source,harvest())
if __name__=="__main__":
    try: main()
    finally: Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
