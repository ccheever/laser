import os,re,shutil
from pathlib import Path


def fault(src, entry, answer):
    """Enable an early return only in the copied adapter under test."""
    start = src.index("{", src.index("fn "+entry+"(")) + 1
    hook = 'if std::env::var("LANE_SKIP_K").as_deref()==Ok("'+entry+'"){return '+answer+';}'
    return src[:start]+hook+src[start:]


def negative(cargo, report, name, *args, expected=None):
    env = dict(os.environ, LANE_SKIP_K=name)
    p = cargo(*args, env=env, check=False)
    failure = p.stdout+p.stderr
    if p.returncode:
        assert "panicked at" in failure and "could not compile" not in failure, failure[-1000:]
        reason = "assertion or unwrap failed"
    else:
        assert expected is not None and p.stdout != expected, "skipped K survived: "+name
        reason = "differs from stock trace"
    report.setdefault("skipped_k", {})[name] = reason

def integrate(cargo,workspace,tree,crate,dest,report):
    target=workspace/crate
    orig=tree/crate
    os.environ["PAINT_ORACLE"]=str(Path("oracle").resolve())
    os.environ["LANE_ABI"]=str(dest/"painted.rs")
    src=(orig/"src/lib.rs").read_text()
    try:
        prefix=src[:src.index("fn accessible(")].replace("#![forbid(unsafe_code)]","")
        code=prefix+Path("oracle/adapter/read.rs").read_text()
        for name,answer in [("read",'Err("skipped".into())'),("read_accessibility",'Err("skipped".into())'),
                            ("require_clips","Ok(())"),("display_text","String::new()"),("accessibility_text","String::new()")]:
            code=fault(code,name,answer)
        (target/"src/lib.rs").write_text(code)
        (target/"build.rs").write_text('fn main(){println!("cargo:rustc-link-search=native='+str(dest)+'");println!("cargo:rustc-link-lib=static=painted");println!("cargo:rerun-if-changed='+str(dest/'libpainted.a')+'");}')
        p=cargo("test","-p","exact-painted","--no-fail-fast",check=False)
        (dest/"integration.log").write_text(p.stdout+p.stderr)
        counts=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',p.stdout)
        report.update(zip(["passed","failed","ignored"],map(lambda col:sum(map(int,col)),zip(*counts))))
        report["dependent"]="None at this pin"
        if p.returncode:
            report["failure"]=p.stdout[p.stdout.find("---- display_lists_draw_exact2s_pixels"):]
            if "hidden@1x holds" not in p.stdout or report.get("failed")!=1:
                raise RuntimeError((p.stdout+p.stderr)[-2400:])
        print("Integrated",counts)
        for name in ["read","read_accessibility"]:
            negative(cargo, report, name, "test", "-p", "exact-painted", "--test", "changes")
        args=("run","-q","-p","exact-painted","--example","lane_painted")
        trace=cargo(*args).stdout
        frozen=Path("oracle/vectors.txt").read_text()
        assert trace and frozen.endswith(trace), "overlay text differs from Rust"
        for name in ["require_clips","accessibility_text","display_text"]:
            negative(cargo, report, name, *args, expected=trace)
    finally:
        shutil.copyfile(orig/"src/lib.rs",target/"src/lib.rs")
        (target/"build.rs").unlink(missing_ok=True)
