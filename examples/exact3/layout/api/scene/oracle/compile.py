def library(src, out, build, run, rust_tree):
    build(src,"native64",["--static-lib",out/"libscene.a","--emit-abi",out])
    lib=out/"libscene_k.rlib"
    run("rustc","--edition=2024","--crate-type=rlib","--crate-name=scene_k","-Copt-level=3",
        out/"scene.rs",f"-Lnative={out}","-lstatic=scene","-o",lib,cwd=rust_tree)
    return f"-Ldependency={out} --extern=scene_k={lib}"
