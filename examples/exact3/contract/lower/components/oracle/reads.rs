fn read_events(e:&Expr,reader:&Scope,owner:&Scope)->Vec<u32>{
    use contract_types::Ref;
    fn pair(v:Option<(Ref,&Ty)>)->[u32;2]{
        match v.map(|x|x.0){
            None=>[0,0],
            Some(Ref::Slot(x))=>[1,x], Some(Ref::Derive(x))=>[2,x],
            Some(Ref::Resource(x))=>[3,x], Some(Ref::Mutation(x))=>[4,x],
            Some(Ref::Action(x))=>[5,x], Some(Ref::Prop(x))=>[6,x],
            Some(Ref::Param(x))=>[7,x], Some(Ref::Item(x))=>[8,x],
            Some(Ref::Index(x))=>[9,x], Some(Ref::Bound(x))=>[10,x],
            Some(Ref::Local(x))=>[11,x],
        }
    }
    fn emit<'a>(e:&'a Expr,r:&Scope,o:&Scope,ids:&mut BTreeMap<&'a str,u32>,out:&mut Vec<u32>){
        if let Expr::Ident(name,_)=e {
            let next=ids.len() as u32;
            out.extend([0,*ids.entry(name).or_insert(next)]);
            out.extend(pair(r.lookup(name)));
            out.extend(pair(o.lookup(name)));
        }
        for (child,binds) in e.scoped_operands(){
            for name in binds.iter(){
                let next=ids.len() as u32;
                out.extend([1,*ids.entry(name).or_insert(next),0,0,0,0]);
            }
            emit(child,r,o,ids,out);
            for _ in binds.iter(){out.extend([2,0,0,0,0,0]);}
        }
    }
    let mut out=Vec::new();
    emit(e,reader,owner,&mut BTreeMap::new(),&mut out);
    out
}
