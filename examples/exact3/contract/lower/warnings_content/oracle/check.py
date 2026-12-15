"""Compare the original private helpers and the native, checked, Pilot and Wasm builds."""
from pathlib import Path
import library
import os, sys, json, platform, re, shutil, subprocess, hashlib

oracle = Path(__file__).resolve().parent
root = oracle.parent
env = os.environ
laser = env["LASER"]
work = Path(env["CARGO_TARGET_DIR"]).resolve() / "lower_content"
work.mkdir(parents=True, exist_ok=True)
env["TMPDIR"] = str(work)
mode = (sys.argv[1:] or ["check"])[0]
commands = []

def run(args, cwd=work, failure=False):
    cmd = [str(x) for x in args]
    commands.append(" ".join(cmd if "-L" not in cmd else cmd[:cmd.index("-L")]+["<cargo artifact paths>"]).replace(str(root),".").replace(str(work),"$work").replace(laser,"laser"))
    proc = subprocess.run(cmd, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    output = proc.stdout+proc.stderr
    if bool(proc.returncode) != failure:
        print(output[-4000:])
        sys.exit(f"{cmd[0]} {cmd[1:3]} returned {proc.returncode}")
    return proc.stdout if cmd[0]=="cargo" else output

def original(src, start, stop):
    return src[src.index(start):src.index(stop,src.index(start))]

def harvest():
    tree = Path(env["RUST_TREE"]).resolve()
    folder = tree/"contract/lower/src/warnings"
    src = (folder/"sounds.rs").read_text()
    # Private code is not exported by the crate. Compile the exact item text.
    items = original(src,"#[derive(Debug, PartialEq)]","pub(super) fn undeclared")
    items += original(src,"fn fits(","#[cfg(test)]")
    (work/"original.rs").write_text(items)
    spec = re.search(r'let kit = pieces\(("[^"]*")\)',src)[1]
    cases = re.findall(r'assert!\(!?fits\(&(kit|pieces\("[^"]*"\)), ("[^"]*")\)\);',src)
    assert len(cases)==src.count('assert!(')>0
    calls = ['add('+ (spec if p=='kit' else p[7:-1])+', '+path+');' for p,path in cases]
    (work/"harvest.rs").write_text('{\n'+'\n'.join(calls)+'\n}')
    rust = (oracle/"paths.rs").read_text()
    flags = []
    if mode=="extract":
        rust=rust.replace('use contract_lower as _;', '')
    else:
        raw=run(["cargo","build","--offline","--locked","-p","contract-lower","--release","--message-format=json"],tree)
        libs={r["target"]["name"]:Path(f) for r in map(json.loads,raw.splitlines())
              if r['reason']=='compiler-artifact' for f in r["filenames"] if f.endswith((".rlib",".so",".dylib"))}
        for d in sorted({f.parent for f in libs.values()}):
            flags+=["-L","dependency="+str(d)]
        flags+=["--extern","contract_lower="+str(libs["contract_lower"])]
    if mode=="bench":
        flags+=["--cfg","bench","-L",".","-lstatic=content"]
    (work/"paths.rs").write_text(rust)
    run(["rustc","--edition=2021","-O","-Cpanic=abort","paths.rs",*flags])
    return run(["./paths"])

def literal(h):
    return 'b"'+''.join(chr(x) if 32<=x<127 and x not in (34,92) else f'\\x{x:02x}' for x in bytes.fromhex(h))+'"'

def replay(rows):
    tests=""
    for i,row in enumerate(rows):
        kind,a,b,expected=row.split("\t")
        assert kind=="fits"
        if i%16==0:
            tests+=f"\npub fn test_cl_wc_paths_{i}() -> bool:\n  facets no_gc, fuel\n"
        tests+=f"  if cl_warnings_sound_fits(pattern: {literal(a)}, path: {literal(b)})!={expected}: return false\n"
        if i%16==15 or i+1==len(rows):
            tests+="  return true\n"
    return tests

def parity(source, tests, name="suite", failure=False):
    path=work/(name+".lsrk")
    path.write_text(source+"\n"+tests)
    log=run([laser,"test",path.name],failure=failure)
    print(log[-400:],flush=True)
    passed,total=map(int,re.search(r'(\d+)/(\d+) passed',log).groups())
    assert total==tests.count('pub fn test_cl_wc_')>0
    assert (passed<total)==failure
    return total

def main():
    vectors=oracle/"vectors.tsv"
    source=library.join(work)
    if mode=="bench":
        (work/"content.lsrk").write_text(source)
        run([laser,"build","content.lsrk","--release","--lean","--static-lib","libcontent.a","--emit-abi","abi"])
        print(harvest(),end="")
        return
    if mode not in ("k","replay"):
        live=harvest()
        if mode in ("record","extract"):
            vectors.write_text(live)
        assert live==vectors.read_text(), "oracle drift"
    rows=vectors.read_text().splitlines()
    extra=(oracle/"visitors.tsv").read_text().splitlines()
    tests=replay(rows)+library.tests(extra,literal)
    total=parity(source,tests)
    if mode=="replay": return
    (work/"content.lsrk").write_text(source)
    build=run([laser,"build","content.lsrk","--release","--lean","--static-lib","libcontent.a","--emit-abi","abi"])
    print(build[:600],flush=True)
    approved,sites=map(int,re.search(r'(\d+)/(\d+) CheckIr sites approved|LEAN (\d+)/(\d+)',build).group().replace("LEAN ","").split()[0].split('/'))
    (work/"suite.lsrk").write_text(source+"\n"+tests.replace("pub fn test_", "@export_abi\npub fn test_"))
    exports=[x for name in re.findall(r"pub fn (test_cl_wc_\w+)",tests) for x in ("--wasm-export","laser_"+name)]
    run([laser,"build","suite.lsrk","--release","--lean","--target=wasm32",*exports])
    print(run(["node",oracle/"wasm.js",total]),flush=True)
    mutant=source.replace("opened or at==last","opened or at!=last")
    assert mutant!=source
    parity(mutant,tests,"mutant",True)
    if mode not in ("check","record"): return
    evidence=dict(rust_pin=env["EXACT3_PIN"],compiler=env["K_PIN"],rustc=run(["rustc","--version"]).strip(),
        host=platform.platform(),source_sha256=hashlib.sha256(source.encode()).hexdigest(),
        vectors_sha256=hashlib.sha256(vectors.read_bytes()).hexdigest(),
        rung1=dict(approved=approved,residual=sites-approved),
        rung2=dict(vectors=len(rows)+len(extra),passed=total,wasm=total,mutations_refused=1),commands=commands)
    (root/"evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")

if __name__=="__main__":
    main()
