fn theme_diagnostic(v:&mut View)->Diagnostic{
    let line=v.word();let col=v.word();let id=v.borrow();
    let literal=["forma-import-source","forma-value-depth","forma-value-size","forma-import-tuples"].into_iter().find(|x|*x==id).unwrap();
    Diagnostic::new(literal,v.text(),line,col)
}
fn theme_kind(name:&str)->Option<&'static str>{
    if name.is_empty(){return None}
    Some(["length","number","type","family","text-shadow","duration","easing","box-shadow"].into_iter().find(|x|*x==name).unwrap())
}
fn theme_report(v:&mut View)->Unmapped{
    Unmapped{block:v.text(),name:v.text(),value:v.text(),token:theme_optional(v),why:v.text()}
}
fn theme_reports(v:&mut View,out:&mut Vec<Unmapped>){
    while !v.0.is_empty(){out.push(theme_report(v))}
}
fn theme_sources(v:&mut View)->Vec<(String,Vec<Unmapped>)>{
    (0..v.word()).map(|_|(v.text(),(0..v.word()).map(|_|theme_report(v)).collect())).collect()
}
fn theme_optional(v:&mut View)->Option<String>{(v.word()!=0).then(||v.text())}

fn theme_offers(shad:bool,prefix:&str,d:&Design,vocab:&crate::Vocab,axes:&[(String,Vec<String>)],tokens:&[Mapped])->Vec<Offer>{
    let roles:Vec<_>=vocab.roles.iter().map(|r|(r.name.clone(),r.system)).collect();
    let role_bytes=crate::xwire::roles(&roles);
    let s=crate::xwire::packet(d,vocab,tokens,axes,&[],&[]);
    let mut tmp=vec![0;64+prefix.len()+d.tokens.len()+tokens.len()];
    let mut tab=vec![0;64+18*(d.tokens.len()+tokens.len())+role_bytes.len()];
    let mut work=vec![0;7*d.dials.len()+3];
    let raw=crate::loan(|dst|{
        let n=k::forma_theme_offers(&s,&role_bytes,prefix.as_bytes(),shad,&mut tmp,&mut tab,&mut work,dst).unwrap();
        if n==u32::MAX{tab.resize(tab.len()*2,0);tmp.resize(tmp.len()*2,0)}
        n
    });
    let mut out=vec![];let mut v=View(&raw);
    while !v.0.is_empty(){
        let role=v.text();let token=v.text();let note=v.text();
        let ops=(0..v.word()).map(|_|match v.word(){
            0=>Op::AddToken{name:role.clone(),kind:None,value:token.clone(),meta:vec![],whens:vec![],comment:None,before:None},
            1=>Op::SetToken{name:d.tokens[v.word() as usize].name.value.clone(),when:vec![],value:token.clone(),at:None,comment:None},
            2=>{let t=&d.tokens[v.word() as usize];Op::UnsetTokenWhen{name:t.name.value.clone(),when:t.whens[v.word() as usize].conds.clone()}},
            _=>unreachable!()
        }).collect();
        out.push(Offer{role,token,ops,note:(!note.is_empty()).then_some(note)})
    }
    let named=split_roles(d,&roles,tokens,&out);
    out.extend(named);
    out
}

fn theme_count(source:usize,colours:usize,other:usize,moved:usize,errors:&[Unmapped],shad:bool)->Result<Counted,Vec<Diagnostic>>{
    let mut b=vec![];
    for e in errors{b.extend((e.block.len() as u32).to_le_bytes());b.extend(e.block.as_bytes())}
    let pair=k::forma_theme_totals(&b,colours as u32,other as u32,moved as u32,shad).unwrap();
    counted(source,pair as u32 as usize,(pair>>32) as usize)
}
