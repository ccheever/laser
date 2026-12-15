fn hex(s: &[u8]) -> String {s.iter().map(|b|format!("{b:02x}")).collect()}
static SKIP:std::sync::OnceLock<String>=std::sync::OnceLock::new();
fn bypass(name:&str)->bool {SKIP.get().is_some_and(|s|s==name)}
fn make(r:&mut rng::Rng, depth:u32)->Value {
    match r.below(if depth==0 {6} else {9}) {
        0=>Value::Number(f64::from_bits(r.next_u64())),
        1=>Value::Bool(false),
        2=>Value::Bool(true),
        3=>{
            let mut s=String::new();
            for _ in 0..r.below(28) {
                let n=if r.chance(2,3) {r.below(128)} else {r.below(0x110000)};
                s.push(char::from_u32(n as u32).unwrap_or('🧊'));
            }
            Value::str(&s)
        }
        4=>Value::Unit,
        5=>Value::Option(None),
        6=>Value::some(make(r,depth-1)),
        7=>Value::list((0..r.below(4)).map(|_|make(r,depth-1)).collect()),
        _=>Value::record((0..r.below(4)).map(|_|make(r,depth-1)).collect()),
    }
}
fn check(v:&Value,seed:u64,print:bool){
    let s=stock::value(v);
    assert_eq!(value(v),s,"{v:?}");
    let h=stock::hash(seed,&s);
    assert_eq!(hash(seed,&s),h,"{seed} {s:?}");
    if print {println!("{} {} {seed} {h}",hex(&dt_tape(v)),hex(s.as_bytes()));}
}
fn main(){
    SKIP.set(std::env::args().nth(1).unwrap_or_default()).unwrap();
    let mut r=rng::Rng::new(5143);
    for b in [0,1,u64::MAX,1<<63,0x7ff0000000000000,0x7ff0000000000001,0x7fefffffffffffff,
              0xfff0000000000000,0xfff0000000001000,0x3ff0000000000000] {
        let n=f64::from_bits(b);
        assert_eq!(number(n),stock::number(n));
        check(&Value::Number(n),b,true);
    }
    for s in ["", " ", "name", "\r\n\t\\\"","é\u{7f}🧊", &(0..=127).map(char::from).collect::<String>()] {
        assert_eq!(quote(s),stock::quote(s));
        check(&Value::str(s),r.next_u64(),true);
    }
    check(&Value::record(vec![Value::list(vec![Value::some(Value::Unit),Value::Option(None)]),
        Value::record(vec![]),Value::Bool(false)]),0,true);
    let mut total=0usize;
    for i in 0..1_000_000 {
        let v=make(&mut r,4);
        check(&v,r.next_u64(),i<52);
        let x=f64::from_bits(r.next_u64());
        assert_eq!(number(x),stock::number(x),"{x:?}");
        let mut s=String::new();
        for _ in 0..r.below(32) {
            s.push(char::from_u32(r.below(256) as u32).unwrap());
        }
        assert_eq!(quote(&s),stock::quote(&s),"{s:?}");
        let b=r.next_u64();
        assert_eq!(hash(b,&s),stock::hash(b,&s),"{s:?}");
        total+=1;
    }
    println!("COUNT {total}");
}
