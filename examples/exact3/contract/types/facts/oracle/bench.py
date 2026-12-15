import shutil

def measure(ctx,tree,oracle):
    w=ctx.work
    ctx.build_reference()
    linked=[arg for c in ctx.REFERENCE[1:] for arg in ("--extern",ctx.external(c.replace("-","_")))]
    args=["-Ldependency="+str(w),*linked[:2],"--extern",ctx.external("contract_types")]
    for name,folder in [("original",ctx.src),("adapted",tree/"contract/types/src")]:
        target=w/name
        shutil.copytree(folder,target)
        with (target/"lib.rs").open("a") as f:
            f.write("""
/// Reuse the checked AST and the complete declaration indices.
pub fn measure_facts(file:&contract_syntax::File,checked:&Checked<'_>)->Vec<TypeError>{
 let mut sink=Sink::default();
 let vn=file.names.vnext().unwrap();
 assert!(!vn.refinements.is_empty());
 refinements::check(file,&checked.types,&checked.expanded,&vn.refinements,&mut sink);
 sink.errors
}
""")
        lib=w/("lib"+name+".rlib")
        extra=[] if name=="original" else ["--extern",f"facts_ffi={w}/libfacts_ffi.rlib"]
        ctx.run("rustc","--edition=2021","--crate-type=rlib","--crate-name",name,
            "-O","-Ccodegen-units=1","-Cpanic=abort","-Cembed-bitcode=yes","-Cdebug-assertions=no",
            target/"lib.rs",*ctx.dependencies(),*linked,*extra,"-o",lib,cwd=ctx.rust)
        args.extend(["--extern",f"{name}={lib}"])
    shutil.copy(oracle/"bench.rs",w)
    shutil.copy(ctx.root/"oracle/meter.rs",w)
    print("Compiler",ctx.pin,ctx.run("rustc","--version",cwd=ctx.rust).strip())
    for trace in (False,True):
        ctx.run("rustc","--edition=2021","-O","-Clto=thin","-Cpanic=abort",w/"bench.rs",
            *ctx.dependencies(),*args,*(["--cfg","trace"] if trace else []),"-o",w/"measure",cwd=ctx.rust)
        for mode in ["proved","refused","checker-facts"]:
            out=ctx.run("./measure",mode)
            if trace:print(out,end="")
            else:ctx.summarize(mode,out,64 if mode.startswith("checker") else 256)
