"""Install only in the scratch overlay. Keep the existing builder's intern table."""
from pathlib import Path
adapter=Path(__file__).parent

def services(lower,s):
    for name in ['lib.rs','asserts.rs']:
        p=lower/name
        text=p.read_text().replace('    window_margin_themes: std::cell::OnceCell<Vec<exact_kernel_style::style::theme::Table>>,',"""    collection_generation: u32,
    collection_file: &'a contract_syntax::File,
    collection_shared: &'a [contract_syntax::Expr],""").replace('window_margin_themes: std::cell::OnceCell::new(),','collection_generation: crate::collection::collection_generation(), collection_file: file, collection_shared: &shared,')
        text=text.replace('origin.map(|origin| &mut origin.state)', 'origin.map(|origin| origin.lend())')
        p.write_text(text)
    types=lower.parents[1]/'types/src/lib.rs'
    if 'fn collection_frames(' not in types.read_text():
        with types.open('a') as f:
            f.write("""
impl Scope {
    /// Lend the lexical frames without performing a name lookup.
    pub fn collection_frames(&self) -> impl Iterator<Item=(bool,&[(String,Ref,Ty)])> {
        self.frames.iter().map(|f|(f.region,f.names.as_slice()))
    }
}
""")
    collection=lower.parents[2]/'plan/src/collection.rs'
    sites=collection.with_suffix('')/'write_sites.rs'
    if 'fn collection_install(' not in collection.read_text():
        with sites.open('a') as f:
            f.write("""
impl WriteSites {
    pub(super) fn collection_counts(&self, visits: usize, encodes: usize) {
        self.work.visits.store(visits, Relaxed);
        self.work.encodes.store(encodes, Relaxed);
    }
}
""")
        with collection.open('a') as f:
            f.write("""
impl CollectionPlan {
    /// Install the admitted Plan owner receipt without a second validation or encode.
    #[doc(hidden)]
    pub fn collection_install(plan: Plan, declaration: Declaration,
            paging: Option<Paging>, reply: &[u64;12]) -> Self {
        const NONE: u64=u32::MAX as u64;
        assert_eq!(reply[5],0);
        #[cfg(feature="account-work")]
        declaration.sites.collection_counts(reply[6] as usize,reply[7] as usize);
        Self {
            plan, declaration,
            account: match reply[1] {
                NONE => None, 0 => Some(AccountPartition::keep_sealed()), _ => unreachable!(),
            },
            projected: (reply[2]!=NONE).then(||(FieldsId(reply[2] as u32),reply[3]!=0)),
            paging: match reply[4] {
                NONE => None, 0 => Some(Box::new(paging.unwrap())), _ => unreachable!(),
            },
            classification: Classification::default(),
            #[cfg(feature="account-work")]
            account_work: AccountFrameWork {
                blocks: reply[8] as usize, frame_site_visits: reply[9] as usize,
                payload_bytes: reply[10] as usize, bytes: reply[11] as usize,
                ..Default::default()
            },
        }
    }
}
""")
    asm=lower.parents[2]/'plan/src/asm.rs'
    code=asm.read_text()
    if 'pub fn collection_append' not in code:
        asm.write_text(code+"""
impl Asm {
    /// Append the branch-free instruction emitted for a checked write argument.
    pub fn collection_append(&mut self,bytes:&[u8]) { self.w.bytes(bytes); }

    /// Consume the unfinished writer without emitting Return or resolving jumps.
    pub fn collection_parts(self) -> (Vec<u8>,Vec<u64>,Vec<u32>) {
        let positions=self.labels.into_iter().map(|p| p.map_or(0,|v|u64::from(v)+1)).collect();
        let patches=self.patches.into_iter().flat_map(|(at,label)|[
            u32::try_from(at).unwrap(),u32::try_from(label.0).unwrap()
        ]).collect();
        (self.w.into_vec(),positions,patches)
    }
}
""")
    builder=lower.parents[2]/'plan/src/builder.rs'
    code=builder.read_text()
    if 'pub fn collection_ranges' not in code:
        builder.write_text(code+"""
impl PlanBuilder {
    /// Borrow the current byte pool, including any resumed prefix.
    pub fn collection_pool(&self) -> &[u8] { &self.plan.code }
    /// Project the live spans without looking up the submitted body.
    pub fn collection_ranges(&self) -> Vec<u32> {
        self.bodies.values().flat_map(|v| [v.offset,v.len]).collect()
    }
    /// Apply the offset returned by the K interner.
    pub fn collection_install(&mut self, code: Code, bytes: Vec<u8>) {
        let start=code.offset as usize;
        assert_eq!(code.len as usize,bytes.len());
        if start==self.plan.code.len() {
            self.plan.code.to_mut().extend_from_slice(&bytes);
            assert!(self.bodies.insert(bytes,code).is_none());
        } else {
            assert_eq!(&self.plan.code[start..start+bytes.len()],bytes.as_slice());
        }
    }
}
""")
    def cut(a,b,value):
        nonlocal s
        start=s.index(a)
        end=s.index(b,start)
        s=s[:start]+value+'\n'+s[end:]
    cut('        let tables = self.window_margin_themes','        let mut modes=', '''        let tables=&self.collection_tables();''')
    s=s.replace('calc, metrics::Column, relative, scale,', 'calc, relative,')
    cut('        for (host, column) in scale::COLUMNS', '            let mut first=true;', """        for column in 0..5 {
            let mut name=[0;8];
            let Some(host)=collection_column(column,self.profile==super::Profile::Terminal,&mut name) else { continue };""")
    s=s.replace('self.fns.get(name).copied()', 'self.collection_function(name)')
    s=s.replace('self.typed_code(&attr.value, scope, locals)?','self.collection_code(&attr.value, scope, locals)?')
    s=s.replace('let (code, ty) = self.collection_code','let (code, ty, item) = self.collection_code').replace('let item=list_kind(&ty);','')
    cut('        bindings.push(super::prop_row(', '        Ok(())', '''        let mut out=[0;5];
        assert_eq!(k::cl_col_publish(item,exact_kernel_style::PropId::KeepMounted as u32,code.offset,code.len,collection_document::written(self.collection_generation,attr),self.collection_generation,self.b.collection_pool(),&mut out).unwrap(),1);
        assert_eq!(out[0],0);
        bindings.push(exact_plan::BindingsRow{kind:exact_plan::BindingKind::Prop,id:out[1] as u16,
            expr:exact_plan::Code{offset:out[2],len:out[3]},written:out[4]!=0});''')
    s=s.replace('Some((_, rows)) = self.class_rows(attrs).ok().flatten()', 'Some(rows) = self.collection_classes(attrs)')
    s=s.replace('self.class_rows(attrs).ok().flatten()', 'self.collection_classes(attrs)').replace('Some((_,mut expanded))','Some(mut expanded)')
    for name,scope in [('own',0),('expanded',1)]:
        fold=f'        self.fold_margin_templates(&mut {name});'
        s=s.replace(fold,f'        let order=visit_order(&{name},attrs.len(),{scope});\n'+fold)
        s=s.replace(f'self.collection_flow(&{name}, attrs.len(),',f'self.collection_flow(&{name}, &order,')
    s=s.replace('inline_count: usize,','order: &[u32],')
    cut('        let (inline, class) = attrs.split_at','            for (id, value) in super::shorthands::style_values', """        let mut sides=0u32;
        for &at in order {
            let a=&attrs[at as usize];""")
    cut('        let why = if value','        let value = written.map_or_else', """        let why = if reads_row { "reads the row or its index" } else { "is computed at run time" };""")
    s=s.replace('written: Option<&str>,\n        row_names: [Option<&str>; 2],','written: Option<&str>,\n        reads_row: bool,')
    cut('                let authored = self.margin_values', '                    let (root, uniform)', """                let candidate=self.margin_values.get(&a.span);
                let mut spans=vec![val_span.source_id,val_span.line,val_span.col,val_span.end_col];
                if let Some((s,_))=candidate{spans.extend([s.source_id,s.line,s.col,s.end_col]);}
                let names=super::origin::symbols(row_names.into_iter().chain(value.walk().filter_map(|e|match e{
                    Expr::Ident(n,_)=>Some(Some(n.as_str())),_=>None,
                })));
                let flags=k::cl_col_margin_source(u32::from(!container),at,&names,&spans).unwrap();
                assert!((4..8).contains(&flags));
                let authored=candidate.filter(|_|flags&1!=0);
                let written=authored.map(|(_,text)|text.as_ref());
                if let Err(why)=self.window_margin_value(&value,written,flags&2!=0){""")
    assert all(t not in s for t in ['self.fns.get','self.class_rows','self.typed_code','self.window_margin_themes'])
    import runpy
    document=runpy.run_path(str(adapter/'document.py'))['document']
    return s+document(adapter)+'\n'+(adapter/'session.rs').read_text()+'\n'+(adapter/'bodies.rs').read_text()+'\n'+(adapter/'loans.rs').read_text()
