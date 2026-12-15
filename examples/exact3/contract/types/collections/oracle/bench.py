import shutil

def measure(ctx,tree,oracle):
    w=ctx.work
    ctx.build_reference()
    linked=[arg for c in ctx.REFERENCE[1:] for arg in ("--extern",ctx.external(c.replace("-","_")))]
    lib=w/"libadapted_types.rlib"
    ctx.run("rustc","--edition=2021","--crate-type=rlib","--crate-name","adapted_types",
        "-O","-Ccodegen-units=1","-Cpanic=abort","-Cembed-bitcode=yes","-Cdebug-assertions=no",
        tree/"contract/types/src/lib.rs",*ctx.dependencies(),*linked,
        "--extern",f"collections_ffi={w}/libcollections_ffi.rlib","-o",lib,cwd=ctx.rust)
    args=["-Ldependency="+str(w),"--extern",f"adapted_types={lib}",*linked[:2]]
    shutil.copy(oracle/"bench.rs",w)
    shutil.copy(ctx.root/"oracle/meter.rs",w)
    print("Compiler",ctx.pin,ctx.run("rustc","--version",cwd=ctx.rust).strip())
    for name,count in [("bench",4096),("checker",64)]:
        for trace in (False,True):
            src=w/"bench.rs" if name=="bench" else ctx.root/"oracle/checker.rs"
            ctx.run("rustc","--edition=2021","-O","-Clto=thin","-Cpanic=abort",src,
                    *ctx.dependencies(),"--extern",ctx.external("contract_types"),*args,
                    *(["--cfg","trace"] if trace else []),"-o",w/name,cwd=ctx.rust)
            out=ctx.run("./"+name)
            if trace:print(out,end="")
            else:ctx.summarize("collection-count" if name=="bench" else "checker-actions-32",out,count)
            if name=="bench":
                for mode,size in [("origin-add",4096),("checker-collections",64)]:
                    out=ctx.run("./bench",mode)
                    if trace:print(out,end="")
                    else:ctx.summarize(mode,out,size)
