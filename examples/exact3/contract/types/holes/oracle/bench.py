import shutil

def measure(ctx,tree,oracle):
    w=ctx.work
    ctx.build_reference()
    linked=[arg for c in ctx.REFERENCE[1:] for arg in ("--extern",ctx.external(c.replace("-","_")))]
    args=["-Ldependency="+str(w),*linked[:2],"--extern",ctx.external("contract_types")]
    for name,folder in [("original",ctx.src),("adapted",tree/"contract/types/src")]:
        target=w/name
        shutil.copytree(folder,target)
        with (target/"holes.rs").open("a") as f:
            f.write("""
/// Construct a fixed scope before timing the candidate pass.
pub fn sample_scope()->impl Fn()->(Vec<(String,String)>,Vec<String>){
    let mut scope=Scope::default();
    for depth in 0..5{
        let mut rows=vec![];
        for i in 0..16{
            let key=if i<6{format!("dup{i}")}else{format!("v{depth}_{i}")};
            let ty=match i%3{0=>Ty::Bool,1=>Ty::Number,_=>Ty::String};
            rows.push((key,Ref::Local(i),ty))
        }
        scope.push(rows);
    }
    move ||collect_scope_and_candidates(std::hint::black_box(&scope),&Expected::Ty(Ty::Number))
}
""")
        with (target/"lib.rs").open("a") as f:f.write("\n#[doc(hidden)]pub use holes::sample_scope;\n")
        lib=w/("lib"+name+".rlib")
        extra=[] if name=="original" else ["--extern",f"holes_ffi={w}/libholes_ffi.rlib"]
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
        for mode in ["format","parse","scope","checker-holes"]:
            out=ctx.run("./measure",mode)
            if trace:print(out,end="")
            else:ctx.summarize(mode,out,64 if mode.startswith("checker") else 256)
