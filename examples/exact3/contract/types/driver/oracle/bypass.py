"""Exercise adapter driver through the actual Rust API, then suppress each K export."""
from pathlib import Path
import os,re,shutil,subprocess
import method_controls

def compare(ctx,oracle,tree):
    work=ctx.work
    stage=ctx.step("bypass")
    src=work/"adapted"
    shutil.copytree(tree/"contract/types/src",src)
    methods=method_controls.install(src,ctx.src)
    stage["sources"]={p.name:ctx.sha(p) for p in [oracle/"bypass.py",oracle/"method_controls.py",
        oracle/"harvest.rs",oracle/"frame_index.rs",oracle/"adapter/dr_scope.rs",ctx.src/"lib.rs"]}
    ffi=(work/"abi/driver.rs").read_text()
    names=[]
    def guard(m):
        name=m[1]
        names.append(name)
        trace=f'\nif std::env::var_os("CT_DRIVER_TRACE").is_some() {{eprintln!("{name} {{}}",p[0]);}}\n'
        return m[0]+trace+f'if std::env::var("CT_SUPPRESS").as_deref()==Ok("{name}") {{return Ok(0);}}\n'
    faulted=re.sub(r"(?m)^pub fn (ct_driver_\w+)\(.*\) -> Result<u(?:32|64), LaserError> \{",guard,ffi)
    assert names and names==re.findall(r"(?m)^pub fn (ct_driver_\w+)\(",ffi)
    (work/"probe.rs").write_text(faulted)
    library=work/"libprobe.rlib"
    ctx.run("rustc","--edition=2021","--crate-type=rlib","--crate-name","driver_ffi","-O",work/"probe.rs",
            "-Lnative="+str(work),"-lstatic=driver","-o",library,cwd=ctx.rust)
    args=[x for lib in ctx.REFERENCE[1:] for x in ("--extern",ctx.external(lib.replace("-","_")))]
    for folder,name in [(work/"reference","before"),(src,"after")]:
        for path in oracle.glob("*.rs"):shutil.copy(path,folder)
        path=folder/"lib.rs"
        code=path.read_text().removesuffix("\nmod harvest;\nfn main(){harvest::run();}\n")
        path.write_text(code+"""
mod harvest;
mod frame_index;
fn main() {
    match std::env::args().nth(1) {
        Some(at) => frame_index::run(at.parse().unwrap()),
        None => harvest::run(),
    }
}
""")
        flags=[] if name=="before" else ["--extern",f"driver_ffi={library}"]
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
    method_controls.compare(work,methods,before,stage)
    frame_indices(work,stage)


def frame_indices(work,stage):
    import sys
    cases = [0, 1, 2**32 - 1]
    if sys.maxsize > 2**32:
        cases.extend([2**32, 2**32 + 1, sys.maxsize * 2 + 1])
    stage["frame_indices"] = []
    for at in cases:
        answers = []
        for program in ("before", "after"):
            stage["commands"].append(f"./{program} {at}")
            p = subprocess.run([f"./{program}", str(at)], cwd=work, text=True,
                               capture_output=True, timeout=30)
            answers.append((p.returncode, p.stdout.strip(), p.stderr.strip()))
        code, output, error = answers[0]
        if at:
            assert code == 86 and not output and "index out of bounds" in error, answers
        else:
            assert code == 0 and "Slot(7)" in output and not error, answers
        assert answers[0] == answers[1], (at, answers)
        stage["frame_indices"].append(dict(at=str(at), exit=code, result=error or output))
    print("Matched", len(cases), "frame index outcomes")
