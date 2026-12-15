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
/// Exercise strict string arms including their coverage mutations.
pub fn measure_arm(p:&contract_syntax::ast::vnext::MatchPattern,s:&Shapes,at:contract_syntax::Span)->Result<(),TypeError>{
 let k=match_arms::MatchKind::String;
 match_arms::check_arm_pattern(&k,p,at,s,&mut Default::default(),&mut false).map(|_|())
}
/// Exercise repeated uses under one root provider.
pub fn measure_providers(f:&contract_syntax::File,t:&Types,s:&Scope)->Result<(),TypeError>{
 let root=&f.components[0];injects::check_injects(&root.view,&root.provides,s,t,f,&Default::default())
}
""")
        lib=w/("lib"+name+".rlib")
        extra=[] if name=="original" else ["--extern",f"patterns_ffi={w}/libpatterns_ffi.rlib"]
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
        for mode in ["match","reject","provide","checker-patterns"]:
            out=ctx.run("./measure",mode)
            if trace:print(out,end="")
            else:ctx.summarize(mode,out,64 if mode.startswith("checker") else 256)
