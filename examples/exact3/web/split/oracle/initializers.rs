#[test]
fn web_split_initializers() {
    let mut cases=vec![];
    for expr in ["null","true","3","'x'","3n","/re/","function(){}","()=>this","()=>arguments","()=>new.target",
                 "()=>thisπ","()=>αthis","()=>this$","()=>_arguments","()=>arguments1",
                 "`a`","`a${x}`","-3","+3","-x","new Map()","new Set()","new WeakMap()","new WeakSet()",
                 "new Set(x)","new Date()","new lib.Map()","[,,1]","[...a]","[x]","{x:1}","{[x]:1}","{x}",
                 "{...x}","{x:[{n:-3}, {}, [], new Map()]}","{x:[{n:open()}]}","new Map(1)"] {
        let source=format!("function f(){{const value={expr};}}");
        let a=oxc_allocator::Allocator::default();
        let p=oxc_parser::Parser::new(&a,&source,oxc_span::SourceType::mjs()).parse();
        assert!(p.diagnostics.is_empty(),"{expr} {:?}",p.diagnostics);
        let ast::Statement::FunctionDeclaration(f)=&p.program.body[0] else {panic!()};
        let ast::Statement::VariableDeclaration(d)=&f.body.as_ref().unwrap().statements[0] else {panic!()};
        let e=d.declarations[0].init.as_ref().unwrap();
        for bound in [BTreeSet::new(),BTreeSet::from(["Map"])] {
            let (store,rows)=initializer_rows(e,&source,&bound);
            let item=serde_json::json!(["initializer",store,rows,inert(e,&source,&bound) as u8]);
            if !cases.contains(&item) {cases.push(item)}
        }
    }
    std::fs::write(std::env::var("SPLIT_INITIALIZERS").unwrap(),serde_json::to_vec(&cases).unwrap()).unwrap();
}
