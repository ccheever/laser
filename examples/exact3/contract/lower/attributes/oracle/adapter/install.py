from pathlib import Path
import shutil, runpy
here=Path(__file__).resolve().parent
def project(lower):
    runpy.run_path(str(here/'document.py'))['install_document'](lower.parents[1]/'syntax/src')
    shutil.copyfile(here/'attribute_path.rs',lower/'attribute_path.rs')
    with (lower/'lib.rs').open('a') as f: f.write('\nmod attribute_path;\n')
    stream=(here.parents[2]/'tags/oracle/adapter/attrs.rs').read_text().split('    pub fn fixed(')[0]+'}\n'
    stream=stream.replace('Attr, Expr, Span, UnOp','Attr, Expr, UnOp')
    (lower/'attribute_projection.rs').write_text((here/'projection.rs').read_text()+'\nmod stream {\n'+stream+'}\n')
    valued=(here.parents[2]/'tags/oracle/adapter/valued.rs').read_text()
    with (lower/'attribute_projection.rs').open('a') as f:
        f.write(valued[valued.index('pub(crate) fn project('):valued.index('pub(crate) fn requires_authored_value')])
    with (lower/'lib.rs').open('a') as f: f.write('\nmod attribute_projection;\n')

def install(lower):
    project(lower)
    types=lower.parents[1]/'types/src/lib.rs'
    with types.open('a') as f:
        f.write("""
impl Scope {
    /// Borrow declarations in insertion order without using the name map.
    pub fn attribute_frames(&self)->impl Iterator<Item=(bool,&[(String,Ref,Ty)])> {
        self.frames.iter().map(|f|(f.region,f.names.as_slice()))
    }
}
impl Shapes {
    /// Whether this occurrence needs the collection placement checker.
    pub fn attribute_collection_read(&self,site:&Span)->bool {
        self.collections.as_ref().is_some_and(|c|c.reads.contains(site))
    }
}
""")
    shutil.copyfile(here/'scope.rs',lower/'attribute_scope.rs')
    with (lower/'lib.rs').open('a') as f: f.write('\nmod attribute_scope;\n')
    shutil.copy(here/'scroll_bounds.rs',lower/'scroll_bounds.rs')
    shutil.copy(here/'tables.rs',lower/'tables.rs')
    proj=lower/'attribute_projection.rs'
    code=proj.read_text().replace('u8::from(tag == "tr")','u8::from(cl_ffi::cl_tables_tag(crate::tables::tag_loan(tag).as_bytes()).unwrap()==5)')
    code=code[:code.index('    let text = std::str::from_utf8(data)')]+(here/'report.rs').read_text()+code[code.index('    let id = match id {'):]
    proj.write_text(code)
    attrs=lower/'attrs.rs'
    code=attrs.read_text().replace("err, expr, fields, lint", "err, expr, lint")
    attrs.write_text(code[:code.index('pub(super) fn check_owner_clearance')]+(here/'attrs.rs').read_text())
    handlers=lower/'handlers.rs'
    code=handlers.read_text()
    handlers.write_text(code[:code.index('pub(crate) fn unheard_toggle')]+(here/'toggle.rs').read_text()+code[code.index('impl Lowerer'):])
    with (lower/'attribute_projection.rs').open('a') as f:
        f.write((here/'checks.rs').read_text())
    routes=lower/'routes.rs'
    code=routes.read_text()
    for a,b in [('fn route_policy(', '/// Where an element sits'),
                ('/// @'+'ref LLP 1116.006 D2','impl NavPlace {'),
                ('    /// @'+'ref LLP 1116 D6','    /// @'+'ref LLP 1116.007 D5'),
                ('    /// @'+'ref LLP 1116.009 D3',"    /// The place of"),
                ('// A choice is closed','/// A route\'s literal')]:
        start=code.index(a)
        code=code[:start]+code[code.index(b,start):]
    code=code[:code.index("    pub(crate) fn from_file(")]+(here/"metadata.rs").read_text()+code[code.index("    pub(crate) fn scroll_expr("):]
    code=code[:code.index("pub(crate) fn is_stack_list(")]+(here/"selectors.rs").read_text()+code[code.index("impl Lowerer"):]
    code=code[:code.index("        let mut names: std::collections::BTreeSet")]+(here/"declarations.rs").read_text()+code[code.index("        for row in &routes.rows {\n            let id = self.b.route"):]
    code=code[:code.index("            route_ids.push(")]+(here/"settings.rs").read_text()+code[code.index("            let map_kind ="):]
    code=code[:code.index("        for rd in &routes.redirects")]+(here/"redirects.rs").read_text()+code[code.index("        // @"+'ref LLP 1116.009 D2'):]
    code=code[:code.index("/// Possible links from the first")]+code[code.index("fn may_name("):]
    start=code.index('        let default_pending =', code.index('fn compile_route_guards('))
    code=code[:start]+(here/'guards.rs').read_text()+'\n'+code[code.index('    pub(crate) fn compile_path(',start):]
    start=code.index('        let parts = contract_types::routes::expand_path(')
    code=code[:start]+(here/'expand.rs').read_text()+(here/'path.rs').read_text()+code[code.index('        Ok(Ty::String)',start):]
    asm=lower.parents[2]/'plan/src/asm.rs'
    if 'pub fn expressions_append(' in asm.read_text():
        code=code.replace('asm.attribute_append(', 'asm.expressions_append(')
    else:
        with asm.open('a') as f:
            f.write("""
impl Asm {
    /// Append a branch-free fragment without ending the active body.
    pub fn attribute_append(&mut self, bytes:&[u8]) { self.w.bytes(bytes); }
}
""")
    routes.write_text(code.replace('        use exact_plan::{Opcode, Stdlib};','')+'\n'+(here/'routes.rs').read_text())

    path=lower/'match_view.rs'
    code=path.read_text()
    start=code.index('    pub(crate) fn with_style_defaults')
    path.write_text(code[:start]+(here/'defaults.rs').read_text()+code[code.index('\n}',start):])
    code=handlers.read_text()
    start=code.index('        // HTML submits')
    header=code[code.index('    pub(crate) fn handler('):start]
    selected=header.replace('fn handler(', 'fn attribute_handler(').replace('&mut self,','&mut self,\n        ordinal: u32,')
    code=code[:start]+"""        self.attribute_handler(u32::MAX,tag,event,control,a,scope,locals,handlers)
    }
"""+selected+(here/'action.rs').read_text()+(here/'arity.rs').read_text()+(here/'publish.rs').read_text()
    shutil.copy(here/'message_input.rs',lower/'message_input.rs')
    with (lower/'lib.rs').open('a') as f: f.write('\nmod message_input;\n')
    handlers.write_text(code.replace('use crate::{err, LowerError','use crate::{LowerError')+(here/'literal.rs').read_text())
    with (lower/'expr.rs').open('a') as f:
        f.write('\nimpl FnBudget {pub(super) fn attribute_inline(&self)->bool {self.depth!=0}}\n')
    # Borrow the actual interning index, which excludes resumed bodies.
    builder=lower.parents[2]/'plan/src/builder.rs'
    if 'pub fn attribute_index(' not in builder.read_text():
        with builder.open('a') as f:
            f.write("""
impl PlanBuilder {
    /// Borrow active body ranges for the attribute projection.
    pub fn attribute_index(&self) -> impl Iterator<Item=Code> + '_ {
        self.bodies.values().copied()
    }
}
""")
    # Reflect the K-selected append in the host, without a second lookup.
    builder=lower.parents[2]/'plan/src/builder.rs'
    with builder.open('a') as f:
        f.write("""
impl PlanBuilder {
    /// Apply the admitted bytes and synchronize the host's index.
    pub fn attribute_commit(&mut self, code:Code, bytes:&[u8]) {
        assert_eq!(code.len as usize,bytes.len());
        let at=code.offset as usize;
        if at==self.plan.code.len() {
            self.plan.code.to_mut().extend_from_slice(bytes);
            assert!(self.bodies.insert(bytes.to_vec(),code).is_none());
        } else {
            assert_eq!(&self.plan.code[at..at+bytes.len()],bytes);
        }
    }
}
""")
    code=attrs.read_text()
    code=code.replace("if prop == exact_kernel_style::PropId::Text && ty == Ty::Number {",
        "if cl_ffi::cl_compile_positional_prop(prop==exact_kernel_style::PropId::Text,ty==Ty::Number).unwrap() {")
    code=code[:code.index("fn lift_geometry(")]+(here/"geometry.rs").read_text()+"\n"+code[code.index("impl Lowerer"):]
    start=code.index("        if !matches!(ty, Ty::List",code.index("fn encode_drag_list("))
    code=code[:start]+(here/"drag.rs").read_text()+code[code.index("    fn bind_transfer(",start):]
    start=code.index("        use exact_kernel_style::PropId::*;",code.index('fn bind_transfer('))
    code=code[:start]+(here/"transfer.rs").read_text()+code[code.index("    #[allow(clippy::too_many_arguments)]",start):]
    start=code.index('        match a.name.as_str()')
    stop=code.index('        let Some(mut target)',start)
    special=code[start:stop].replace('match a.name.as_str()', '''let (text,nodes,_)=crate::attribute_projection::project(&a.value);
        let selected=cl_ffi::cl_attrs_select(tag.as_bytes(),control.unwrap_or("").as_bytes(),
            control.is_some(),surface_instance.unwrap_or(u32::MAX),if font.is_empty(){u32::MAX}else{0},
            bindings.len().try_into().unwrap(),a.name.as_bytes(),&text,&nodes,&mut vec![0;usize::from(u16::MAX)]).unwrap();
        assert_ne!(selected,u64::MAX);
        match (selected>>32) as u32''')
    for index,name in enumerate(['"decorations"','"atoms"','"atomFaces"','"keep-mounted"','"navigationTabAccessory"','"window" if tag == "link"'],1):
        assert name+' =>' in special
        special=special.replace(name+' =>',str(index)+' =>')
    special=special[:special.index('            5 =>')]+(here/'role.rs').read_text()
    special=special.replace('            _ => {}','''            0 => return Err(lint::unknown_attr(tag,a)),
            7 => {},
            8 => return Ok(()),
            _ => unreachable!()''')
    code=code[:start]+special+'''        let mut target=attribute_target(selected as u32).unwrap();
'''+code[code.index('        if self.inherited_attr(a)',stop):]
    start=code.index('        let module = native::is_module_tag')
    code=code[:start]+(here/'guard.rs').read_text()+code[code.index('        match target {',start):]
    # Borrow the tags provider's static slices by K-selected ordinal.
    tags=here.parents[2]/'tags/oracle/adapter'
    source=(tags/'tags.rs').read_text()
    constants=runpy.run_path(str(tags/'install.py'))['literals']()
    target=source[source.index('fn target(index:'):source.index('/// Borrow an attribute target')]
    target=target.replace('let data = descriptor(index)?;', 'let data = DESCRIPTORS[index as usize];')
    code+='''\nfn attribute_target(index:u32)->Option<tags::AttrTarget>{
    use tags::AttrTarget;
    use exact_kernel_style::PropId;
'''+''.join(line+'\n' for line in constants.splitlines() if line.startswith(('const STYLE_OFFSET','const DESCRIPTORS','const STYLE_LISTS')))+target+'''
    target(index)
}
'''
    code=code.replace('native, prop_row, shorthands, style_row, svg', 'native, shorthands, svg')
    code=code.replace('''                for &row in rows {
                    bindings.push(style_row(row, code, a.written));
                }''','''                let ids:Vec<_>=rows.iter().map(|r|*r as u32).collect();
                publish_rows(&self.b.plan().code,bindings,1,&ids,code,a.written);''')
    for kind,call,ids in [(0,'prop_row',['prop','key']),(1,'style_row',['row','StyleId::FontFamily'])]:
        for key in ids:
            for space in [' ', '']:
                code=code.replace(f'bindings.push({call}({key},{space}code,{space}a.written));',f'publish_rows(&self.b.plan().code,bindings,{kind},&[{key} as u32],code,a.written);')
    assert 'bindings.push(prop_row' not in code and 'bindings.push(style_row' not in code
    start=code.index('                if (values::aria_words')
    code=code[:start]+'''                let aria=values::aria_words(prop).is_some_and(|(_, w)| values::aria_takes_bool(w));
                let op=cl_ffi::cl_attrs_conversion(aria,prop==PropId::Text,prop==PropId::NavigationKey,crate::message_input::tag(&ty)).unwrap();
                assert_ne!(op,u32::MAX);
                if op==1 { asm.call(exact_plan::Stdlib::ToString); }
'''+code[code.index('                // An enumerated attribute',start):]
    code=code.replace('asm.call(exact_plan::Stdlib::ToString);','attribute_fragment(&mut asm,b"T",0,0,0);')
    code=code.replace('asm.simple(exact_plan::Opcode::Not);','attribute_fragment(&mut asm,b"!",0,0,0);')
    code=code.replace('asm.str(self.b.str("\\n"));\n                    asm.call(exact_plan::Stdlib::Join);',
        'attribute_fragment(&mut asm,b"nJ",0,self.b.str("\\n").0,0);')
    code+=(here/'publish_rows.rs').read_text()
    if 'pub fn expressions_append(' in asm.read_text():
        code=code.replace('asm.attribute_append(', 'asm.expressions_append(')
    code=code.replace('self.handler(tag, event, control, a, scope, locals, handlers)?',
        'self.attribute_handler(selected as u32,tag,event,control,a,scope,locals,handlers)?')
    assert 'self.attribute_handler(selected as u32' in code
    attrs.write_text(code)
    code=path.read_text()
    code=code[:code.index("    if let Some(o) = outcome {")]+(here/"subject.rs").read_text()+code[code.index("/// Emit bytecode leaving"):]
    code=code[:code.index("    match pattern {")]+(here/"pattern_call.rs").read_text()+"\n"+code[code.index("/// Descriptor of one payload"):]
    start=code.index('    let MatchPattern::Variant {',code.index('pub(crate) fn resolve_arm_bindings'))
    code=code[:start]+(here/'bindings.rs').read_text()+'\n'+code[code.index('/// Emit bytecode leaving',start):]
    code=code[:code.index('        if arms.len() == 1 {')]+(here/'chain.rs').read_text()+'\n'+code[code.index("    #[allow(clippy::too_many_arguments)]",code.index("    fn match_region(")):]
    code=code[:code.index("    match source {")]+(here/"binding_call.rs").read_text()+"\n"+code[code.index("impl Lowerer"): ]
    code=code.replace('use crate::{err, expr','use crate::{expr')
    code=code[:code.index("/// Count unshadowed reads")]+(here/"reads.rs").read_text()
    code+='\n'+(here/"pattern_adapter.rs").read_text()
    if 'pub fn expressions_append(' in asm.read_text():
        code=code.replace('asm.attribute_append(', 'asm.expressions_append(')
    path.write_text(code)
def probes(lower):
    if 'cl_routes_guard_names(' not in (lower/'routes.rs').read_text():
        with (lower/'routes.rs').open('a') as f:
            f.write("""
#[cfg(test)]
pub(crate) fn attribute_guard_names(file:&File, cond:&Expr)->Vec<u8>{
    let mut result=crate::attribute_projection::Stream::new();
    for name in contract_syntax::inline::routes::guard_root_resources(file,cond){
        result.push(&name,&Expr::Ident(String::new(),contract_syntax::Span::default()));
    }
    result.data
}
""")
    with (lower/'attrs.rs').open('a') as f:
        f.write("\n#[cfg(test)] pub(crate) fn attribute_drag(l:&mut Lowerer<'_>,s:contract_syntax::Span,ty:&Ty,asm:&mut Asm,d:&mut u16)->Result<(),LowerError>{l.encode_drag_list(\"files\",s,ty,asm,d)}\n")
        f.write('\n#[cfg(test)] pub(crate) fn attribute_geometry(a:&Attr)->Option<(Expr,Expr)>{lift_geometry(a)}\n')
    scoped='cl_attributes_subject(' in (lower/'match_view.rs').read_text()
    with (lower/'match_view.rs').open('a') as f:
        f.write("""
#[cfg(test)]
pub(crate) fn attribute_lookup<'a>(scope:&'a Scope,name:&str)->Option<(u32,u32,&'a Ty)>{
""" + ("""
    crate::attribute_scope::resolve(scope,Some(name),None).map(|r|(r.kind,r.index,r.ty))
""" if scoped else """
    let (r,t)=scope.lookup(name)?;
    let (kind,i)=match r{
        Ref::Slot(i)=>(0,i),Ref::Derive(i)=>(1,i),Ref::Resource(i)=>(2,i),
        Ref::Mutation(i)=>(3,i),Ref::Action(i)=>(4,i),Ref::Prop(i)=>(5,i),
        Ref::Param(i)=>(6,i),Ref::Item(i)=>(7,i),Ref::Index(i)=>(8,i),
        Ref::Bound(i)=>(9,i),Ref::Local(i)=>(10,i),
    };
    Some((kind,i,t))
""")+"}\n")
        f.write('\n#[cfg(test)] pub(crate) fn attribute_reads(nodes:&[Node],name:&str)->usize{count_ident_reads_in_nodes(nodes,name)}\n')
    routes=lower/'routes.rs'
    code=routes.read_text()
    start=code.index('        for (i, part) in parts.iter().enumerate()',code.index('    pub(crate) fn compile_path('))
    project_pieces=''
    if 'cl_ffi::cl_routes_expand(' in code:
        project_pieces='''        let rows: Vec<u32>=parts.iter().flat_map(|part| {
            let kind=match part {PathPart::Text(_)=>0,PathPart::Segment(_)=>1,PathPart::Query(_)=>2};
            [kind,0,0]
        }).collect();
        let pieces=rows.as_slice();
'''
    with routes.open('a') as f:
        # Exercise the real path emission loop with the checked expansion supplied.
        f.write('''\n#[cfg(test)] impl Lowerer<'_>{
    pub(crate) fn attribute_path(&mut self, asm:&mut exact_plan::asm::Asm, parts:&[contract_types::routes::PathPart<'_>], scope:&Scope, locals:&mut u16)->Result<Ty,LowerError>{
        use contract_types::routes::PathPart;
        use exact_plan::{Opcode, Stdlib};
''' + project_pieces + code[start:code.index('        Ok(Ty::String)',start)] + '        Ok(Ty::String)\n    }\n}\n')
        f.write('''
#[cfg(test)]
pub(crate) fn attribute_tabs(nodes:&[Node])->(Vec<Expr>,bool){linked_tabs(nodes)}
#[cfg(test)]
pub(crate) fn attribute_policy(row:&contract_syntax::RouteDecl)->Result<(exact_plan::RenderPolicy,exact_plan::ActivatePolicy,exact_plan::PaintPolicy),LowerError>{route_policy(row)}
''')
    handlers=lower/'handlers.rs'
    if 'fn argument_name(' not in handlers.read_text():
        with handlers.open('a') as f:
            f.write('\n#[cfg(test)] pub(crate) fn argument_name(i:usize)->String {format!("arg{i}")}\n')
            f.write('\n#[cfg(test)] pub(crate) fn event_wire(name:&str)->Option<u8>{ EventKind::from_name(name).map(|k|k as u8) }\n')
    # Keep the real action, payload and view from the lower regression.
    fixture=(lower.parent/'tests/llp1245_regressions.rs').read_text()
    fixture=fixture.split('fn virtualized_reorderdrop_refuses_non_string_row_keys()',1)[1]
    fixture=fixture[fixture.index('    let src = '):fixture.index('    let errors =')]
    cases=lower/'attribute_cases.rs'
    code=cases.read_text()
    if 'fn real_action' not in code:
        cases.write_text(code+"\nfn real_action()->&'static str{\n"+fixture+'    src\n}\n')
    lib=lower/'lib.rs'
    code=lib.read_text()
    init='    let mut l = Lowerer {'
    assert code.count(init)==1
    code=code.replace(init,'    #[cfg(test)] let types=&crate::attribute_cases::path_types(types);\n'+init)
    marker='    l.sharing.root_scope = scope.clone();'
    assert code.count(marker)==1
    lib.write_text(code.replace(marker,marker+'\n    #[cfg(test)] crate::attribute_cases::observe(l,&scope);'))

