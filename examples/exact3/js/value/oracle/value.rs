use std::collections::BTreeMap;
fn part<'a>(s:&mut &'a[u8])->&'a[u8]{
    let n=u32::from_le_bytes(s[..4].try_into().unwrap())as usize;
    let a=&s[4..4+n];*s=&s[4+n..];a
}
fn main() {
    let data=std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    let mut s=&data[..];
    let mut name="";
    let mut counts=BTreeMap::new();
    let mut missed=BTreeMap::new();
    let mut failures=0;
    while !s.is_empty(){
        let op=s[0] as u32;s=&s[1..];
        let (a,b,w)=(part(&mut s),part(&mut s),part(&mut s));
        if op==0 {name=std::str::from_utf8(a).unwrap();continue}
        if !matches!(op,1..=6|8..=11|13..=16){*missed.entry(op).or_insert(0)+=1;continue}
        let n=counts.entry(op).or_insert(0);
        *n+=1;
        let result=k::jv_vector(op,a,b,w);
        if !matches!(result,Ok(true)){
            failures+=1;
            if failures<=8{eprintln!("{name} op {op} #{n} {result:?} a={:?} b={:?} expected={:?}", &a[..a.len().min(64)],String::from_utf8_lossy(&b[..b.len().min(80)]),String::from_utf8_lossy(&w[..w.len().min(90)]));}
        }
    }
    eprintln!("pending {missed:?} failures {failures}");
    println!("{counts:?}");
    assert_eq!(failures,0);
}
