import os, re, shutil, sys, subprocess
from pathlib import Path

here=Path(__file__).resolve().parent

def bindings(work,run):
    code=(work/'abi/expressions.rs').read_text()
    for name in re.findall(r'pub fn (cl_\w+|ct_collections_shape)\(',code):
        start=code.index('    let st = unsafe { laser_'+name+'(')
        end=code.index('    Ok(out_ret)',start)
        probe=f'''    static OBS: std::sync::Once = std::sync::Once::new();
    OBS.call_once(|| {{
        if let Some(d)=std::env::var_os("CL_EXPRESSIONS_TRACE") {{
            std::fs::write(std::path::Path::new(&d).join("{name}"), "ok").unwrap();
        }}
    }});
'''
        skip=f'''    static BYPASS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *BYPASS.get_or_init(|| std::env::var("CL_EXPRESSIONS_SKIP").as_deref()==Ok("{name}")) {{
        return Ok(Default::default());
    }}
'''
        code=code[:start]+skip+code[start:end]+probe+code[end:]
    (work/'observed.rs').write_text(code)
    run('bindings','rustc','--edition=2021','--crate-name=cl_ffi','--crate-type=rlib','-O',
        '-L','.','-lstatic=expressions','observed.rs')

def install(lower):
    shutil.copy(here/'shape_types.rs',lower/'shape_types.rs')
    path=lower/'expr.rs'
    code=path.read_text()
    path.write_text(code[:code.index('pub fn command_args')]+(here/'commands.rs').read_text()+
                    '\n'+code[code.index('/// [`compile`] an argument'):])

def integrate(work,run):
    bindings(work,run)
    overlay=work/'adapted'
    if overlay.exists(): shutil.rmtree(overlay)
    tree=Path(os.environ['RUST_TREE']).resolve()
    shutil.copytree(tree,overlay,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    lower=overlay/'contract/lower/src'
    install(lower)
    widen(lower)
    os.environ.update(CARGO_TARGET_DIR=str(work/'adapter-target'),CARGO_PROFILE_DEV_DEBUG='0',
        CL_EXPRESSIONS_LIB=str(work),RUSTC_WRAPPER=str(here/'wrapper.py'),
        RUST_TEST_THREADS='2',CARGO_ENCODED_RUSTDOCFLAGS='\x1f'.join(['-L','dependency='+str(work),'--extern','cl_ffi='+str(work/'libcl_ffi.rlib')]))
    def suite(package,*args):
        trace=work/('trace_'+package)
        if trace.exists(): shutil.rmtree(trace)
        trace.mkdir()
        os.environ['CL_EXPRESSIONS_TRACE']=str(trace)
        cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p',package,*args]
        result=run(package+('_width' if args else ''),*cmd,cwd=overlay)
        rows=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',result)
        passed,failed,ignored=map(sum,zip(*(map(int,r) for r in rows)))
        reached=sorted(f.name for f in trace.iterdir())
        assert passed and not failed and 'cl_declare_shapes' in reached,(package,reached)
        print(package,passed,ignored,reached,flush=True)
        return dict(command=' '.join(cmd),passed=passed,failed=failed,ignored=ignored,reached=reached)
    from adapter.probes import probes
    results={'probes':probes(work,overlay,run)}
    results.update({p:suite(p) for p in ['contract-lower','exact-core-eval']})
    results['width']=suite('contract-lower','--test','operand_limits','--','--ignored','--test-threads=1')
    assert {'ct_collections_shape','cl_next_local','cl_expr_field_operand'}<=set(results['width']['reached'])
    assert results['width']['passed']==results['contract-lower']['ignored']
    probed={p['name'] for p in results['probes']['bypasses_rejected']}
    for package in ['contract-lower','exact-core-eval','width']:
        assert set(results[package]['reached'])<=probed,(package,set(results[package]['reached'])-probed)
    return results

def bench(work,run,flags):
    import resource
    shutil.copy(here/'commands.rs',work/'commands.rs')
    shutil.copy(here.parent/'bench.rs',work/'bench.rs')
    run('bench_lib','rustc','--edition=2021','--crate-name=cl_ffi','--crate-type=rlib','-O',
        '-L','.','-lstatic=expressions','abi/expressions.rs')
    run('bench_build',*flags,'bench.rs','-L','.','--extern','cl_ffi=libcl_ffi.rlib')
    print('pair,implementation,ns_100000,peak_rss_bytes')
    for i in range(7):
        for lang in (['Rust','K'] if i%2==0 else ['K','Rust']):
            r,w=os.pipe()
            pid=os.fork()
            if not pid:
                os.close(r)
                os.dup2(w,1)
                os.execv(str(work/'bench'),['bench',lang])
            os.close(w)
            raw=os.read(r,1024)
            os.close(r)
            _,status,usage=os.wait4(pid,0)
            assert status==0
            print(i,lang,int(raw),usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024),sep=',',flush=True)

def replace(path,left,right,new):
    data=path.read_text()
    start=data.index(left)
    stop=data.index(right,start) if right else len(data)
    path.write_text(data[:start]+new+data[stop:])

def widen(lower):
    def part(name):
        return (here/(name+'.rs')).read_text()
    replace(lower.parent.parent/'types/src/collections.rs','        if width > exact_plan::collection::ROW_FIELDS {','        if decl.served.is_some()',part('width'))
    replace(lower/'error.rs','    let at = *locals;', '\nuse std::collections::HashSet;',part('local'))
    replace(lower/'expr.rs','pub(crate) fn field_operand(',None,part('limits'))
    replace(lower/'expr.rs','    let mut overrides: Vec<Option<&Expr>>','        match (named, base)',part('overrides'))
    replace(lower/'stmts.rs','                *pc |= u64::from(action.0)', '\n            }',
            '                *pc = cl_ffi::cl_expressions_write_pc(action.0,*pc as u32).unwrap();')
    replace(lower/'stmts.rs','    crate::operand(count, span, |most| {',None,'''
    u16::try_from(cl_ffi::cl_expressions_arguments(count as u64).unwrap()).map_err(|_| LowerError {
        id: crate::OPERAND_LIMIT,
        message: format!("this passes {count} arguments, past the 65535 one instruction carries: pass a record or a list instead"),
        span,
    })
}
''')
    replace(lower/'tagged_enums.rs','    if let (Ty::Id(a, IdCarrier::Number)', '/// Emit `formatId', '''
    let carrier=|ty:&Ty| match ty {
        Ty::Id(_,IdCarrier::Number)=>1,
        Ty::Id(_,IdCarrier::String)=>2,
        _=>0,
    };
    let same=matches!((have,want),(Ty::Id(x,_),Ty::Id(y,_)) if x==y);
    if cl_ffi::cl_expr_coerce_id(carrier(have),carrier(want),same).unwrap() {
        asm.call(Stdlib::ToString);
    }
}

''')
    path=lower/'asserts.rs'
    replace(path,'    let Some(routes_decl)', '    let file = checked.file;',part('routes'))
    code=path.read_text()
    for declarations in ['''
    let flags:Vec<_>=asserts.iter().map(|a|u32::from(a.rhs.is_some())).collect();
    let expression=|i:usize,side:u64| if side==1 { &asserts[i].lhs } else { asserts[i].rhs.as_ref().unwrap() };
    let make_item=|i:usize,lhs:Code,rhs:Option<Code>|AssertItem{span:asserts[i].span,lhs,rhs};
''','''
    let flags=vec![0;pure_rows.len()];
    let expression=|i:usize,_:u64| &pure_rows[i].1.value;
    let make_item=|i:usize,code:Code,_:Option<Code>| {
        let (row,field)=pure_rows[i];
        RoutePagesItem{route_name:row.name.clone(),pattern:row.pattern.clone(),span:field.span,code}
    };
''']:
        pos=code.index('    let scope = Scope::default();\n    let mut items')
        end=code.index('    let plan = l.b.finish()',pos)
        code=code[:pos]+declarations+part('eval')+code[end:]
    path.write_text(code)
    shutil.copy(here/'static_data.rs',lower/'static_data.rs')
    path=lower/'expr.rs'
    data=path.read_text()
    data=data.replace('if l.fn_budget.depth > 0 {\n        if l.fn_budget.steps >= MAX_FN_STEPS {','if l.fn_budget.k_event(0)==1 {')
    data=data.replace('        }\n        l.fn_budget.steps += 1;','')
    data=data.replace('l.fn_budget.depth > MAX_FN_DEPTH','l.fn_budget.k_event(1)==2')
    pos=data.index('        if l.fn_budget.depth == 0 {')
    end=data.index('            return err(',pos)
    data=data[:pos]+'        if l.fn_budget.k_event(2)==3 {\n'+data[end:]
    data=data.replace('        l.fn_budget.expansions += 1;', '').replace('        l.fn_budget.depth += 1;', '').replace('        l.fn_budget.depth -= 1;', '        assert_eq!(l.fn_budget.k_event(3),0);')
    data+='''
impl FnBudget {
    fn k_event(&mut self,event:u32)->u32 {
        let mut words=[self.depth,self.expansions,self.steps];
        let status=cl_ffi::cl_expr_budget(&mut words,event).unwrap();
        [self.depth,self.expansions,self.steps]=words;
        status
    }
}
'''
    path.write_text(data)
    # Split the reference builder exactly at its interning boundary. Bodies
    # returned from K have already been patched and terminated.
    asm=lower.parents[2]/'plan/src/asm.rs'
    asm.write_text(asm.read_text()+"""
impl Asm {
    /// Append an already assembled, branch-free K fragment.
    pub fn expressions_append(&mut self, bytes:&[u8]) { self.w.bytes(bytes); }
}
""")
    builder=lower.parents[2]/'plan/src/builder.rs'
    replace(builder,'        let bytes = asm.finish();','        if let Some(code) = self.bodies.get(&bytes)', '''
        self.expressions_body(asm.finish())
    }

    /// Intern a complete body assembled by the K evaluation adapter.
    pub fn expressions_body(&mut self, bytes:Vec<u8>) -> Code {
''')
    path=lower/'asserts.rs'
    path.write_text(path.read_text().replace('match l.expr_code(expr,&scope,0) {',
        'match literal_body(&mut l,expr).map(Ok).unwrap_or_else(||l.expr_code(expr,&scope,0)) {')+part('literals'))

    for path in [lower/'lib.rs',lower/'asserts.rs']:
        path.write_text(path.read_text()
            .replace('static_data_derives: BTreeMap<String, exact_plan::DerivesId>', 'static_data_derives: Vec<u32>')
            .replace('static_data_derives: BTreeMap::new()', 'static_data_derives: Vec::new()'))
    replace(lower/'expr.rs','    if name == "failed" || name == "failure" {',
            '    if contract_types::records::is_record_call(name, &l.types.shapes) {',part('status'))
    replace(lower/'stmts.rs','fn share_pictures(', 'pub(crate) fn canvas_targets(',part('pictures'))
