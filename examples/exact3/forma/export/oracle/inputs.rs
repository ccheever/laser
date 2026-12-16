fn word(v:&mut Vec<u8>,n:usize){v.extend(u32::try_from(n).unwrap().to_le_bytes())}
fn field(v:&mut Vec<u8>,s:&[u8]){word(v,s.len());v.extend(s)}
fn record(op:usize,s:&[u8],x:&[u8],out:&[u8]){
    let mut v=vec![];
    word(&mut v,op);
    for a in [s,x,out] {field(&mut v,a)}
    for b in v {print!("{b:02x}")}
    println!()
}
fn named(s:&str)->Vec<u8>{
    let mut v=vec![];
    if let Some((modes,dark))=crate::export::sample_named(s){
        word(&mut v,1+usize::from(dark));
        for (a,b) in modes {field(&mut v,a.as_bytes());field(&mut v,b.as_bytes())}
    } else {word(&mut v,0)}
    v
}
pub fn harvest(){
    references();
    branches();
    narrow();
    propose();
    baselines();
    decisions();
    values();
    batches();
    marks_cases();
    mark_resolution();
    documents();
    colours();
    byte_colours();
    dtcg_colours();
    resolver();
    emitted();
    read_kinds();
    rendered_cases();
    kinds_operations();
    let names:&[&str]=include!("contexts.rs");
    for &s in names.iter().chain(["","light","dark","DARK","ligh","darker",", dark","=, light","x=, dark",
            "a=b=c, dark","foo, light","a=b,dark","a=b,  dark","a=b, ","a=b, bad, light","a=,=c, 😀=≠, light"].iter()){
        record(0,s.as_bytes(),&[],&named(s));
    }
    let mut seed=1717u32;
    for _ in 0..32 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let s=format!("v={}, k={}, {}",seed%42,seed>>12,["light","dark","day"][(seed%3) as usize]);
        record(0,s.as_bytes(),&[],&named(&s));
    }
}
