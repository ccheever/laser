use crate::{k,txn,View,Design,At,Token};
impl Class{
    /// Class spelling.
    pub fn name(self)->&'static str{
        let name=crate::text(|d|k::forma_session_class(self==Class::Rebuild,d).unwrap());
        ["live","rebuild"].into_iter().find(|s|*s==name).unwrap()
    }
}
impl Retention{
    /// Extend root names.
    pub fn retain_native_params(&mut self,d:&Design)->std::collections::BTreeSet<String>{
        let s=txn::retention(d,self);
        let mut work=vec![0;512];let mut order=vec![0;64];
        let raw=crate::loan(|dst|{
            let n=k::forma_retain_native(&s,&mut work,&mut order,dst).unwrap();
            if n==u32::MAX{work.resize(work.len()*2,0);order.resize(order.len()*2,0)}
            n
        });
        let mut v=View(&raw);
        let mut keys=std::collections::BTreeSet::new();
        while !v.0.is_empty(){
            let key=v.text();self.words.insert(key.clone());keys.insert(key);
        }
        keys
    }
    /// Whether the plan keeps this declaration.
    pub fn keeps(&self,design:&Design,name:&str,role:Option<&str>,kind:crate::Kind)->bool{
        let d=Design{exports:design.exports.clone(),..Design::default()};
        k::forma_session_keeps(&txn::retention(&d,self),name.as_bytes(),role.is_some(),kind as u32).unwrap()
    }
}
pub(crate) fn file_diff(path:&str,a:&str,b:&str)->String{
    crate::text(|dst|k::forma_file_diff(path.as_bytes(),a.as_bytes(),b.as_bytes(),dst).unwrap())
}

#[derive(Default)]
struct Side{
    folding:Option<Folding>,
    profile:bool,
    keep:Vec<u8>,
    shape:Vec<u8>,
    packet:Vec<u8>
}
fn side(text:&str,app:Synthetic,vocab:&Vocab)->Side{
    let parsed=crate::parse(text).ok();
    let profile=parsed.as_ref().map(|d|txn::retention(d,&Retention::default())).unwrap_or_default();
    let mut out=Side{profile:k::forma_session_profile(&profile).unwrap(),..Side::default()};
    if let Some(design)=parsed{
        let d=crate::params::laid(&design,app.params);
        out.keep.resize(app.exprs.len(),0);
        let mut lines=vec![];
        let mut initial=true;
        loop{
            let s=txn::synthetic(app.exprs,&lines);
            let raw=crate::loan(|dst|k::forma_session_synthetic(&s,initial,&mut out.keep,dst).unwrap());
            let mut v=View(&raw);
            if v.word()==0{break}
            let mut checked=d.clone();
            while !v.0.is_empty(){
                let line=v.word();
                let at=|value|At{value,line,col:1};
                checked.tokens.push(Token{name:at(v.text()),value:at(v.text()),kind:None,whens:vec![],meta:vec![]});
            }
            match crate::check_design(checked,vocab){
                Ok(f)=>{out.folding=Some(f);break}
                Err(all)=>{initial=false;lines=all.into_iter().map(|d|d.line).collect()}
            }
        }
    }
    let mut retention=app.retention.cloned();
    if let (Some(r),Some(f))=(&mut retention,&out.folding){r.retain_native_params(&f.design);}
    out.packet=txn::session(out.folding.as_ref(),retention.as_ref(),vocab,app.exprs);
    let mut tmp=vec![0;256];
    out.shape=crate::loan(|dst|{
        let n=k::forma_session_shape(&out.packet,&mut tmp,dst).unwrap();
        if n==u32::MAX{tmp.resize(tmp.len()*2,0)}
        n
    });
    out
}
fn changes(out:&mut Planned,path:&str,a:&Side,b:&Side,app:bool){
    let mut tab=vec![0;512];
    let raw=crate::loan(|dst|{
        let n=k::forma_session_delta(&a.packet,&b.packet,app,&mut tab,dst).unwrap();
        if n==u32::MAX{tab.resize(tab.len()*2,0)}
        n
    });
    let mut v=View(&raw);
    let rebuild=k::forma_session_structure(out.class==Class::Rebuild,v.word()!=0,a.profile,b.profile,
        &a.keep,&b.keep,&a.shape,&b.shape,a.folding.is_some()&&b.folding.is_some()).unwrap();
    out.class=if rebuild{Class::Rebuild}else{Class::Live};
    while !v.0.is_empty(){
        let tag=v.word();let name=v.text();
        match tag{
            1=>out.changed.push((path.to_string(),name)),
            2=>{
                let token=v.word();
                let colors=(0..v.word()).map(|_|{
                    let i=v.word() as usize;
                    b.folding.as_ref().unwrap().tokens[token as usize-1].values[i].color().unwrap().clone()
                }).collect();
                out.synthetic.push((name,colors))
            }
            3=>out.values.push((name,(0..v.word()).map(|_|v.text()).collect())),
            _=>unreachable!()
        }
    }
}
fn ordered(pairs:&[(String,String)])->Vec<(String,String)>{
    let mut s=vec![];let mut spans=vec![];
    for (key,value) in pairs{
        spans.push(s.len() as u32);s.extend(key.as_bytes());spans.push(s.len() as u32);
        s.extend(value.as_bytes());spans.push(s.len() as u32)
    }
    let mut order=vec![0;pairs.len()];
    let n=k::forma_session_unique(&s,&spans,&mut order).unwrap();
    order[..n as usize].iter().map(|&i|pairs[i as usize].clone()).collect()
}
/// Plan a transaction using the edit and fold providers.
pub fn plan(files:&[(String,String)],ops:&[(String,Op)],vocab:&Vocab,undo:bool,synthetic:Synthetic)->Result<Planned,Refused>{
    let mut out=Planned{files:vec![],changed:vec![],class:Class::Live,diff:String::new(),synthetic:vec![],values:vec![]};
    let s=txn::paths(files,ops,synthetic.file);
    for (i,(path,text)) in files.iter().enumerate(){
        let raw=crate::loan(|dst|k::forma_session_file(&s,i as u32,undo,dst).unwrap());
        let mut v=View(&raw);let action=v.word();
        if action==0{continue}
        let mut mine=vec![];
        while !v.0.is_empty(){mine.push(ops[v.word() as usize].1.clone())}
        let app=action&4!=0;
        let opts=if app{synthetic}else{Synthetic::default()};
        let edit=match action&3{
            1=>edit::apply_all(text,&mine,vocab),
            2=>edit::apply_all_with(text,&mine,vocab,opts.params),
            3=>edit::undo(text,&mine,vocab),
            _=>unreachable!()
        }.map_err(|ds|ds.into_iter().map(|d|(path.clone(),d)).collect::<Refused>())?;
        if !k::forma_session_changed(text.as_bytes(),edit.text.as_bytes()).unwrap(){continue}
        let a=side(text,opts,vocab);let b=side(&edit.text,opts,vocab);
        changes(&mut out,path,&a,&b,app);
        out.diff.push_str(&file_diff(path,text,&edit.text));out.files.push((path.clone(),edit.text,edit.inverse));
    }
    let raw=crate::loan(|dst|k::forma_session_unknown(&s,dst).unwrap());
    if !raw.is_empty(){
        let mut v=View(&raw);let path=v.text();
        return Err(vec![(path,Diagnostic::new("forma-edit",String::from_utf8(v.0.to_vec()).unwrap(),1,1))])
    }
    out.changed=ordered(&out.changed);
    Ok(out)
}

impl Default for Synthetic<'_>{
    fn default()->Self{
        let mut refs=[u32::MAX;4];
        assert!(k::forma_synthetic_default(&mut refs).unwrap());
        Synthetic{
            file:[""][refs[0] as usize],
            exprs:[&[][..]][refs[1] as usize],
            retention:[None][refs[2] as usize],
            params:[&crate::params::NONE][refs[3] as usize],
        }
    }
}
