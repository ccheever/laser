"""Exercise adapter patterns through the actual Rust API, then suppress each K export."""
from pathlib import Path
import os,re,shutil,subprocess

def compare(ctx,oracle,tree):
    work=ctx.work
    stage=ctx.step("bypass")
    src=work/"adapted"
    shutil.copytree(tree/"contract/types/src",src)
    ffi=(work/"abi/patterns.rs").read_text()
    names=[]
    def guard(m):
        name=m[1]
        names.append(name)
        return m[0]+f'\nif std::env::var("CT_SUPPRESS").as_deref()==Ok("{name}") {{return Ok(0);}}\n'
    faulted=re.sub(r"(?m)^pub fn (ct_patterns_\w+)\(.*\) -> Result<u(?:32|64), LaserError> \{",guard,ffi)
    assert names and names==re.findall(r"(?m)^pub fn (ct_patterns_\w+)\(",ffi)
    (work/"probe.rs").write_text(faulted)
    library=work/"libprobe.rlib"
    ctx.run("rustc","--edition=2021","--crate-type=rlib","--crate-name","patterns_ffi","-O",work/"probe.rs",
            "-Lnative="+str(work),"-lstatic=patterns","-o",library,cwd=ctx.rust)
    args=[x for lib in ctx.REFERENCE[1:] for x in ("--extern",ctx.external(lib.replace("-","_")))]
    for folder,name in [(work/"reference","before"),(src,"after")]:
        for path in oracle.glob("*.rs"):shutil.copy(path,folder)
        if name=="before":shutil.copy(ctx.src/"persist.rs",folder)
        if name=="before":shutil.copy(ctx.src/"properties.rs",folder)
        if name=="before":shutil.copy(ctx.src/"match_arms.rs",folder)
        if name=="before":shutil.copy(ctx.src/"injects.rs",folder)
        path=folder/"lib.rs"
        code=path.read_text().removesuffix("\nmod harvest;\nfn main(){harvest::run();}\n")
        path.write_text(code+"\nmod harvest;\n\nfn main(){harvest::run();}\n")
        flags=[] if name=="before" else ["--extern",f"patterns_ffi={library}"]
        ctx.run("rustc","--edition=2021","-O","-Clto=thin","-Cpanic=abort",path,*ctx.dependencies(),*args,*flags,"-o",work/name,cwd=ctx.rust)
    before=ctx.run("./before")
    after=ctx.run("./after")
    if before!=after:
        import difflib
        changes=list(difflib.unified_diff(before.splitlines(),after.splitlines(),n=0))
        (work/"comparison.diff").write_text("\n".join(changes))
        raise AssertionError(changes[:7])
    stage["observations"]=len(after.splitlines())
    stage["mismatches"]=[]
    for name in names:
        stage["commands"].append(f"CT_SUPPRESS={name} ./after")
        result=subprocess.run(["./after"],cwd=work,env=dict(os.environ,CT_SUPPRESS=name),
                              text=True,capture_output=True,timeout=10)
        assert result.returncode or result.stdout!=before,("adapter skip survived",name)
        stage["mismatches"].append({"export":name,"exit":result.returncode})
    print("Detected",len(names),"suppressed exports in",stage["observations"],"observations")
