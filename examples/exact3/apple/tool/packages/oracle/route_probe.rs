use std::collections::{BTreeMap,BTreeSet};
mod bridge {
    include!("packages.rs");
    FRAMES
    BRIDGE
}
macro_rules! model {
    () => {
        pub mod local {
            #[derive(Default)]
            pub struct Packages {
                pub routes:std::collections::BTreeMap<String,String>,
                pub callbacks:std::collections::BTreeSet<String>,
            }
        }
    }
}
mod stock {
    model!();
    pub mod writer {
        SOURCE
        pub fn apply(p:&Packages,separate:bool)->String{mapper(&p.routes,&p.callbacks,separate)}
    }
    pub fn render(p:&local::Packages,m:bool,split:bool)->(Option<String>,String){
        let mut reg=String::new();
        (p.route_source(m,split.then_some(&mut reg)),reg)
    }
}
mod port {
    use super::bridge;
    model!();
    pub mod writer {
        ADAPTER
        pub fn apply(p:&Packages,separate:bool)->String{mapper(&p.routes,&p.callbacks,separate)}
    }
    pub fn render(p:&local::Packages,m:bool,split:bool)->(Option<String>,String){
        let mut reg=String::new();
        (p.route_source(m,split.then_some(&mut reg)),reg)
    }
}
fn main(){
    let mut state=1024u32;
    let mut count=0;
    for index in 0..1_000_000 {
        let mut draw=||{state=state.wrapping_mul(1664525).wrapping_add(1013904223);state};
        let mut routes=BTreeMap::new();
        let mut callbacks=BTreeSet::new();
        for j in 0..index%4{
            let id=format!("app{j}");
            let mut path=format!("/{}/%s",draw());
            for _ in 0..draw()%9{
                match draw()%7{
                    0=>path.push(char::from((draw()%32) as u8)),
                    1=>path.push('\\'),
                    2=>path.push('"'),
                    3=>path.push_str("%s"),
                    4=>path.push_str("🌐"),
                    5=>path.push_str("\u{200e}\u{a0}"),
                    _=>path.push_str("{}"),
                }
            }
            if index%997==1 {path.push_str(&"x".repeat(1024));}
            routes.insert(id,path);
        }
        for _ in 0..(index/4)%3{callbacks.insert(format!("app{}",draw()%4));}
        let k=port::local::Packages{routes:routes.clone(),callbacks:callbacks.clone()};
        let r=stock::local::Packages{routes,callbacks};
        assert_eq!(r.url_schemes(),k.url_schemes(),"schemes {index}");
        for flag in [false,true]{
            assert_eq!(stock::writer::apply(&r,flag),port::writer::apply(&k,flag),"mapper {index} {:?}",r.routes);
            for split in [false,true]{
                assert_eq!(stock::render(&r,flag,split),port::render(&k,flag,split),"render {index} {:?}",r.routes);
            }
        }
        count+=1;
    }
    println!("{count}");
}
