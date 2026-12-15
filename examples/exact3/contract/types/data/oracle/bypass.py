"""Exercise adapter calls through the actual Rust API, then suppress each K export."""
from pathlib import Path
import os,re,shutil,subprocess

def compare(ctx,oracle,tree):
    work=ctx.work
    stage=ctx.step("bypass")
    src=work/"adapted"
    shutil.copytree(tree/"contract/types/src",src)
    ffi=(work/"abi/data.rs").read_text()
    names=[]
    def guard(m):
        name=m[1]
        names.append(name)
        return m[0]+f'\nif std::env::var("CT_SUPPRESS").as_deref()==Ok("{name}") {{return Ok(0);}}\n'
    faulted=re.sub(r"(?m)^pub fn (ct_data_\w+)\(.*\) -> Result<u(?:32|64), LaserError> \{",guard,ffi)
    assert names and names==re.findall(r"(?m)^pub fn (ct_data_\w+)\(",ffi)
    (work/"probe.rs").write_text(faulted)
    library=work/"libprobe.rlib"
    ctx.run("rustc","--edition=2021","--crate-type=rlib","--crate-name","data_ffi","-O",work/"probe.rs",
            "-Lnative="+str(work),"-lstatic=data","-o",library,cwd=ctx.rust)
    args=[x for lib in ctx.REFERENCE[1:] for x in ("--extern",ctx.external(lib.replace("-","_")))]
    for folder,name in [(work/"reference","before"),(src,"after")]:
        for path in oracle.glob("*.rs"):shutil.copy(path,folder)
        p=folder/"static_data.rs"
        if name=="after":
            with p.open("a") as f:f.write('\n#[path="json_cases.rs"] pub(crate) mod json_cases;\n#[path="eval_cases.rs"] pub(crate) mod eval_cases;\n#[path="decl_cases.rs"] pub(crate) mod decl_cases;\n')
            (folder/"json_cases.rs").write_text('pub fn answer(text:&str,path:&str)->(u32,Vec<u8>){crate::dt::ask(crate::dt::k::ct_data_json,&[],text.as_bytes(),path,"",&[])}\n')
            with (folder/"lib.rs").open("a") as f:f.write("\nmod harvest;\nfn main(){harvest::run();}\n")
        path=folder/"lib.rs"
        flags=[] if name=="before" else ["--cfg","ct_adapted","--extern",f"data_ffi={library}"]
        ctx.run("rustc","--edition=2021","-O","-Clto=thin","-Cpanic=abort",path,*ctx.dependencies(),*args,*flags,"-o",work/name,cwd=ctx.rust)
    os.environ["CT_OBSERVE"]="1"
    before=ctx.run("./before")
    after=ctx.run("./after")
    if before!=after:
        import difflib
        changes=list(difflib.unified_diff(before.splitlines(),after.splitlines(),n=0))
        (work/"comparison.diff").write_text("\n".join(changes))
        raise AssertionError(changes[:7])
    stage["observations"]=len(after.splitlines())
    stage["mismatches"]=[]
    os.environ["CT_APP_ONLY"]="1"
    apps=ctx.run("./before")
    assert apps and apps==ctx.run("./after")
    stage["applications"]=len(apps.splitlines())
    for name in names:
        stage["commands"].append(f"CT_SUPPRESS={name} ./after")
        result=subprocess.run(["./after"],cwd=work,env=dict(os.environ,CT_SUPPRESS=name),
                              text=True,capture_output=True,timeout=30)
        assert result.returncode or result.stdout!=apps,("adapter skip survived",name)
        stage["mismatches"].append({"export":name,"exit":result.returncode})
    print("Detected",len(names),"suppressed exports in",stage["observations"],"observations")
