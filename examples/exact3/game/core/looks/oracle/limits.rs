use exact_game_core::{data, Data, Publish, Publication};
include!("declaration.rs");
#[derive(Clone,Copy,Data)]
struct Wallet { coins: i64 }
#[derive(Clone,Data)]
struct Payload {
    #[data(owned)]
    items: Vec<u8>,
    #[data(owned)]
    text: String,
}
#[derive(Clone,Data)]
enum Panel { Empty, Open {first: Payload, last: Payload} }

fn check<T: Data>(key: &'static str, value: T) {
    let v=Publish::new(Publication::named(key),&value);
    let mut d=Declaration::default();
    d.emit(&T::shape(),"",0);
    let (path,n,cap,unit)=v.refusal().map_or(("-",0,0,4),|r|(&*r.0,r.1,r.2,r.3));
    let words=d.nodes.iter().map(|w|w.to_string()).collect::<Vec<_>>().join(",");
    let fields=d.fields.iter().map(|f| {
        let from=f.first as usize;
        std::str::from_utf8(&d.names[from..from+f.size as usize]).unwrap()
    }).collect::<Vec<_>>().join(",");
    let bytes=v.bytes().iter().map(|b|format!("{b:02x}")).collect::<String>();
    println!("P {words} [{fields}] {bytes} {path} {n} {cap} {unit}");
}
pub fn record(){
    for coins in [-9007199254740991,9007199254740991,i64::MIN,-9007199254740992,9007199254740992] {
        check("wallet",Wallet{coins});
    }
    for n in [9007199254740991u64,9007199254740992,u64::MAX] {check("unsigned",n);}
    let row=|i,n|Payload{items:vec![0;i],text:"x".repeat(n)};
    for (i,n) in [(256,4096),(257,0),(0,4097)] {check("hud",row(i,n));}
    check("panel",Panel::Empty);
    for n in [256,257] {check("panel",Panel::Open{first:row(256,0),last:row(n,0)});}
    check("position",[1f32,2.,3.,4.]);
    check("switch",[0f32;4]);
    check("switch",[0u32;4]);
    check("score",0f32);
    check("score",0u32);
    check("score",1u32);
    check("optional",Some(true));
    check("optional",None::<i16>);
}
