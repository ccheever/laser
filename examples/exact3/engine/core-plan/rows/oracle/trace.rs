#![allow(dead_code)]
extern crate alloc;
use std::collections::{BTreeMap,BTreeSet};
use exact_plan::{Plan,SlotsId,Opcode,Value};
use exact_core::CoreFault;
use exact_core_eval::{Trap,Step,ResourcePart,equivalent};
use exact_core_data::projection;
use exact_core_regions::template::{Keyed,Kept as KeptTrait};
use serde_json::json;
mod native {include!("abi/rows.rs");}
mod index;
include!("private.rs");
include!("wrappers.rs");
include!("cohort_trace.rs");

// Only typed payloads not inspected by the original body are projected.
// Each kept identity occupies one leaf slot equal to its old position.
struct Kept {
    identity:String, slots:Vec<usize>, own:bool, item:Value, key:Value,
    key_bytes:usize, bytes:usize, nested:Vec<Nested>,
}
struct Nested { rows:Rows }
struct Rows {
    path:String, kept:Vec<Kept>, at:index::PositionMap, width:Option<usize>,
    duplicates:bool, positions:bool, bytes:usize, limit:usize, region:u32,
}
struct Patch {
    runs:Option<runs::RunPatch>, order:Option<Vec<String>>, kept:Vec<(String,Option<Kept>)>,
    replaced:Vec<String>, dropped:Vec<usize>, nested:Vec<(String,usize,Patch)>, bytes:usize,
}
struct Turn<'a>(&'a ());
enum Placed<T> { Delete(usize), Move{id:usize,to:u32}, Other(T) }
fn subtree(_: &Turn,slot:usize,dst:&mut Vec<usize>){dst.push(slot);}
struct Recurring<'a>(&'a Rows,std::cell::Cell<u64>);
impl Recurring<'_>{fn visit(&self){self.1.set(self.1.get()+1);}}
mod runs;
mod stage {use super::*;include!("stage.rs");}
fn kept(id:&str,i:usize)->Kept{
    Kept{identity:id.into(),slots:vec![i],own:true,key:Value::str(id),item:Value::str(id),
         key_bytes:id.len(),bytes:i+1,nested:vec![]}
}
fn rows(ids:&[&str],capacity:usize)->Rows{
    let mut list=Vec::with_capacity(capacity);
    let mut at=index::PositionMap::default();
    for (i,id) in ids.iter().enumerate(){list.push(kept(id,i));at.insert(*id,i);}
    Rows{path:"/0".into(),at,kept:list,width:Some(1),duplicates:false,positions:false,
         bytes:ids.len()*(ids.len()+1)/2,limit:100,region:1}
}
fn patch()->Patch{
    Patch{runs:None,order:None,kept:vec![],replaced:vec![],dropped:vec![],nested:vec![],bytes:0}
}
fn packed(r:&[(usize,usize,usize)])->Vec<usize>{r.iter().flat_map(|&(a,b,c)|[a,b,c]).collect()}
fn structure(old:&[&str],new:&[&str],cap:usize,compact:bool){
    let r=rows(old,cap);
    let mut p=patch();
    let tracker=Recurring(&r,Default::default());
    let mut surviving=vec![];
    let mut changes=vec![];
    let mut facts=vec![];
    let mut before=vec![];
    for (i,&id) in new.iter().enumerate(){
        let j=r.at.get(id).copied();
        before.push(j);
        if compact && i%3!=1 && j.is_some(){surviving.push((j.unwrap(),i,1));}
        else {
            changes.push((i,Keyed{identity:id.into(),key:Value::str(id),item:Value::str(id),bytes:id.len(),own:true}));
            facts.extend([i,j.unwrap_or(u32::MAX as usize)]);
        }
    }
    let (ops,placed)=r.structure_runs(&Turn(&()),&surviving,new.len(),&changes,&tracker,&mut p);
    let runs=p.runs.as_ref().unwrap();
    let mut flags=vec![1u8;runs.runs.len()];
    let mut edits=vec![];
    let mut moves=placed.iter();
    for op in ops{
        match op{
            Placed::Delete(id)=>edits.extend([1,id,0,0]),
            Placed::Move{id,to}=>{
                let (at,Placed::Move{id:j,to:k})=moves.next().unwrap() else{panic!()};
                assert_eq!((*j,*k as usize),(id,*at));
                edits.extend([2,id,to as usize,*at]);
            }
            _=>panic!(),
        }
    }
    assert!(moves.next().is_none());
    for (to,_) in placed{
        let i=runs.runs.iter().position(|&(_,b,n)|b<=to&&to<b+n).unwrap();
        flags[i]=0;
    }
    let inserts:Vec<_>=runs.inserted.iter().flat_map(|(i,k)|[*i,changes.iter().position(|(_,a)|&a.identity==k).unwrap()]).collect();
    let identities:Vec<_>=runs.identities(&r.kept).into_iter().map(|id|r.at.get(id).copied().unwrap_or_else(||old.len()+runs.inserted.iter().position(|(_,k)|k==id).unwrap())).collect();
    let mapped:Vec<_>=(0..=old.len()).map(|i|runs.map_old(i).map_or(0,|p|p+1)).collect();
    let indices:Vec<_>=new.iter().map(|id|runs.index_of(id,&r.at).unwrap()).collect();
    for (_,k) in &runs.inserted{p.kept.push((k.clone(),Some(kept(k,0))));}
    if std::env::args().nth(1).as_deref()==Some("transfers"){
        for (i,k) in changes.iter().rev(){
            if i%2==0 && r.at.get(&k.identity).is_some(){p.kept.push((k.identity.clone(),Some(kept(&k.identity,0))));}
        }
        adapted::compare(&r,&surviving,&changes,&p,&edits,tracker.1.get());
        check_patch(&r,runs,&surviving,&changes,&facts,&inserts,tracker.1.get(),&edits,new);
        stage::check_transfers(&r,&p);
        return
    }
    let strategy=stage::strategy(&r,&p);
    let lis=increasing(&before);
    println!("{}",json!(["runs",old.len(),new.len(),cap,packed(&surviving),facts,packed(&runs.runs),inserts,p.dropped,flags,tracker.1.get(),identities,mapped,indices,strategy,before.iter().map(|i|i.unwrap_or(u32::MAX as usize)).collect::<Vec<_>>(),lis,edits]));
}
fn feeds()->Vec<Plan>{
    include!("feed.rs")
}
fn scan(p:&Plan,code:&[u8],deriving:u32,n:usize,print:bool){
    let mut step=exact_core_eval::lower(&[40]).unwrap().pop().unwrap();
    step.operand=u64::MAX;
    let mut steps=vec![step;n];
    lengths(p,code,&mut steps,deriving);
    let changes:Vec<u32>=steps.iter().enumerate().filter(|(_,s)|s.operand!=u64::MAX)
        .flat_map(|(i,s)|[i as u32,(s.operand>>32) as u32,s.operand as u32]).collect();
    let mut actual=vec![0;3*n];
    let want:Vec<_>=(0..p.derives.len()).flat_map(|i|exact_plan::bytecode::page_derive(p,i)
        .map_or([u32::MAX,0],|v|[v.resource as u32,v.field as u32])).collect();
    let (rows,pool,pages,resources,types,fields)=cd_projection(p);
    let mut flats=vec![0;want.len()];
    assert!(native::cp_rows_projections(&rows,&pool,&pages,&resources,&types,&fields,0,&mut flats).unwrap());
    assert_eq!(flats,want);
    let count=native::cp_rows_lengths(code,p.slots.len() as u32,deriving,n as u32,&pages,&flats,&mut actual).unwrap();
    assert_eq!(changes,&actual[..3*count as usize],"{code:?}");
    let mut reader=exact_plan::bytes::Reader::new(code);
    let mut index=false;
    while !reader.is_empty() && !index {
        match exact_core_eval::instruction(&mut reader) {
            Ok((op,_))=>index=op==Opcode::LoadIndex,
            Err(_)=>break,
        }
    }
    assert_eq!(native::cp_rows_reads_index(code),Ok(index),"{code:?}");
    let own=exact_core_regions::template::delivered::own(code);
    assert_eq!(native::cp_rows_appended(true,true,true,true,false,false,code),Ok(u32::from(own)),"{code:?}");
    if print{println!("{}",json!(["code",code,p.slots.len(),deriving,n,pages,flats,changes,index,own]));}
}
fn main(){
    if std::env::args().nth(1).as_deref()==Some("transfers"){
        check_recurring();
        adapted::wide();
        let mut state=12345u32;
        let mut next=||{state=state.wrapping_mul(1664525).wrapping_add(1013904223);(state>>9) as usize};
        let all=["","b","é","a/b","d","f","g","h","i","j","x","y"];
        let mut compared=0;
        for i in 0..4096{
            let mut ids=all;
            if i%4!=0 {for j in 1..ids.len(){ids.swap(j,next()%(j+1));}}
            let old=next()%10;
            structure(&all[..old],&ids[..next()%13],old+next()%5,i%2==0);
            compared+=1;
        }
        println!("{compared}");return
    }
    if std::env::args().nth(1).as_deref()==Some("groups"){println!("{}",check_groups());return}
    let plans=feeds();
    let page=&plans[0];
    if std::env::args().nth(1).is_some(){
        let (p,index,projected)=plans.iter().find_map(|p|(0..p.derives.len()).find_map(|i|
            exact_plan::bytecode::page_derive(p,i).map(|view|(p,i,view)))).unwrap();
        let (rows,_,pages,resources,types,fields)=cd_projection(p);
        let mut row=rows[index*5..index*5+5].to_vec();
        row[0]=0;
        let original=p.code(p.derives[index].body);
        let mut body=Vec::new();
        let mut accepted=0;
        let mut seed=0x6132fc90u32;
        let mut tags=[false;256];
        let mut tested=0;
        for i in 0..1_000_000 {
            let mut data=[0u8;32];
            for v in &mut data {seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);*v=(seed>>24) as u8;}
            data[0]=((i/4)%256) as u8;
            if i%4==0 {data[0..7].copy_from_slice(&[8,0,0,0,0,33,2]);}
            if i%4==1 {data[0..7].copy_from_slice(&[7,0,0,0,0,33,2]);}
            let bits=[0_u64,1,1<<63,0x7ff0000000000000,0xfff0000000000000,0x7ff8000000000001,0x7ff8000000000002];
            let left=if i<49 {bits[i/7]} else {u64::from_le_bytes(data[8..16].try_into().unwrap())};
            let right=if i<49 {bits[i%7]} else if i%2==0 {left} else {u64::from_le_bytes(data[16..24].try_into().unwrap())};
            let same=identical(&Value::Number(f64::from_bits(left)),&Value::Number(f64::from_bits(right)));
            assert_eq!(native::cp_rows_identical(0,0,left,right,&[],&[]).unwrap(),same,"{left:x} {right:x}");
            let a=Value::Number(f64::from_bits(left));
            let b=Value::Number(f64::from_bits(right));
            assert_eq!(native::cp_rows_key_equal(&key_wire(&a),&key_wire(&b)).unwrap(),equivalent(&a,&b));
            batches::compare(&a,&b,i);
            let nested=|mut v:Value|{
                for j in 0..data[7]%6 {
                    v=match j%3{
                        0=>Value::some(v),
                        1=>Value::record(vec![Value::Bool(true),v]),
                        _=>Value::list(vec![v]),
                    };
                }
                v
            };
            let (a,b)=(nested(a),nested(b));
            if i%16==0{
                batches::compare(&a,&b,i);
                let text=String::from_utf8_lossy(&data[..i%33]);
                batches::compare(&Value::str(&text),&Value::Bool(i%32==0),i);
            }
            assert_eq!(native::cp_rows_key_equal(&key_wire(&a),&key_wire(&b)).unwrap(),equivalent(&a,&b),"{left:x} {right:x}");
            let code=&data[..(seed%33) as usize];
            body.clear();
            body.extend_from_slice(original);
            let at=seed as usize%body.len();
            match i%6{
                0=>body[at]=(i/6) as u8,
                1=>body.truncate(at),
                2=>body.extend_from_slice(code),
                3=>body[1..5].copy_from_slice(&seed.to_le_bytes()),
                4=>{body.clear();body.extend_from_slice(code);},
                _=>{}
            }
            row[1]=body.len() as u32;
            let expected=exact_plan::bytecode::page_projection(p,&body).filter(|v|v.item==projected.item);
            let mut flat=[0;2];
            assert!(native::cp_rows_projections(&row,&body,&pages,&resources,&types,&fields,0,&mut flat).unwrap(),"{body:?}");
            assert_eq!(flat,expected.map_or([u32::MAX,0],|v|[v.resource as u32,v.field as u32]),"{body:?}");
            accepted+=usize::from(expected.is_some());
            if let Some(tag)=code.first(){tags[*tag as usize]=true;}
            scan(page,code,seed,8,false);
            let text=String::from_utf8_lossy(code);
            let mut dst=[0;160];
            let encoded=native::cp_rows_address(b"/0",text.as_bytes(),&mut dst).unwrap();
            assert_eq!(prefix("/0",&text).as_bytes(),&dst[..encoded as usize],"{code:?}");
            tested+=1;
            let mut s=String::from("/0:");
            s.push_str(&format!("{}:",(seed%40)));
            s.push_str(&text);
            if i%5==1{s.push_str("/tail");}
            let got=native::cp_rows_owner(b"/0",s.as_bytes()).unwrap();
            let want=owner("/0",&s);
            assert_eq!(want,(got!=0).then(||{let at=(got>>32) as usize;&s[at..at+got as u32 as usize]}),"{s:?}");
        }
        assert!(accepted>0 && accepted<tested);
        assert!(tags.iter().all(|t|*t));
        println!("{tested}");
        return
    }
    for p in &plans {
        p.each_code(&mut |c|scan(p,p.code(c),0,24,true));
        for i in 0..=p.derives.len(){
            let view=exact_plan::bytecode::page_derive(p,i);
            let want=alias(p,i).map_or(0,|s|s.0 as u64+1);
            println!("{}",json!(["alias",p.slots.len(),view.as_ref().map_or(0,|v|v.resource),view.is_some(),want]));
        }
    }
    for code in [&[8,0,0,0,0,33,2][..],&[7,0,0,0,0,33,2],&[7,1,0,0,0,33,2],&[48,10,0,0,0,8,0,0,0,0,33,2],&[49,10,0,0,0,7,0,0,0,0,33,2],&[8],&[8,0,0,0,0,33],&[8,0,0,0,0,33,1],&[47,0,0],&[255,47,0,0]]{
        scan(page,code,0,4,true);
    }
    for key in ["","a","a/b","a:1","é","𐀀","1234567890","ab\0cd"]{
        let a=prefix("/0",key);
        println!("{}",json!(["address",key.as_bytes(),a.as_bytes()]));
        for v in [a.clone(),a.clone()+"/tail",a+"x"]{
            let result=owner("/0",&v).map_or(0,|s|((s.as_ptr() as usize-v.as_ptr() as usize) as u64)<<32|s.len() as u64);
            println!("{}",json!(["owner",v.as_bytes(),result]));
        }
    }
    for v in ["/0","/0:","/0::","/0:0:","/0:+1:x","/0:0001:a","/0:-1:a","/0:1:é","/0:4294967296:","/0:1","/0:2:a","/1:1:a","/0:1x:a"]{
        let result=owner("/0",v).map_or(0,|s|((s.as_ptr() as usize-v.as_ptr() as usize) as u64)<<32|s.len() as u64);
        println!("{}",json!(["owner",v.as_bytes(),result]));
    }
    let (lists,walk)=include!("walk.rs");
    let names=|list:&[&str]| list.iter().enumerate().map(|(i,&s)|format!("{s}{}",list[..i].iter().filter(|&&k|k==s).count())).collect::<Vec<_>>();
    let mut old=names(lists[0]);
    for i in walk{
        let new=names(lists[i]);
        structure(&old.iter().map(String::as_str).collect::<Vec<_>>(),&new.iter().map(String::as_str).collect::<Vec<_>>(),old.len(),true);
        old=new;
    }
    for cap in [3,4,10] {structure(&["a","b","c"],&["a","b","c","d"],cap,false);}
    structure(&["a","b","c"],&["a","b"],3,false);
    structure(&[],&[],0,false);
    for &(before,after,limit) in &[(0,1,7),(1,5,10),(1,6,10),(5,0,1),(7,0,10),(0,usize::MAX,10)]{
        let mut r=rows(&["k"],1);r.bytes=6;r.limit=limit;r.kept[0].bytes=before;
        let mut p=patch();
        let mut k=kept("k",0);k.bytes=after;
        p.kept.push(("k".to_owned(),Some(k)));
        let status=match r.recharge(&mut p){Ok(_)=>0,Err(Failure::Fault(_))=>1,Err(Failure::Trap(_))=>2};
        println!("{}",json!(["charge",before,after,limit,status,p.bytes]));
    }
}
