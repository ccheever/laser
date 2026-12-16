#[path="data.rs"] mod data;
#[path="development.rs"] mod development;
#[path="list.rs"] mod list;
fn main() {
    for (target,source) in [
        ("D","struct Bad<T>(T);"),("D","union Bad { v:u8 }"),
        ("D","#[data(retired=[1])] enum Bad{ X }"),
        ("D","struct Bad(#[data(retired=[4])] u32);"),
        ("D","struct Bad(#[data(unit=\"m\")] u32);"),
        ("D","#[data(retired=[1,1])] struct Bad;"),
        ("D","#[data(retired=[0])] struct Bad{field:u8}"),
        ("D","struct Bad(u8,#[data(tag=0)]u32);"),
        ("D","enum Bad{A,#[data(tag=0)]B}"),
        ("D","struct Bad(#[data(foo)]u32);"),
        ("D","struct Bad(#[hint(angle)] #[hint(colour)] u8);"),
        ("D","struct Bad(#[hint(0..1)] u8);"),
        ("D","struct Bad(#[hint(angle,colour)] u8);"),
        ("D","struct Bad(#[hint(step=1,step=2)] u8);"),
        ("D","struct Bad(#[hint(group=\"a\",group=\"b\")] u8);"),
        ("D","struct Bad(#[hint(0..=1,2..=3)] u8);"),
        ("D","struct Good(#[hint(0..=1,step=2,group=\"a\",angle)] u8);"),
        ("C","struct Bad;"),("C","enum Bad<T>{A(T)}"),("C","enum Good{A}"),
        ("L","weird: []"),("L","saved:[A],saved:[]"),("L","saved:[], saved:[A]"),
    ] {
        let tokens=source.parse().unwrap();
        let got=match target {"D"=>data::derive(tokens),"C"=>development::commands(tokens),_=>list::expand(tokens)};
        println!("{target}|{source}|{}",got.err().map(|e|e.to_string()).unwrap_or_default());
    }
    for ty in ["Vec","String","Cell","RefCell","UnsafeCell","OnceCell","Mutex","RwLock","u32"] {
        for owned in [false,true] {
            let attr=if owned {"#[data(owned)]"}else{""};
            let input=format!("struct T{{member:{ty}}}").replace("member:",&format!("{attr}member:"));
            let err=data::derive(input.parse().unwrap()).err();
            println!("H|{ty}|{owned}|{}",err.map(|e|e.to_string()).unwrap_or_default());
        }
    }
}
