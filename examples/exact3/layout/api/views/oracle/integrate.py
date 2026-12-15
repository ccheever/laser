from common import *
import shutil

def prepare():
    # The flex Wasm test starts Cargo in the package directory. A symlink
    # here would send that nested invocation back to the stock workspace.
    work=OUT/"linked"
    for part in ["","layout"]:
        here=work/part
        here.mkdir(exist_ok=True,parents=True)
        for src in (RUST/part).iterdir():
            if src.name in (["api","flex"] if part else ["layout","target","Cargo.lock"]):continue
            dst=here/src.name
            if not dst.is_symlink():dst.symlink_to(src,target_is_directory=src.is_dir())
    shutil.copyfile(RUST/"Cargo.lock",work/"Cargo.lock")
    for package in ["api","flex"]:
        shutil.copytree(RUST/"layout"/package,work/"layout"/package,dirs_exist_ok=True)
    src=work/"layout/api/src"
    for file in ("wire.rs","scroll.rs","project.rs"):
        shutil.copyfile(HERE/"oracle/adapter"/file,src/file)
    with (src/"lib.rs").open("a") as f:
        f.write("\nmod wire; mod project;\n")
    with (src/"ratio.rs").open("a") as f:
        f.write("\nimpl AspectRatio {pub(crate) fn view_bits(self)->[u32;2]{[self.width.to_bits(),self.height.to_bits()]}}\n")
    for kind in ["paint","sticky"]:
        path=src/(kind+".rs")
        original=path.read_text()
        text=original
        if kind=="paint":
            text=text[:text.index("enum Entry")].replace("use crate::no_std_collections::HashMap;","")+text[text.index("impl<T: LayoutTree>"):]
            body='''finished!(self, "paint_order", "batch of writes", "layout");
            crate::project::project(self, read, paint, false, Default::default(), Default::default()).map(crate::project::boxes)'''
        else:
            text=text[:text.index("#[derive(Clone, Copy)]\nstruct Context")]+text[text.index("impl<T: LayoutTree>"):]
            text=text.replace("const ZERO: U = U::ZERO;","")
            text=workspace.method(text,"offset",body="crate::project::offset(self,scroll)")
            body='''finished!(self, "sticky_constraints", "batch of writes", "layout");
            crate::project::project(self,read,|_|unreachable!(),true,viewport,root_origin).map(crate::project::constraints)'''
        text=workspace.method(text,"project_"+kind,body=body)
        assert original.split("#[cfg(test)]")[-1]==text.split("#[cfg(test)]")[-1]
        path.write_text(text.replace("mut read: impl","read: impl").replace("mut paint: impl","paint: impl"))
    for folder in ["tests","examples"]:
        for ref in (RUST/"layout/api"/folder).rglob("*.rs"):
            assert (work/ref.relative_to(RUST)).read_bytes()==ref.read_bytes()
    wasm=OUT/"wasm"
    wasm.mkdir(exist_ok=True)
    target="wasm32-unknown-unknown"
    run("clang","--target="+target,"-ffreestanding","-DLASER_FREESTANDING","-ffp-contract=off",
        "-std=c11","-O3","-c",OUT/"views.c","-o",wasm/"views.o")
    run("llvm-ar","rcs",wasm/"libviews.a",wasm/"views.o")
    def binding(folder,*args):
        path=folder/"libviews_k.rlib"
        run("rustc","--edition=2021","--crate-type=rlib","--crate-name=views_k","-Copt-level=3",
            *args,OUT/"views.rs",f"-Lnative={folder}","-lstatic=views","-o",path,cwd=RUST)
        return f"-Ldependency={folder} --extern=views_k={path}"
    host=run("rustc","-vV",cwd=RUST,capture=True).split("host: ")[1].splitlines()[0]
    native=binding(OUT)
    env={"CARGO_TARGET_DIR":str(OUT/"target-linked"),"RUSTDOCFLAGS":native,
        "CARGO_TARGET_"+host.upper().replace("-","_")+"_RUSTFLAGS":native,
        "CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS":binding(wasm,"--target",target)}
    return work,env
