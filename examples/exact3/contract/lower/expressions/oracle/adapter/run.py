import os, re, shutil, sys, subprocess
from pathlib import Path

here=Path(__file__).resolve().parent

def bindings(work,run):
    code=(work/'abi/expressions.rs').read_text()
    visits=(work/'abi/visits.rs').read_text()
    code+='\nmod jobs {\n'+visits+'\n}\npub use jobs::{'+','.join(re.findall(r'pub fn (cl_expr_\w+)\(',visits))+'};\n'
    for name in re.findall(r'pub fn (cl_\w+|ct_collections_shape)\(',code):
        start=code.index('    let st = unsafe { laser_'+name+'(')
        end=code.index('    Ok(out_ret)',start)
        probe=f'''    if let Some(path)=std::env::var_os("CL_EXPRESSIONS_SEQUENCE") {{
        use std::io::Write;
        writeln!(std::fs::OpenOptions::new().append(true).open(path).unwrap(),"{name}").unwrap();
    }}
    static OBS: std::sync::Once = std::sync::Once::new();
    OBS.call_once(|| {{
        if let Some(d)=std::env::var_os("CL_EXPRESSIONS_TRACE") {{
            std::fs::write(std::path::Path::new(&d).join("{name}"), "ok").unwrap();
        }}
    }});
'''
        # Zero means success for these two checks. Exercise the error
        # result in the crate process while retaining the default-value
        # bypass in the independent direct-control process.
        refusal={'cl_expr_budget':'1','ct_collections_shape':'2u64<<32'}.get(name)
        alternate=(f'if std::env::var_os("CL_EXPRESSIONS_LIVE").is_some() {{ return Ok({refusal}); }}' if refusal else '')
        ret=re.search(r'pub fn '+name+r'\(.*?Result<(\w+),',code).group(1)
        other={'bool':'true','u32':'1','u64':'1'}[ret]
        if name=='cl_expr_status': other='3u64<<32'
        skip=f'''    static BYPASS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *BYPASS.get_or_init(|| std::env::var("CL_EXPRESSIONS_SKIP").as_deref()==Ok("{name}")) {{
        static CALL: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let i=CALL.fetch_add(1,std::sync::atomic::Ordering::Relaxed);
        let range=std::env::var("CL_EXPRESSIONS_RANGE").ok();
        if range.as_ref().is_none_or(|r| {{
            let (a,b)=r.split_once('-').unwrap();
            (a.parse::<usize>().unwrap()..b.parse().unwrap()).contains(&i)
        }}) {{
            if std::env::var_os("CL_EXPRESSIONS_SECOND").is_some() {{ return Ok({other}); }}
            {alternate}
            return Ok(Default::default());
        }}
    }}
'''
        if name in ('cl_expr_typed','cl_expr_finish'):
            # Corrupt the returned Code after the real call. Never
            # confuse an instruction's type ID with an admitted offset.
            guard='!fragment && ' if name=='cl_expr_typed' else ''
            probe+=f'''    if {guard}std::env::var("CL_EXPRESSIONS_CORRUPT").as_deref()==Ok("{name}") {{
        out_ret ^= 1u64 << 32;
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
    run('num_edges_build','rustc','--edition=2021','-O','-L','.',
        '--extern','cl_ffi=libcl_ffi.rlib',str(here/'num_edges.rs'))
    edges=int(run('num_edges','./num_edges'))
    assert edges==12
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
    results={'probes':probes(work,overlay,run),'num_debug_edges':edges}
    results.update({p:suite(p) for p in ['contract-lower','exact-core-eval']})
    results['width']=suite('contract-lower','--test','operand_limits','--','--ignored','--test-threads=1')
    assert {'ct_collections_shape','cl_next_local','cl_expr_field_operand'}<=set(results['width']['reached'])
    assert results['width']['passed']==results['contract-lower']['ignored']
    probed={p['name'] for p in results['probes']['crate']['bypasses_rejected']}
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
    replace(lower/'expr.rs','    // Expanded component props can leave','// Calls keep their argument',part('templates'))
    replace(lower/'expr.rs','pub(crate) fn field_operand(',None,part('limits'))
    replace(lower/'expr.rs','    let mut overrides: Vec<Option<&Expr>>','        match (named, base)',part('overrides'))
    (lower/'stmts.rs').write_text(part('stmts')+part('pictures'))
    shutil.copy(here/'tagged_enums.rs',lower/'tagged_enums.rs')
    path=lower/'asserts.rs'
    replace(path,'    let asserts = checked.file.asserts();','/// One compiled pure route',"""
    let asserts=checked.file.asserts();
    let flags=asserts.iter().map(|a|u32::from(a.rhs.is_some())).collect();
    evaluate(checked,flags,|i,side|if side==1 {&asserts[i].lhs} else {asserts[i].rhs.as_ref().unwrap()},
        |i,lhs,rhs|AssertItem{span:asserts[i].span,lhs,rhs},|i|asserts[i].span)
}

""")
    replace(path,'    let Some(routes_decl)',None,part('routes')+part('eval'))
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
    # Lend writer and pool representations, leaving Plan's normal
    # constructors untouched for callers outside this projection.
    for module in ('asm','builder'):
        with (lower.parents[2]/'plan/src'/(module+'.rs')).open('a') as file:
            file.write('\n'+part(module))
    lib=lower/'lib.rs'
    old='Ok((self.b.code(asm), ty))'
    assert lib.read_text().count(old)==1
    lib.write_text(lib.read_text().replace(old,'Ok((expr::finish(&mut self.b,asm), ty))'))
    path=lower/'asserts.rs'
    path.write_text(path.read_text().replace('match l.expr_code(expr,&scope,0) {',
        'match literal_body(&mut l,expr).map(Ok).unwrap_or_else(||l.expr_code(expr,&scope,0)) {')+part('literals'))

    for path in [lower/'lib.rs',lower/'asserts.rs']:
        path.write_text(path.read_text()
            .replace('static_data_derives: BTreeMap<String, exact_plan::DerivesId>', 'static_data_derives: Vec<u32>')
            .replace('static_data_derives: BTreeMap::new()', 'static_data_derives: Vec::new()'))
    replace(lower/'expr.rs','    if name == "failed" || name == "failure" {',
            '    if contract_types::records::is_record_call(name, &l.types.shapes) {',part('status'))
    path=lower/'expr.rs'
    replace(path,'    if let (contract_syntax::COMPOSITE_KEY','    if let Some(ty) = l.origin_status',part('dispatch'))
    data=path.read_text()
    data=data.replace('if contract_types::records::is_record_call(name, &l.types.shapes) {','if route==5 {')
    data=data.replace('if let Some((f, shared)) = l.fns.get(name).copied() {','if route==6 {\n        let (f,shared)=function.unwrap();')
    start=data.index('    if let (Some(f @ (Stdlib::Map')
    end=data.index('        let t = compile(l, asm, obj, scope, locals)?;',start)
    data=data[:start]+'''    if route==7 {return callback_call(l,asm,29+family,0,&args[0],&args[1],scope,locals)}
    if route==8 {return sort_by(l,asm,&args[0],&args[1],&args[2..],scope,locals)}
    if route==10 {return err("lower-unknown-function",format!("`{name}` is not in the stdlib roster"),span)}
    let f=roster.unwrap();
    if route==9 {
        let obj=&args[0];
'''+data[end:]
    data=data.replace('if !scope.in_action() {','if cl_ffi::cl_expr_visit(scope.in_action(),motion,l.fn_budget.depth).unwrap()&1!=0 {')
    data=data.replace('if motion && l.fn_budget.depth > 0 {','if cl_ffi::cl_expr_visit(scope.in_action(),motion,l.fn_budget.depth).unwrap()&2!=0 {')
    data=data.replace('asm.number(*n);','instruction(asm,0,n.to_bits() as u32,(n.to_bits()>>32) as u32,0);')
    data=data.replace('asm.bool(*b);','instruction(asm,3,u32::from(*b),0,0);')
    data=data.replace('asm.str(id);','instruction(asm,1,id.0,0,0);')
    data=data.replace('asm.simple(Opcode::None);','instruction(asm,4,0,0,0);')
    data=data.replace('asm.simple(Opcode::Some);','instruction(asm,6,0,0,1);')
    data=data.replace('asm.list(members(items.len(), *span)?);','instruction(asm,5,0,0,members(items.len(),*span)?);')
    data=data.replace('asm.record(id);','instruction(asm,17,id.0,0,0);')
    data=data.replace('asm.field(field_operand(index, field, *span)?);','instruction(asm,8,field_operand(index,field,*span)?.into(),0,1);')
    for original,kind,arg in [('load_slot(l.slots[i as usize])',0,'l.slots[i as usize].0'),('load_derive(l.derives[i as usize])',1,'l.derives[i as usize].0'),
        ('load_resource(l.resources[i as usize])',2,'l.resources[i as usize].0'),('load_slot(l.mutation_slots[i as usize])',3,'l.mutation_slots[i as usize].0'),
        ('load_derive(id)',5,'id.0'),('load_item(d as u16)',7,'d'),('load_index(d as u16)',8,'d'),
        ('load_bound(d as u16)',9,'d'),('load_local(i as u16)',10,'i')]:
        data=data.replace('asm.'+original+';',f'instruction(asm,7,{arg},{kind},0);')
    path.write_text(data)
    replace(path,'    Ok(match (f, given.first()', '#[inline(never)]\nfn compile_binary',part('result'))
    replace(path,'    match op {\n        BinOp::And | BinOp::Or', '#[inline(never)]\nfn compile_ternary',part('binary'))
    replace(path,'    compile(l, asm, c, scope, locals)?;\n    let key', '#[inline(never)]\nfn compile_opt_match',part('ternary'))
    replace(path,'    let descending = match rest {','fn concat_type(',part('callback_scope'))
    from adapter.services import connect
    connect(lower,part)
    # The operator ordinals and load targets are arguments. K writes
    # each instruction, including omitted numeric defaults and calls.
    data=path.read_text()
    for old,new in (
        ('asm.load_derive(row);','instruction(asm,7,row.0,1,0);'),
        ('asm.load_local(local);','instruction(asm,7,local.into(),10,0);'),
        ('asm.simple(Opcode::Neg);','instruction(asm,12,0,0,1);'),
        ('asm.simple(Opcode::Not);','instruction(asm,12,1,0,1);'),
        ('asm.call(f);','instruction(asm,10,f as u32,0,0);'),
        ('asm.number(n);','instruction(asm,0,n.to_bits() as u32,(n.to_bits()>>32) as u32,0);'),
        ('asm.load_local(local as u16);','instruction(asm,7,local as u16 as u32,10,0);'),
        ('asm.field(field_operand(index, "length", span)?);','instruction(asm,8,field_operand(index,"length",span)?.into(),0,1);'),
        ('asm.field(field_operand(i, field, base_span)?);','instruction(asm,8,field_operand(i,field,base_span)?.into(),0,1);'),
    ):
        assert old in data,old
        data=data.replace(old,new)
    path.write_text(data)
