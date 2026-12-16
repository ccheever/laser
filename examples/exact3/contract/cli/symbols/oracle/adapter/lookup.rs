fn lookup_packet<'a>(
    mode:u32, name:&str, component:Option<&str>, owner:Option<&str>,
    kinds:&[&str], rows:impl ExactSizeIterator<Item=(&'a str,&'a str,Option<&'a str>,Option<&'a str>)>,
) -> Pack {
    let mut p=Pack::default();
    p.word(mode);
    p.string(name);
    p.string(component.unwrap_or_default());
    p.string(owner.unwrap_or_default());
    p.count(kinds.len());
    p.count(rows.len());
    for k in kinds {p.string(k)}
    for (n,k,c,o) in rows {
        p.string(n);
        p.string(k);
        p.string(c.unwrap_or_default());
        p.string(o.unwrap_or_default());
    }
    p
}
impl Graph {
    fn query(&self, mode:u32, kinds:&[&str], name:&str, component:Option<&str>, owner:Option<&str>)->String {
        let rows=self.definitions[self.scope_first..].iter().map(|d|
            (d.name.as_str(),d.kind,d.component.as_deref(),d.owner.as_deref()));
        project(lookup_packet(mode,name,component,owner,kinds,rows),cli_k::cli_symbol_lookup)
    }
    fn unique(&self,kinds:&[&'static str],name:&str,component:Option<&str>,owner:Option<&str>)->Option<usize>{
        let row=self.query(0,kinds,name,component,owner);
        (!row.is_empty()).then(||self.scope_first+row.parse::<usize>().unwrap())
    }
    fn id(&mut self,name:&str,span:Span) {
        let rows=self.query(1,&[],name,None,None);
        for row in rows.split_terminator(',') {
            self.refer(span,self.scope_first+row.parse::<usize>().unwrap());
        }
    }
}
fn local_target(locals:&[(String,usize)],name:&str)->Option<usize>{
    let rows=locals.iter().map(|(n,_)|(n.as_str(),"local",None,None));
    let row=project(lookup_packet(2,name,None,None,&[],rows),cli_k::cli_symbol_lookup);
    (!row.is_empty()).then(||locals[row.parse::<usize>().unwrap()].1)
}
