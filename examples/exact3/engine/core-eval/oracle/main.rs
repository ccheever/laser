mod k { include!(concat!(env!("S"),"/out/ce.rs")); }
use exact_core_eval::strings;
fn random(seed:&mut u64)->u32 {
    *seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    (*seed>>32) as u32
}
fn main(){
    strings_diff();
    let mut seed=41;
    for _ in 0..4096 {
        let mut word=|| (0..random(&mut seed)%16).map(|_| char::from_u32(random(&mut seed)%0x110000).unwrap_or('x')).collect::<String>();
        let (a,b)=(word(),word());
        assert_eq!(k::ce_order(a.as_bytes(),b.as_bytes()).unwrap(),strings::order(&a,&b) as i32);
    }
    println!("4096 order pairs");
}
fn strings_diff(){
    let mut seed=73;
    let mut buf=vec![0;1<<20];
    let mut ends=[0;64];
    for _ in 0..2048 {
        let mut word=|n| (0..random(&mut seed)%n).map(|_| ['a','b','é','😀','峰','$','\0'][(random(&mut seed)%7) as usize]).collect::<String>();
        let (a,b)=(word(24),word(4));
        let (s,t)=(a.as_bytes(),b.as_bytes());
        assert_eq!(k::ce_index_of(s,t).unwrap() as f64,strings::index_of(&a,&b));
        let want=strings::split(&a,&b);
        assert_eq!(k::ce_split(s,t,&mut buf,&mut ends).unwrap() as usize,want.len());
        let mut off=0;
        for (i,x) in want.iter().enumerate(){assert_eq!(&buf[off..ends[i] as usize],x.as_bytes());off=ends[i] as usize;}
        let x=(random(&mut seed)%100) as f64/2.-25.;
        let y=(random(&mut seed)%100) as f64/2.-25.;
        let n=k::ce_slice(s,x,y,&mut buf).unwrap();
        assert_eq!(&buf[..n as usize],strings::slice(&a,x,y).as_bytes());
        let repl=["$&","$`$'","-","$$","$'x$`","😀",""][(random(&mut seed)%7) as usize];
        let limit=random(&mut seed)%256;
        let n=k::ce_replace_all(s,t,repl.as_bytes(),limit as u64,&mut buf).unwrap();
        match strings::replace_all(&a,&b,repl,limit as usize){
          Ok(x)=>assert_eq!(&buf[..n as usize],x.as_bytes()),
          Err(_)=>assert_eq!(n,u32::MAX-1)
        }
    }
    let x="x".repeat(10000);
    assert_eq!(k::ce_replace_all(x.as_bytes(),b"",b"$`$'",1<<20,&mut buf).unwrap(),u32::MAX-1);
    assert!(strings::replace_all(&x,"","$`$'",1<<20).is_err());
    println!("2048 search/split/slice/replace tuples and quadratic refusal");
}
