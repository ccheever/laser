"""Install four forwarding modules into a private copy. Keep all test bytes."""
from pathlib import Path
import ast, json, os, re, shutil, subprocess, sys

adapter = Path(__file__).resolve().parent
src = adapter.parent.parent
work = Path.cwd()
tree = Path(os.environ["RUST_TREE"]).resolve()
overlay = work / "exact3"
shutil.copytree(tree, overlay, symlinks=True, ignore=shutil.ignore_patterns(".git","target"))
lower = overlay / "contract/lower/src"

# Static Rust references require a const projection of K ROM. No function
# result, including the compiler identity, is precomputed by this step.
def rom(name):
    for path in ["style_table", "error"]:
        s=(src/"foundation"/(path+".lsrk")).read_text()
        match=re.search(r"^const "+name+r": Slice\[u8\]=(.*)$",s,re.M)
        if match:
            return ast.literal_eval(match[1])
    raise ValueError(name)

def string(data):
    return json.dumps(data.decode(),ensure_ascii=False)

def tables():
    s="/// Static vocabulary in K declaration order.\npub const STYLE_NAMES: &[(&str,&str,AttrTarget)] = &[\n"
    buf=rom("CL_STYLE_NAMES_STYLE_NAMES")
    while buf:
        n,p,tag,count=buf[:4]
        ids=buf[4:4+count]
        buf=buf[4+count:]
        name,origin=buf[:n],buf[n:n+p]
        buf=buf[n+p:]
        kind={0:"Styles(&["+", ".join(f"StyleId::ALL[{i}]" for i in ids)+"])",4:"Flex",5:"Shorthand"}[tag]
        s+=f"    ({string(name)}, {string(origin)}, AttrTarget::{kind}),\n"
    s+="];\n/// Static old and new spelling pairs.\npub const RENAMED_TOKENS: &[(&str,&str)] = &[\n"
    buf=rom("CL_STYLE_NAMES_RENAMED_TOKENS")
    while buf:
        a,b=buf[:2]
        s+=f"    ({string(buf[2:2+a])}, {string(buf[2+a:2+a+b])}),\n"
        buf=buf[2+a+b:]
    return s+"];\n"

for name,marker in [("identity",None),("error","#[cfg(test)]"),("warning_rank","#[cfg(test)]"),("style_names","#[test]")]:
    f=lower/(name+".rs")
    before=f.read_text()
    tests=before[before.index(marker):] if marker else ""
    contents="//! Contract lowering through the K library.\n"+(adapter/f.name).read_text()
    if name=="style_names":
        contents+=tables()
    elif name=="error":
        contents+='/// Operand width refusal.\npub const OPERAND_LIMIT: &str = '+string(rom("CL_OPERAND_LIMIT"))+';\n'
    f.write_text(contents+"\n"+tests)
    assert f.read_text().endswith(tests)

ffi=work/"libcl_ffi.rlib"
subprocess.run(["rustc","--edition=2024","--crate-type=rlib","--crate-name","cl_ffi",
                work/"abi/lower.rs","-O","-L",work,"-l","static=lower","-o",ffi],
               cwd=overlay,check=True)
flags=f"-L dependency={work} --extern cl_ffi={ffi}"
env=dict(os.environ,RUSTFLAGS=flags,RUSTDOCFLAGS=flags,RUST_TEST_THREADS="2")
def suite(name, args):
    cmd=["cargo","test","--offline","--locked","-p",*args]
    print(" ".join(cmd),flush=True)
    log=work/(name+".log")
    trace=work/(name+".trace")
    env["CL_LOOKUP_TRACE"]=str(trace)
    with log.open("w") as out:
        p=subprocess.run(cmd,cwd=overlay,env=env,stdout=out,stderr=subprocess.STDOUT)
    text=log.read_text()
    if p.returncode:
        print(text[-3600:],flush=True)
        return None
    results=re.findall(r"test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored", text)
    assert results and sum(int(a) for a,b,c in results)>0
    passed,failed,ignored=[sum(map(int,col)) for col in zip(*results)]
    print(name,passed,"passed,",ignored,"ignored",flush=True)
    reached=trace.read_text() if trace.exists() else None
    if name in ("dependent","integrated") and not reached:
        sys.exit(f"{name} did not reach K style lookup")
    return dict(command=" ".join(cmd),passed=passed,failed=failed,ignored=ignored,observed=reached)
checks={}
checks["lower"]=suite("integrated",["contract-lower"])
checks["dependent"]=suite("dependent",["exact-engine-origin"])
if checks["lower"]:
    checks["width"]=suite("width",["contract-lower","--test","operand_limits","--","--ignored","--test-threads=1"])
if checks["dependent"]:
    env["ORIGIN_MODEL_SEED"]="1245"
    checks["sessions"]=suite("sessions",["exact-engine-origin","--test","origin_model","--","--ignored","--test-threads=1"])
    if checks["sessions"]:
        checks["sessions"]["ORIGIN_MODEL_SEED"]=env["ORIGIN_MODEL_SEED"]
if not all(checks.values()):
    sys.exit(1)
(work/"integration.json").write_text(json.dumps(checks))
