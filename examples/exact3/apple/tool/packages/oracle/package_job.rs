use super::{field,args,assert_call,emit,ffi};
use std::collections::{BTreeMap,BTreeSet};
struct Ref {package:usize}
struct Plan {modules:Vec<Ref>,views:Vec<Ref>,names:Vec<String>}
impl Plan {fn str(&self,i:usize)->&str{&self.names[i]}}
PLAN_BODY

#[derive(Default)]
struct Maps {purposes:BTreeMap<String,String>,routes:BTreeMap<String,String>,callbacks:BTreeSet<String>}
struct Access {purposes:BTreeMap<String,String>,schemes:BTreeSet<String>}
struct Context<'a>{sdk_name:&'a str}
fn strings(v:&[&str])->Vec<String>{v.iter().map(|s|s.to_string()).collect()}
fn loan(tag:u8,b:&[u8])->Vec<u8>{
    let mut v=vec![];
    field(&mut v,[&[tag][..],b].concat());
    v
}
fn check(index:usize,stress:bool,mode:u8,s:&[u8],want:&[u8]){
    if stress{assert_call(index,"job",mode,s,want,ffi::at_packages_job);}
    else{emit("job",mode,s,want);}
}
pub(super) fn compare(index:usize,k:usize,stress:bool){
    let mut names=vec![format!("local/item{k}"),"public".into(),"local".into(),"local/".into(),"Local/x".into()];
    names.rotate_left(k%5);
    let plan=Plan{names,modules:(0..k%4).map(|package|Ref{package}).collect(),views:(0..(k/5)%5).map(|n|Ref{package:4-n}).collect()};
    let mut modules=vec![];
    for r in &plan.modules{field(&mut modules,plan.str(r.package));}
    let mut s=vec![];field(&mut s,modules);
    for r in &plan.views{field(&mut s,plan.str(r.package));}
    check(index,stress,0,&s,&[u8::from(has_calls(&plan))+2*u8::from(has_views(&plan))]);

    let mut s=vec![];
    let name=format!("name{}",k/7);
    let which=k%5;
    let live=k%2==0;
    let requested=if which==4{format!("View.{name}")}else{name.clone()};
    field(&mut s,&requested);
    let mut product=loan(0,&[]).repeat(10);
    for i in 0..4{
        let row=if i==which {loan([15,16,17,20][i],&loan(1,name.as_bytes()))}else{vec![]};
        product.extend(loan(6,&row));
    }
    s.extend(loan(27,&product));
    let want=if live!=(which==2){" has an incompatible subscription mode".into()}
        else if live || which<2{String::new()}else if which==4{".".into()}else{format!(" does not provide {name}")};
    check(index,stress,1+live as u8,&s,want.as_bytes());

    let mut s=vec![];
    let ctx=Context{sdk_name:if k%3==0{"macosx"}else{"iphoneos"}};
    for item in ["out","cache","resources","sdk",ctx.sdk_name,"triple"]{field(&mut s,item);}
    let separate=k%2==0;
    let clipboard=k%5==0;
    let flags=vec!["-Osize".to_string(),format!("-I{k}")];
    args(&mut s,&flags);
    APPLICATION_FLAGS
    let mut want=vec![u8::from(ctx.sdk_name=="macosx"),clipboard as u8];
    args(&mut want,&app_flags);
    check(index,stress,4+clipboard as u8+2*separate as u8,&s,&want);

    let mut result=Maps::default();
    let mut columns:[Vec<u8>;12]=Default::default();
    let mode=16+(k%16) as u8;
    for id in ["chat","mail","café","app"]{
        field(&mut columns[6],id);field(&mut columns[6],&name);
        result.routes.insert(id.into(),name.clone());
    }
    for i in 0..k%4{
        let key=["camera","auth","camera"][i];
        let value=format!("v{i}/{k}");
        let scheme=["chat","mail","chat"][i];
        field(&mut columns[5],key);field(&mut columns[5],&value);
        field(&mut columns[7],scheme);
        let access=Access{purposes:BTreeMap::from([(key.to_string(),value)]),schemes:BTreeSet::from([scheme.into()])};
        ACCESS_BODY
    }
    RETAIN_BODY
    if mode&8!=0{field(&mut columns[4],b"one.swift");columns[11]=b"apple".to_vec();}
    if mode&4!=0{columns[9]=k.to_le_bytes().to_vec();}
    columns[8]=b"Package.resolved".to_vec();
    let mut data=vec![];
    for c in &columns{field(&mut data,c);}
    let mut out=vec![mode&1,u8::from(mode&10!=0)];
    for map in [result.purposes,result.routes]{
        let mut entries=vec![];
        for (key,value) in map{field(&mut entries,key);field(&mut entries,value);}
        field(&mut out,entries);
    }
    let mut schemes=vec![];
    for v in result.callbacks{field(&mut schemes,v);}
    field(&mut out,schemes);
    if mode&4!=0{field(&mut out,&columns[9]);}
    check(index,stress,mode,&data,&out);
}
