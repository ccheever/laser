#![allow(dead_code)]
use contract::CompileError;
use contract_syntax::{TypeExpr as T, Span, IdCarrier};
mod modules;
mod module_events;
mod shape_schema;
mod store;
use store::Doc;

fn hex(bytes:&[u8])->String {
    bytes.iter().map(|b|format!("{b:02x}")).collect()
}
fn emit(op:&str,d:&Doc,a:u32,b:u32,answer:&[u8]){
    let mut raw=vec![];
    for r in d.rows.chunks_exact(4){
        for x in [r[0],r[1],r[3]] {raw.extend(x.to_le_bytes());}
        let start=r[2] as usize;
        let end=start+r[3] as usize;
        match (r[0],r[1]) {
            (0,0)=>raw.extend(r[2].to_le_bytes()),
            (0,2)=>for x in &d.edges[start..end]{raw.extend((*x as u64).to_le_bytes());},
            _=>for x in &d.cells[start..end]{raw.extend(x.to_le_bytes());}
        }
    }
    println!("{op}\t{a}\t{b}\t{}\t{}\t{}",hex(&raw),hex(&d.bytes),hex(answer));
}
fn types()->Vec<T>{
    let s=Span::default();
    let input=include_str!("bounded.txt");
    let file=contract_syntax::parse(input).unwrap();
    let n=T::Named("number".into(),s);
    let list=T::List(Box::new(n.clone()),s);
    let mut all=vec![n.clone(), T::Named("string".into(),s),T::Named("Number".into(),s),
        T::Enum(vec!["é".into(),"B".into()],s),T::Enum(vec!["B".into(),"é".into()],s),
        T::Enum(vec!["é".into()],s), T::Enum(vec![],s),list.clone(),
        T::Option(Box::new(list),s),T::Option(Box::new(n.clone()),s),
        T::Id("Item".into(),IdCarrier::String,s),T::Id("N".into(),IdCarrier::Number,s),
        T::Infer(s),T::Action(None,s),T::Action(Some(vec![n]),s),
        file.shapes[0].fields[0].ty.clone()];
    let mut seed=1133u32;
    for _ in 0..8 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let t=Box::new(all[seed as usize % all.len()].clone());
        all.push(if seed&1==0 {T::List(t,s)}else{T::Option(t,s)});
    }
    all
}
fn main(){
    let all=types();
    for (i,t) in all.iter().enumerate(){
        for j in [i,(i+1)%all.len(),(i+2)%all.len()]{
            let mut d=Doc::default();
            let a=d.ty(t);
            let b=d.ty(&all[j]);
            emit("same",&d,a,b,&[modules::same(t,&all[j]) as u8]);
        }
    }
}
