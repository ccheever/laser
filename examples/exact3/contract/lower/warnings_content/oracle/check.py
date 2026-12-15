"""Compare the original private helpers and the native, checked, Pilot and Wasm builds."""
from pathlib import Path
import library, integration, generated, mutations, bypass, count_check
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

def run(args, cwd=work, failure=False, logfile=None,stdin=None):
    cmd = [str(x) for x in args]
    summary=cmd
    if "--wasm-export" in cmd:
        # The list is derived from the generated suite in source order.
        summary=cmd[:cmd.index("--wasm-export")]+["<all exported test_cl_wc_* functions>"]
    if "-L" in cmd:
        summary=cmd[:cmd.index("-L")]+["<cargo artifact paths>"]
    commands.append(" ".join(summary).replace(str(root),".").replace(str(work),"$work").replace(laser,"laser"))
    proc = subprocess.run(cmd, cwd=cwd,input=stdin, stdout=subprocess.PIPE, stderr=subprocess.STDOUT if logfile else subprocess.PIPE, text=True)
    output = proc.stdout+(proc.stderr or "")
    if logfile: logfile.write_text(output)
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
        (work/"artifacts.jsonl").write_text(raw)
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
    log=run([laser,"test",path.name,"--pilot-fuel","200000000"],failure=failure)
    print(log[-400:],flush=True)
    passed,total=map(int,re.search(r'(\d+)/(\d+) passed',log).groups())
    assert total==tests.count("pub fn test_cl_wc_")+len(re.findall(r"^(?:pub )?fn test_\w+\(",source,re.M))>0
    assert (passed<total)==failure
    return total

def main():
    vectors=oracle/"vectors.tsv"
    visitors=oracle/"visitors.tsv"
    assert mode in ("bench","check","record","k","replay","extract")
    source=library.join(work)
    digest=lambda path: hashlib.sha256(path.read_bytes()).hexdigest()
    compiler=Path(shutil.which(laser))
    tool_hash=digest(compiler)
    checker=Path(shutil.which(env["LASER_LEAN_CHECK"]))
    lean_hash=digest(checker)
    base=root/"vendor/base"
    snapshot=root.parents[2]/"base/snapshot/006"
    if snapshot.exists():
        for path in base.rglob("*.lsrk"):
            assert path.read_bytes()==(snapshot/path.relative_to(base)).read_bytes(),path
    if mode in ("record","check"):
        tree=Path(env["RUST_TREE"]).resolve()
        print("Harvesting contract-lower and exact-engine-origin",flush=True)
        control=integration.cargo(run,tree,work,True)
        canonical=integration.canonical(work)
        if mode=="record":
            visitors.write_text(canonical)
        (work/"canonical.tsv").write_text(canonical)
        assert canonical==visitors.read_text(), "visitor oracle drift, see canonical.tsv"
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
    print(run(["node",oracle/"wasm.js",len(exports)//2]),flush=True)
    mutant=source.replace("opened or at==last","opened or at!=last")
    assert mutant!=source
    parity(mutant,tests,"mutant",True)
    refused=mutations.verify(source,extra,literal,work,run,laser)
    shutil.copyfile(oracle/"native.rs",work/"native.rs")
    (work/"aria").write_text((root/"roles.lsrk").read_text().split('"')[1])
    run(["rustc","--edition=2021","-Awarnings","-O","native.rs","-L.","-lstatic=content"])
    native=run(["./native"],stdin=visitors.read_text())
    assert native.strip()==f"{len(extra)} native calls matched"
    print(native,flush=True)
    probes=bypass.verify(run,work,oracle,extra)
    print(f"{len(refused)} visitor faults and {len(probes)} skipped calls rejected",flush=True)
    if mode not in ("check","record"): return
    random=generated.compare(run,tree,work,source,laser,oracle)
    scoped=count_check.compare(run,tree,work,oracle)
    print("Testing the K adapter",flush=True)
    integrated=integration.cargo(run,tree,work,False)
    fixtures=(oracle/"fixtures.rs").read_text().count("#[test]")
    assert control["origin"]==integrated["origin"]
    assert control["lower"]["passed"]==integrated["lower"]["passed"]+fixtures
    assert control["lower"]["ignored"]==integrated["lower"]["ignored"]
    assert digest(compiler)==tool_hash and digest(checker)==lean_hash, "tools changed during check"
    assert source==library.join(work), "input changed during check"
    evidence=dict(rust_pin=env["EXACT3_PIN"],compiler=env["K_PIN"],rustc=run(["rustc","--version"]).strip(),
        host=platform.platform(),source_sha256=hashlib.sha256(source.encode()).hexdigest(),
        compiler_sha256=tool_hash,checker_sha256=lean_hash,base_snapshot="006",vectors_sha256=digest(vectors),visitors_sha256=digest(visitors),
        harvest=control,added_fixtures=fixtures,
        rung1=dict(approved=approved,residual=sites-approved),
        rung2=dict(path_vectors=len(rows),visitor_vectors=len(extra),passed=total,wasm=len(exports)//2,
                   native=len(extra),path_fault_refused=True,visitor_faults_refused=refused,
                   bypasses_refused=probes,contrast=random,counts=scoped,
                   scope_traces=len((oracle/"scopes.tsv").read_text().splitlines()),scope_vectors_sha256=digest(oracle/"scopes.tsv")),
        rung3=integrated,commands=commands)
    (root/"evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")

if __name__=="__main__":
    main()
