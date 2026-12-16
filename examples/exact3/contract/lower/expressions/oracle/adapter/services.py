"""Project checked inference events and borrowed function handles in the scratch tree."""

def rewrite(path,old,new):
    s=path.read_text()
    assert old in s,(path,old)
    path.write_text(s.replace(old,new))

def producer(path):
    # Preserve the pinned type checker's recursion, checks, unification and
    # early exits. The extra entry records child edges instead of addresses.
    text=path.read_text()
    start=text.index('pub fn infer_recording_ternaries(')
    end=text.index('/// The two arms',start)
    code=text[start:end]
    code=code.replace('pub fn infer_recording_ternaries(', '/// Trace checked visits for the lowering adapter.\npub fn lowering_trace(')
    code=code.replace('memo: &mut std::collections::HashMap<*const Expr, Option<Ty>>,',
        'trace: &mut Vec<(u32,u32,Option<Option<Ty>>)>, parent:u32, edge:u32,')
    code=code.replace('    match e {','''    let node=u32::try_from(trace.len()).unwrap();
    trace.push((parent,edge,None));
    match e {''',1)
    for arg,scope,edge in [('a','scope',0),('b','scope',1),('some','&inner_scope',2),
                           ('none','scope',1),('value','scope',0),('body','&inner',3)]:
        old=f'infer_recording_ternaries({arg}, {scope}, shapes, memo)'
        assert old in code
        code=code.replace(old,f'lowering_trace({arg}, {scope}, shapes, trace, node, {edge})')
    for ty in ('None','Some(ty.clone())'):
        code=code.replace(f'memo.insert(e as *const Expr, {ty});',f'trace[node as usize].2=Some({ty});')
    assert 'memo' not in code and '*const' not in code and 'infer_recording' not in code
    path.write_text(text[:end]+code+text[end:])

def connect(lower,part):
    producer(lower.parent.parent/'types/src/lib.rs')
    lib=lower/'lib.rs'
    path=lower/'expr.rs'
    rewrite(lib,"pub fns: BTreeMap<&'a str, (&'a FnDecl, &'a Expr)>,","pub fns: expr::Functions<'a>,")
    for p in (lib,lower/'asserts.rs'):
        rewrite(p,'''fns: file
            .fns
            .iter()
            .zip(&shared)
            .map(|(f, body)| (f.name.as_str(), (f, body)))
            .collect(),''','fns: crate::expr::Functions::new(&file.fns,&shared),')
    rewrite(lower/'sharing.rs','&BTreeMap<&str, (&contract_syntax::FnDecl, &Expr)>',"&crate::expr::Functions<'_>")
    rewrite(lower/'resource_args.rs',"&'a std::collections::BTreeMap<&'a str, (&'a contract_syntax::FnDecl, &'a Expr)>","&'a crate::expr::Functions<'a>")
    for name in ['sharing','resource_args','collection','values/style_syntax']:
        p=lower/(name+'.rs')
        arg='name.as_str()' if name=='resource_args' else 'name'
        rewrite(p,f'fns.get({arg}).copied()',f'fns.get({arg})')
    for name in ['attrs','states','grouped']:
        p=lower/(name+'.rs')
        var='body' if name=='grouped' else 'b'
        rewrite(p,f'fns.get(f).map(|(_, {var})| *{var})',f'fns.get(f).map(|(_, {var})| {var})')
    rewrite(path,'    ternary_types: std::collections::HashMap<*const Expr, Option<Ty>>,\n','')
    s=path.read_text()
    # Carry the occurrence only down edges walked by the checked producer.
    # A new function body, condition or unrelated subexpression starts fresh.
    start=s.index('pub(crate) fn compile_value(')
    end=s.index(') -> Result<Ty, LowerError> {',start)
    header=s[start:end]
    s=s[:end]+''') -> Result<Ty, LowerError> {
    compile_projected(l,asm,e,scope,locals,motion,None)
}

'''+header.replace('pub(crate) fn compile_value(', 'fn compile_projected(')+"    visit:Option<Visit<'_>>,\n"+s[end:]
    for fn in ['emit','compile_ternary','compile_opt_match','compile_let']:
        at=s.index(') -> Result<Ty, LowerError> {',s.index('fn '+fn+'('))
        s=s[:at]+"    visit:Option<Visit<'_>>,\n"+s[at:]
    s=s.replace('emit(l, asm, e, scope, locals, motion)','emit(l, asm, e, scope, locals, motion, visit)')
    for args in ('compile_ternary(l, asm, e, c, a, b','compile_opt_match(l, asm, subject, var, some, none','compile_let(l, asm, name, value, body'):
        original=args+', ValueScope(scope, locals, motion))'
        assert original in s
        s=s.replace(original,original[:-1]+',visit)')
    for arg,scope,side in [('value','scope',0),('some','&inner',0),('none','scope',1),('body','&inner',1)]:
        old=f'compile_value(l, asm, {arg}, {scope}, locals, motion)'
        assert s.count(old)==1,old
        s=s.replace(old,f'compile_projected(l,asm,{arg},{scope},locals,motion,visit.and_then(|v|v.child({side})))')
    at=s.index('fn compile_let(')
    s=s[:at]+s[at:].replace('compile(l, asm, value, scope, locals)?','compile_projected(l,asm,value,scope,locals,false,visit.and_then(|v|v.child(0)))?',1)
    # The resolver lends the live Ty. Use K's returned type handle as well
    # as its bytes, including local, field-owner and mutation-slot loads.
    import re
    start=s.index('        Expr::Ident(name, span) => match scope.lookup(name)')
    end=s.index('            Some((Ref::Action',start)
    ident=s[start:end]
    ident,n=re.subn(r'instruction\(asm,7,([^,]+),(\d+),0\);\s+t.clone\(\)',
                    r'reference(asm,\2,\1,t,*locals,visit)',ident)
    assert n==9,n
    ident=ident.replace('asm.load_param(crate::operand(', 'let param:u16=crate::operand(').replace('})?);\n                t.clone()', '})?;\n                reference(asm,6,param.into(),t,*locals,visit)')
    s=s[:start]+ident+s[end:]
    path.write_text(s+'\n'+part('functions')+'\n'+part('visits'))

    checked_inputs(lower,part)

def checked_inputs(lower,part):
    import subprocess,sys
    from pathlib import Path
    codec=Path(__file__).resolve().parents[4]/'syntax/tree/oracle/adapter/codec.py'
    subprocess.run([sys.executable,'-B',str(codec)],cwd=lower,check=True)
    (lower/'expression_document.rs').write_text(part('document'))
    types=lower.parent.parent/'types/src/lib.rs'
    with types.open('a') as f:
        f.write("""
impl Scope {
    /// Borrow declarations in source order without performing any lookup.
    pub fn lowering_frames(&self)->impl Iterator<Item=(bool,&[(String,Ref,Ty)])>{
        self.frames.iter().map(|f|(f.region,f.names.as_slice()))
    }
}
""")
    path=lower/'expr.rs'
    s=path.read_text()
    s=s.replace('scope.lookup(name)','lookup(scope,name)').replace('scope.lookup(n)','lookup(scope,n)')
    s=s.replace('l.types.shapes.member(&t, field)', 'member(&l.types.shapes,&t,field,*span)?')
    s=s.replace('l.types.shapes.field(shape, "length")','member(&l.types.shapes,&t,"length",span)?')
    start=s.index('        let mut inner = Scope::default();',s.index('let param_tys ='))
    end=s.index('        let body = compile_value',start)
    s=s[:start]+'''        let (inner,inside)=bind(scope,base.into(),1,motion,
            f.params.iter().zip(param_tys).map(|(p,t)|(p.name.clone(),t)).collect());
        *locals=inside;
'''+s[end:]
    for fn,expr,args,stop in [('compile_opt_match','subject','var.to_owned(),bound_ty','let ta = compile_projected'),
                             ('compile_let','value','name.to_owned(),ty','let ty = compile_projected')]:
        start=s.index('    let index = crate::next_local',s.index('fn '+fn+'('))
        end=s.index('    '+stop,start)
        s=s[:start]+f'''    let base=crate::next_local(locals,{expr}.span())?;
    let (inner,inside)=bind(scope,base.into(),0,motion,vec![({args})]);
    *locals=inside;
'''+s[end:]
    assert 'scope.lookup(' not in s and '.shapes.member(' not in s
    path.write_text(s+'\n#[path="expression_document.rs"] pub(crate) mod document;\n'+part('checked'))
