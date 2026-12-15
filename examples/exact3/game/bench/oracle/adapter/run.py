"""Use a scratch checkout and change only the explicitly listed production bodies."""
import shutil
workspace=out/"integrated"
assert (root/"game/Cargo.lock").exists() and root not in workspace.parents
shutil.copytree(root, workspace, symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
src=workspace/"game"/crate/"src"
def replace_body(file, signature, body):
    path=src/(file+".rs")
    s=path.read_text()
    assert s.count(signature)==1,signature
    start=s.index("{",s.index(signature))+1
    level=1
    for i in range(start,len(s)):
        level+=(s[i]=="{")-(s[i]=="}")
        if not level: break
    assert level==0
    path.write_text(s[:start]+"\n"+body+"\n"+s[i:])
with (src/"lib.rs").open("a") as f:
    f.write('''
#[allow(dead_code, unused_imports, non_snake_case, unsafe_code)]
mod laser_lane {
    #[link(name = "'''+prefix+'''", kind = "static")]
    extern "C" {}
    include!(env!("LANE_ABI"));
}
''')
exec((here/"oracle/adapter/bodies.py").read_text())
os.environ["CARGO_TARGET_DIR"]=str(out/"adapter-target")
os.environ["RUSTFLAGS"]="-Lnative="+str(out)
evidence["adapter"]={}
evidence["adapter_code"]=0
for name in [package,*dependents]:
    result=run("cargo","test","--locked","--offline","-p",name,cwd=workspace/"game",allow=True)
    record=results(result.stdout) if "test result:" in result.stdout else {}
    if result.returncode:
        evidence["adapter_code"]=result.returncode
        record["output"]="\n".join(re.findall(r"(?m)^.*(?:FAILED|error:|panicked at|failures:).*$",result.stdout)) or result.stdout[-1800:]
    if "output" in record:
        record["output"]=re.sub(r"\(\d{6,}\) panicked","(thread) panicked",record["output"])
    evidence["adapter"][name]=record
    print(name,record,flush=True)
exec((here/"oracle/adapter/bypass.py").read_text())
