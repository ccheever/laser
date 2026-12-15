def library(src, out, build, run, rust_tree):
    build(src,"native64",["--static-lib",out/"libscene.a","--emit-abi",out])
    lib=out/"libscene_k.rlib"
    run("rustc","--edition=2024","--crate-type=rlib","--crate-name=scene_k","-Copt-level=3",
        out/"scene.rs",f"-Lnative={out}","-lstatic=scene","-o",lib,cwd=rust_tree)
    return f"-Ldependency={out} --extern=scene_k={lib}"

def wasm_flags(out):
    import subprocess
    wasm=out/"wasm"
    wasm.mkdir(exist_ok=True)
    target="wasm32-unknown-unknown"
    subprocess.run(["clang","--target="+target,"-ffreestanding","-DLASER_FREESTANDING",
        "-ffp-contract=off","-std=c11","-O3","-c",out/"scene.c","-o",wasm/"scene.o"],check=True)
    subprocess.run(["llvm-ar","rcs",wasm/"libscene.a",wasm/"scene.o"],check=True)
    lib=wasm/"libscene_k.rlib"
    subprocess.run(["rustc","--edition=2024","--crate-type=rlib","--crate-name=scene_k",
        "--target",target,"-Copt-level=3",out/"scene.rs",f"-Lnative={wasm}","-lstatic=scene","-o",lib],check=True)
    return f"-Ldependency={wasm} --extern=scene_k={lib}"
