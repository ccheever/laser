#![allow(dead_code,unused_imports)]
use exact_game_core::{Game,Identity,Content,Sim};
use exact_game_save_check::Fixture;
use std::cell::RefCell;
thread_local!{static TRACE:RefCell<(u32,Vec<u8>)>=RefCell::new((0,vec![]));}
fn put(op:u32,status:u32,a:u64,b:u64,x:&[u8],y:&[u8],m:u64){
 TRACE.with_borrow_mut(|(n,v)|{
    if op==0{*n+=1;}
    v.push(op as u8);v.push(status as u8);
    for value in [a,b,m]{v.extend(value.to_le_bytes());}
    for bytes in [x,y]{v.extend((bytes.len() as u32).to_le_bytes());v.extend(bytes);}
 });
}
fn simple(op:u32,a:u64,b:u64){put(op,0,a,b,&[],&[],0)}
fn check<G:Game>(fs:&[Fixture<'_>],source:Option<&Content>)->Result<(),String>{
 let actual=exact_game_save_check::check::<G>(fs,source);
 let code=match &actual{
    Ok(())=>0,Err(s) if s.contains("ordinary load refused")=>101,
    Err(s) if s.contains("no kept save")=>102,
    Err(s) if s.contains("ordinary and reported")=>103,
    Err(s) if s.contains("load report differs")=>104,
    Err(s) if s.contains("continued hash")=>105,
    Err(s) if s.contains("resaved identity")=>106,
    Err(s) if s.contains("resaved world")=>107,_=>100,
 };
 simple(0,fs.len() as u64,0);
 'capture:{
    let mut ids=Vec::new();
    for f in fs{
        let Ok(id)=Sim::identity_of(f.save) else {put(1,1,0,0,&[],&[],0);break 'capture;};
        simple(1,id.logic,id.content);ids.push(id);
    }
    for id in G::registration().continued_identities(){
        simple(2,id.logic,id.content);
        if !ids.contains(&id){break 'capture;}
    }
    put(2,2,source.is_some() as u64,0,&[],&[],0);
    for (f,id) in fs.iter().zip(ids){
        let ordinary=match source{Some(c)=>Sim::load_with::<G>(f.save,c),None=>Sim::load::<G>(f.save)};
        let op=if source.is_some(){3}else{4};
        let Ok(s)=ordinary else{put(op,1,0,0,&[],&[],0);break;};
        simple(op,0,0);
        let (mut t,r)=Sim::load_reported_with::<G>(f.save,source).unwrap();
        simple(5,0,0);
        put(6,0,0,0,&s.save(),&t.save(),0);
        if s.save()!=t.save(){break;}
        simple(7,s.hash(),t.hash());
        if s.hash()!=t.hash(){break;}
        put(8,0,0,0,format!("{r:?}").as_bytes(),format!("{:?}",f.report).as_bytes(),0);
        if r!=f.report{break;}
        simple(9,0,0);
        (f.drive)(&mut t);
        simple(10,t.hash(),f.hash);
        if t.hash()!=f.hash{break;}
        let resaved=t.save();
        let target=G::registration().continuation_target(id);
        let dest=target.unwrap_or(id);
        put(11,if target.is_some(){0}else{2},dest.logic,dest.content,&[],&[],0);
        let next=Sim::identity_of(&resaved).unwrap();simple(12,next.logic,next.content);
        if next!=dest{break;}
        let (again,report)=Sim::load_reported_with::<G>(&resaved,source).unwrap();
        simple(13,0,0);
        put(14,if source.is_some(){3}else{0},again.hash(),f.hash,&[],&[],report.records.iter().map(|r|r.migrated).max().unwrap_or(0));
    }
 }
 simple(255,code,0);
 actual
}
include!(env!("HARVEST"));
fn main(){
 harness::run();migrations::run();
 TRACE.with_borrow(|(n,v)|println!("gsc_trace {n} {}",v.iter().map(|b|format!("{b:02x}")).collect::<String>()));
}
