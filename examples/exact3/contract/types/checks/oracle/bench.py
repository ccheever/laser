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
            f.write('\n/// Measure the private command checker.\npub fn measure_command(args:&[contract_syntax::Expr],scope:&Scope,s:&Shapes,at:contract_syntax::Span)->Result<(),TypeError>{checks::check_command("sendMIDI",args,scope,s,"App",at)}\n')
        lib=w/("lib"+name+".rlib")
        extra=[] if name=="original" else ["--extern",f"checks_ffi={w}/libchecks_ffi.rlib"]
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
        for mode in ["midi","reject","checker-commands"]:
            out=ctx.run("./measure",mode)
            if trace:print(out,end="")
            else:ctx.summarize(mode,out,64 if mode.startswith("checker") else 256)
