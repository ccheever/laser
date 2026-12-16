"""Link the joined K build once and exercise installed groups together."""
import os,re,shutil,subprocess,runpy
from pathlib import Path
from integrate import overlay,baseline,outcomes

GROUPS=("algebra","events","routes","collections","data","checks","calls","patterns","components","facts","holes","driver")

def extern(library):
    return [item for owner in ("ct",*GROUPS)
            for item in ("--extern",f"{owner}_ffi={library}")]

def make(ctx,faults=False):
    work=ctx.work
    input=(work/"combined/ct.rs").read_text()
    modules=["frame","frames",*ctx.EXTRA]
    names=[]
    if faults:
        # Only runtime calls present in the actual adapters are candidates.
        referenced=set()
        for p in (ctx.root/"oracle/adapter").glob("*.rs"):
            if p.name!="constants.rs":
                referenced.update(re.findall(r"::(ct_\w+)\b",p.read_text()))
        referenced.update(("ct_source_begin","ct_source_reply","ct_source_error",
                           "ct_expr_type","ct_expr_text","ct_resolve_name","ct_resolve_member","ct_resolve_text",
                           "ct_decl_next","ct_decl_name","ct_decl_text",
                           "ct_value_string","ct_value_walk","ct_value_fit","ct_value_error",
                           "ct_operand_context","ct_operand_rule","ct_operand_error",
                           "ct_checker_begin","ct_checker_next","ct_publish_begin","ct_publish_type","ct_component_begin",
                           "ct_component_scope","ct_component_find"))
        if getattr(ctx,"providers",False):
            import providers
            referenced.update(providers.BINDINGS)
            referenced.update(("ct_route_input_id","ct_route_input_param"))
        def early(m):
            name=m[1]
            if name not in referenced:return m[0]
            names.append(name)
            return m[0]+f'\nif std::env::var("CT_SUPPRESS").as_deref()==Ok("{name}") {{return Ok(Default::default());}}\n'
        input=re.sub(r"(?m)^pub fn (ct_\w+)\(.*\) -> Result<\w+, LaserError> \{",early,input)
        assert set(names)==referenced,(set(names)-referenced,referenced-set(names))
        # Let K run, then return a valid but wrong one-row type. This
        # catches callers that invoke the decoder and ignore its output.
        for key in ("surface_types","frame_binding"):
            i=input.index("    Ok(out_ret)",input.index(f"pub fn ct_{key}("))
            label="replace_surface_row" if key=="surface_types" else "replace_frame_row"
            input=input[:i]+(f'    if out_ret==4 && std::env::var("CT_SUPPRESS").as_deref()==Ok("{label}") '
                             '{ rows[0]=if rows[0]==6 {5} else {6}; }\n')+input[i:]
            names.append(label)
        i=input.index("    Ok(out_ret)",input.index("pub fn ct_component_scope("))
        input=input[:i]+('    if out_ret==1 && !bindings.is_empty() && std::env::var("CT_SUPPRESS").as_deref()==Ok("replace_scope_row") '
                         '{ bindings[1]=if bindings[1]==0 {1} else {0}; }\n')+input[i:]
        names.append("replace_scope_row")
        i=input.index("    Ok(out_ret)",input.index("pub fn ct_checker_next("))
        input=input[:i]+('    if out_ret==17 && std::env::var("CT_SUPPRESS").as_deref()==Ok("skip_root_check") '
                         '{ state[0]=25; return Ok(25); }\n')+input[i:]
        names.append("skip_root_check")
        i=input.index("    Ok(out_ret)",input.index("pub fn ct_operand_rule("))
        input=input[:i]+('    if out_ret==3 && std::env::var("CT_SUPPRESS").as_deref()==Ok("replace_operand_type") '
                         '{ return Ok(5); }\n')+input[i:]
        names.append("replace_operand_type")
    for m in modules:
        input+=f'\npub mod {m} {{ pub use crate::ffi; }}\n'
    lib=work/("libfaults.rlib" if faults else "libct_ffi.rlib")
    (work/"facade.rs").write_text(input)
    ctx.run("rustc","--edition=2021","--crate-name","ct_ffi","--crate-type=rlib","-O",work/"facade.rs",
            "-Lnative="+str(work),"-lstatic=joined","-o",lib,cwd=ctx.rust)
    return lib,names

def stage(ctx):
    lib,_=make(ctx)
    tree=overlay(ctx.run,ctx.rust,ctx.root,ctx.work,"combined-integration")
    for name in GROUPS:
        group=ctx.root/name
        installer=runpy.run_path(str(group/"oracle/install.py"))
        installer["install"](tree/"contract/types/src",group,ctx.src)
    component=tree/"contract/types/src/component.rs"
    edit="Arc::make_mut(&mut self.frames[0]).names[index].2 = t"
    assert component.read_text().count(edit)==1
    component.write_text(component.read_text().replace(edit,"Arc::make_mut(&mut self.frames[0]).retype(index,t)"))
    install_scope(ctx,component.parent)
    install_checker(ctx,component.parent)
    if getattr(ctx,"providers",False):
        import providers
        providers.install(ctx,component.parent)
    return tree,lib

def install_checker(ctx,src):
    lib=src/"lib.rs"
    code=lib.read_text()
    start=code.index("/// Record one use of data source")
    end=code.index("/// A checked component file",start)
    assert code[start:end].count("fn record_source(")==1
    code=code[:start]+'include!("ct_source_services.rs");\n\n'+code[end:]
    shutil.copy(ctx.root/"oracle/source_services.rs",src/"ct_source_services.rs")
    start=code.index("    /// An ordinary string,")
    end=code.index("    /// The most specific type",start)
    assert code[start:end].count("pub fn ")==2
    code=code[:start]+code[end:]
    start=code.index("/// A source's argument.")
    end=code.index("/// Infer an expression's type",start)
    assert "fn fits(" in code[start:end] and "fn ascribe(" in code[start:end]
    code=code[:start]+'include!("ct_value_services.rs");\n\n'+code[end:]
    shutil.copy(ctx.root/"oracle/value_services.rs",src/"ct_value_services.rs")
    start=code.index("/// Check shared shapes and functions,")
    end=code.index("/// Check a file: shared declarations,",start)
    assert code[start:end].count("pub fn ")==1
    code=code[:start]+'include!("ct_declaration_services.rs");\n\n'+code[end:]
    shutil.copy(ctx.root/"oracle/declaration_services.rs",src/"ct_declaration_services.rs")
    start=code.index("fn check_with_sites(")
    end=code.index("#[cfg(test)]\nmod scope_tests;",start)
    code=code[:start]+'include!("ct_checker_services.rs");\n\n'+code[end:]
    for flags,mode,n in [("false, true, true","0, false",1),("mapped, true, true","0, mapped",2),
                         ("mapped, true, false","1, mapped",1),("true, false, false","2, true",1)]:
        old=f"check_with_sites(file, ({flags}),"
        assert code.count(old)==n,flags
        code=code.replace(old,f"check_with_sites(file, ({mode}),")
    start=code.index("        Expr::Unary(op, inner, span) => {",code.index("fn infer_unbounded("))
    end=code.index("        Expr::Ternary(..) | Expr::Match { .. } => {",start)
    assert "BinOp::Eq | BinOp::Ne" in code[start:end]
    code=code[:start]+"        Expr::Unary(..) | Expr::Binary(..) => infer_operator(e,scope,shapes)?,\n"+code[end:]
    start=code.index("        Expr::Number(..) => Ty::Number,",code.index("fn infer_unbounded("))
    end=code.index("        Expr::Call(name, args, span) =>",start)
    code=code[:start]+code[end:]
    start=code.index("        Expr::Arrow { span, .. } =>",code.index("fn infer_unbounded("))
    end=code.index("    })\n}",start)
    code=code[:start]+"        _ => return infer_atom(e,scope,shapes),\n"+code[end:]
    # Both the normal and memoizing paths use the same subject checks.
    start=code.index("pub fn infer_recording_ternaries(")
    end=code.index("/// Two arm types where one was needed.",start)
    arms=code[start:end]
    for old,new in [
        ("if tc != Ty::Bool {","if expression_type(14,ag::tag(&tc),false)!=5 {"),
        ('format!("a condition must be a bool, given `{tc}`")','expression_text(36,&tc.to_string(),"")'),
        ("let Ty::Option(inner) = ts else {","if expression_type(15,ag::tag(&ts),false)!=14 {"),
        ('format!("`match` needs an option, given `{ts}`")','expression_text(37,&ts.to_string(),"")'),
        ("let mut inner_scope = scope.clone();","let Ty::Option(inner)=ts else{unreachable!()}; let mut inner_scope = scope.clone();"),
    ]:
        assert arms.count(old)==2,old
        arms=arms.replace(old,new)
    code=code[:start]+arms+code[end:]
    start=code.index("    let what = match e {",code.index("pub(crate) fn disagree("))
    end=code.index("        span: e.span(),",start)
    code=code[:start]+"""    let code = if matches!(e,Expr::Match{..}) {39} else {38};
    TypeError {
        id: "type-branches",
        message: expression_text(code,&ta.to_string(),&tb.to_string()),
"""+code[end:]
    code+='\ninclude!("ct_expression_services.rs");\n'
    shutil.copy(ctx.root/"oracle/expression_services.rs",src/"ct_expression_services.rs")
    lib.write_text(code+'\ninclude!("ct_operand_services.rs");\n')
    shutil.copy(ctx.root/"oracle/operand_services.rs",src/"ct_operand_services.rs")
    shutil.copy(ctx.root/"oracle/checker_services.rs",src/"ct_checker_services.rs")

def install_scope(ctx,src):
    # The actual checker, lower and analyzer must read K component rows.
    # Stage the same projection as the standalone publication fixture.
    folder=src/"scope_publication"
    folder.mkdir()
    shutil.copy(ctx.root/"oracle/component_scope.rs",folder/"mod.rs")
    for name in ("bridge.rs","scopes.rs","views.rs"):
        code=(ctx.root/"oracle/producer"/name).read_text()
        (folder/name).write_text(code.replace("use contract_types::","use crate::"))
    lib=src/"lib.rs"
    code=lib.read_text()
    start=code.index("impl Types {\n    /// The component's declaration scope")
    end=code.index("/// A source's argument.",start)
    assert code[start:end].count("pub fn ")==1
    lib.write_text(code[:start]+"#[allow(dead_code)]\nmod scope_publication;\n\n"+code[end:])

def compare(ctx,tree,info):
    work=ctx.work
    lib,names=make(ctx,True)
    flags=[a for x in ctx.REFERENCE[1:] for a in ("--extern",ctx.external(x.replace("-","_")))]
    for name,src in [("stock",ctx.src),("candidate",tree/"contract/types/src")]:
        target=work/name
        shutil.copytree(src,target)
        shutil.copy(ctx.root/"oracle/exercise.rs",target)
        shutil.copy(ctx.root/"oracle/refinement_inputs.rs",target)
        with (target/"lib.rs").open("a") as f:f.write("\nmod exercise;\nfn main(){if let Some(path)=std::env::args_os().nth(1){exercise::refinement_examples(path.as_ref())}else{exercise::run()}}\n")
        # Observe the lazy index as well as the result. A linear scan gives
        # the same answers if preparation is suppressed.
        ready="self.index.get().is_some()" if name=="stock" else "self.words.lock().unwrap()[4]!=0"
        with (target/"frame.rs").open("a") as f:
            f.write("\nimpl Frame {pub(crate) fn index_ready(&self)->bool {"+ready+"}}\n")
        extra=[] if name=="stock" else extern(lib)
        if getattr(ctx,"providers",False):
            shutil.copy(ctx.root/"oracle/provider_exercise.rs",target)
            shutil.copy(ctx.root/"oracle/branch_exercise.rs",target)
            with (target/"lib.rs").open("a") as f:f.write("\nmod provider_exercise; mod branch_exercise;\n")
            p=target/"exercise.rs"
            p.write_text(p.read_text().replace("pub fn run() {","pub fn run() { crate::provider_exercise::observe(); crate::branch_exercise::observe();"))
            if name=="candidate":extra.extend(["--cfg","ct_candidate"])
        ctx.run("rustc","--edition=2021","-O","-Clto=thin","-Cpanic=abort",target/"lib.rs",*ctx.dependencies(),
                *flags,*extra,"-o",work/(name+".bin"),cwd=ctx.rust)
    stock=ctx.run("./stock.bin")
    candidate=ctx.run("./candidate.bin")
    if stock!=candidate:
        import difflib
        raise AssertionError(list(difflib.unified_diff(stock.splitlines(),candidate.splitlines()))[:10])
    examples=ctx.rust/"contract/cli/tests/vnext/llp1223_002.rs"
    reference=ctx.run("./stock.bin",examples)
    observed=ctx.run("./candidate.bin",examples)
    assert observed==reference,(reference,observed)
    info["refinement_programs"]={"sha256":ctx.sha(examples),
        "ok":sum(x.startswith("ok ") for x in observed.splitlines()),
        "refused":sum(x.startswith("refused ") for x in observed.splitlines())}
    print("Refinement API",info["refinement_programs"])
    info["calls"]=[]
    missed=[]
    for name in sorted(names):
        info["commands"].append(f"CT_SUPPRESS={name} ./candidate.bin")
        try:
            p=subprocess.run(["./candidate.bin"],env=dict(os.environ,CT_SUPPRESS=name),
                             cwd=work,capture_output=True,text=True,timeout=120)
        except subprocess.TimeoutExpired:
            missed.append(name+" timeout")
            continue
        if p.returncode==0 and p.stdout==stock:missed.append(name)
        info["calls"].append({"name":name,"exit":p.returncode})
    assert not missed,missed
    print("Detected",len(names)-5,"suppressed lead bindings and five substituted results")

def generated(ctx,tree,lib):
    info=ctx.step("generated")
    work=ctx.work
    src=work/"generated"
    shutil.copytree(tree/"contract/types/src",src)
    for module in ["url","literals","frame","sink"]:
        shutil.copy(ctx.src/(module+".rs"),src/("stock_"+module+".rs"))
    (src/"generated").mkdir()
    shutil.copy(ctx.src/"surface_arguments.rs",src/"generated/stock_surface.rs")
    shutil.copy(ctx.root/"oracle/generated.rs",src)
    with (src/"lib.rs").open("a") as f:
        f.write("\nmod stock_url; mod stock_literals; mod stock_frame; mod stock_sink; mod generated; fn main(){generated::run()}\n")
    flags=[a for x in ctx.REFERENCE[1:] for a in ("--extern",ctx.external(x.replace("-","_")))]
    ctx.run("rustc","--edition=2021","-O","-Clto=thin","-Cpanic=abort",src/"lib.rs",*ctx.dependencies(),
            *flags,*extern(lib),"-o",work/"generate",cwd=ctx.rust)
    count,invalid=map(int,ctx.run("./generate").split())
    assert count>=1_000_000 and invalid>0
    info.update(per_entry=count,invalid_utf8=invalid,generator=ctx.sha(ctx.root/"oracle/generated.rs"))
    print("Generated URLs, literals, surface arguments, frame bindings and diagnostic stores",count,invalid)

def check(ctx):
    info=ctx.step("combined")
    tree,lib=stage(ctx)
    import publication
    publication.check(ctx,tree)
    generated(ctx,tree,lib)
    compare(ctx,tree,ctx.step("suppressed"))
    ctx.stage=info
    packages=["contract-types","contract-analyze","contract-lower"]
    expected=baseline(ctx.run,ctx.rust,ctx.work,packages)
    flags=" ".join([f"-Ldependency={ctx.work}",*extern(lib)])
    os.environ["RUSTFLAGS"]=os.environ["RUSTDOCFLAGS"]=flags
    actual=[]
    for pkg in packages:
        out=ctx.run("cargo","test","--offline","--locked","-p",pkg,cwd=tree)
        (ctx.work/("joined-"+pkg+".log")).write_text(out)
        rows=outcomes(out)
        actual+=rows
        info[pkg]={k:sum(v==k for _,v in rows) for k in ("ok","ignored")}
        print("Joined",pkg,info[pkg])
    assert sorted(actual)==expected
    from test_replay import observed
    ctx.report["driver_tests"]=observed(
        ctx.rust/"contract/types",tree/"contract/types",
        (ctx.work/"original.log").read_text(),(ctx.work/"joined-contract-types.log").read_text())

if __name__=="__main__":
    import run as ctx
    ctx.build_reference()
    ctx.assembly.join(ctx)
    check(ctx)
