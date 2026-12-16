use contract_syntax::migrate as stock;
use adapted::migrate as port;
use std::hint::black_box;

fn cases() -> Vec<String> {
    include_str!("calls").lines().map(|row|{
        let h=row.split('\t').nth(1).unwrap();
        let b=(0..h.len()).step_by(2).map(|i|u8::from_str_radix(&h[i..i+2],16).unwrap()).collect();
        String::from_utf8(b).unwrap()
    }).collect()
}

fn check(s: &str) -> bool {
    let before=stock::migrate(s).map_err(|e| format!("{e:?}"));
    let after=port::migrate(s).map_err(|e| format!("{e:?}"));
    if before!=after || stock::retired_edits(s)!=port::retired_edits(s) {
        eprintln!("input {s:?}\nstock {before:?}\nadapter {after:?}");
        return false
    }
    true
}

fn verify(inputs: &[String]) -> bool {
    for row in include_str!("ids").lines(){
        let id=row.split('\t').next().unwrap();
        if stock::is_retired(id)!=port::is_retired(id) || stock::is_slate_legacy(id)!=port::is_slate_legacy(id){return false}
    }
    inputs.iter().all(|s|check(s))
}

fn generate() {
    let mut seed=0x42f592a9u32;
    let mut n=0;
    for i in 0..1_000_000 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let x=seed as usize;
        let eol=["\n","\r\n"][x%2];
        let mut s=match i%64 {
            0..=3=>{
                let style=["none","plain","grouped","inset-grouped","sidebar"][(x>>6)%5];
                let appearance=["\"auto\"","\"none\"","choice","`auto`","(\"auto\")"][(x>>10)%5];
                format!("component App:{eol}  view:{eol}    list(appearance={appearance}, listStyle=\"{style}\")")
            }
            4..=7=>{
                let scale=["1","2","\" none \"","none","\"3\"","\"bogus\"","0","1e-200"][(x>>11)%8];
                let factor=["0.75","0.1","(true ? 1 : 2)","1e-200"][(x>>6)%4];
                format!("component A{eol}  view{eol}    button scale={scale} -exact-press-scale={factor}")
            }
            8=>format!("fn f(n: string) -> number = length(n){eol}"),
            9=>format!("component A:{eol}  view:{eol}    text \"été\" color=(1 + ){eol}"),
            10=>format!("shape A{eol}  id: string{eol}"),
            11=>format!("component A{eol}  view{eol}    column{eol}      button -exact-press-color=\"red\"{eol}        text \"go\""),
            12=>format!("fn x(a: number) -> number = {}a{}", "(".repeat(x%16), ")".repeat(x%16)),
            13=>format!("{}{}", char::from_u32((x>>8) as u32%256).unwrap(),eol),
            14=>String::new(),
            _=>format!("// {seed:x} {}",char::from_u32((x>>16) as u32%128).unwrap()),
        };
        if x&256!=0 {s.push_str(eol);}
        if !check(&s) {std::process::exit(1)}
        let id=format!("syntax-legacy-{seed:x}");
        assert_eq!(stock::is_retired(&id),port::is_retired(&id));
        assert_eq!(stock::is_slate_legacy(&id),port::is_slate_legacy(&id));
        n+=1;
    }
    println!("{n}");
}

fn main(){
    let inputs=cases();
    let mode=std::env::args().nth(1).unwrap();
    match mode.as_str(){
        "verify"=>{if !verify(&inputs){std::process::exit(1)} println!("{}",inputs.len())},
        "generate"=>generate(),
        "stock"|"port"=>{
            let before=std::time::Instant::now();
            for _ in 0..10 {
                for s in &inputs {
                    if mode=="stock" {drop(black_box(stock::migrate(black_box(s))));}
                    else {drop(black_box(port::migrate(black_box(s))));}
                }
            }
            println!("{} {}",inputs.len()*10,before.elapsed().as_nanos());
        }
        _=>unreachable!()
    }
}
