from pathlib import Path
import json, os, platform, random, re, shutil, subprocess, sys

work = Path(os.environ["TMPDIR"]).resolve()
tree = Path(os.environ["RUST_TREE"]).resolve()
laser = os.environ["LASER"]
def run(args, cwd=work, data=None):
    r = subprocess.run(args, cwd=cwd, text=True, stdout=subprocess.PIPE,
                       stderr=subprocess.STDOUT, input=data)
    if r.returncode:
        raise RuntimeError(r.stdout[-3500:])
    return r.stdout

def build():
    base = Path("../../../base/refresh.py")
    if base.exists():
        print(run([sys.executable, str(base), "vendor/base"], Path.cwd()))
    shutil.copyfile("vendor/base/text.lsrk", work/"text.lsrk")
    source = "\n".join(Path(p).read_text() for p in Path("order").read_text().splitlines())
    (work/"symbols.lsrk").write_text(source)
    args = ["build","symbols.lsrk","--release","--lean","--static-lib","libsymbols.a","--emit-abi","abi"]
    log = run([laser,*args])
    print(log[:500], flush=True)
    a,b = map(int,re.search(r"LEAN (\d+)/(\d+)",log).groups())
    return source,dict(command="laser "+" ".join(args),approved=a,residual=b-a)

def rust():
    cmd = ["cargo","build","--offline","--locked","--lib","-p","exact-apple-tool","--message-format=json"]
    with (work/"cargo.jsonl").open("w") as out:
        subprocess.run(cmd,cwd=tree,stdout=out,check=True)
    libs = [f for x in (work/"cargo.jsonl").read_text().splitlines() for f in json.loads(x).get("filenames",[]) if f.endswith((".rlib",".dylib",".so"))]
    lib, = [f for f in libs if Path(f).name.startswith("libexact_apple_tool")]
    return ["--extern","exact_apple_tool="+lib,*["-Ldependency="+d for d in sorted({str(Path(f).parent) for f in libs})]]

def names(flags):
    run(["rustc","--edition=2021","-O",str(Path("oracle/reference.rs").resolve()),*flags,"-o","reference"])
    test = (tree/"apple/tool/src/ledger_tests.rs").read_text().split("#[test]")[1]
    inputs = re.findall(r'rust_crate\("([^"]*)"\)',test)
    inputs += ["","__R","__RC","__RCs","__RCs_1_","__RC2a9","__ZN0","__ZN1a","__ZN1Z","__ZN2ab","__ZN2a","__ZN1!","__ZN2aa!","__RC2a@C1b","__RCsC1a","__ZN4294967296x","__ZN2é","__ZN1a.","__ZN2a0","__ZN1z","__ZN1A","__ZN19","__ZN2a_"]
    rng = random.Random(1172)
    for _ in range(25):
        x = "".join(rng.choices("azAZ09_/:",k=rng.randrange(1,12)))
        inputs.append(rng.choice(["__ZN","__RC","__RCs5_"])+str(len(x))+x)
    return run(["./reference"],data="\n".join(inputs)+"\n")

def literal(data):
    return 'b"'+''.join('\\x%02x'%x for x in data)+'"'

def main():
    source, lean = build()
    if sys.argv[1:]==["build"]: return
    if sys.argv[1:]==["bench"]:
        from bench import bench
        return bench(run,work,tree,rust())
    file = Path("oracle/names.tsv")
    if sys.argv[1:]!=["replay"]:
        actual = names(rust())
        if sys.argv[1:]==["harvest"]: file.write_text(actual)
        assert file.read_text()==actual
    tests = []
    for i,line in enumerate(file.read_text().splitlines()):
        expected,s=line.split("\t")
        tests.append(f"pub fn test_root_{i}() -> bool:\n\treturn at_ledger_rust_crate({literal(s.encode())})=={expected}\n")
    (work/"replay.lsrk").write_text(source+"\n"+"\n".join(tests))
    log = run([laser,"test","replay.lsrk"])
    print(log[-300:])
    assert f"{len(tests)}/{len(tests)} passed" in log and "3-arm parity" in log
    if sys.argv[1:]==["replay"]: return
    record = dict(compiler_pin=os.environ["K_PIN"],exact3_pin=os.environ["EXACT3_PIN"],
                  host=platform.platform(),rustc=run(["rustc","--version"]).strip(),
                  rung1=lean,differential=dict(command="laser test replay.lsrk",passed=len(tests)))
    Path("evidence.json").write_text(json.dumps(record,indent=2)+"\n")
if __name__=="__main__": main()
