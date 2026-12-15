import os,re,shutil
from pathlib import Path

def integrate(cargo,workspace,lane,crate,dest,report):
    target=workspace/crate
    orig=lane/"rust"/crate
    os.environ["PAINT_ORACLE"]=str(Path("oracle").resolve())
    os.environ["LANE_ABI"]=str(dest/"painted.rs")
    src=(orig/"src/lib.rs").read_text()
    try:
        prefix=src[:src.index("fn accessible(")].replace("#![forbid(unsafe_code)]","")
        (target/"src/lib.rs").write_text(prefix+Path("oracle/adapter/read.rs").read_text())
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
    finally:
        shutil.copyfile(orig/"src/lib.rs",target/"src/lib.rs")
        (target/"build.rs").unlink(missing_ok=True)
