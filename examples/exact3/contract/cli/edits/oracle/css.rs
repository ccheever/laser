use serde_json::json;
mod css {
    include!("original_css.rs");
    pub fn kind(k:Kind) -> u32 {
        use Kind::*;
        match k {
            Nothing=>0, Ident=>1, Function=>2,UrlOrBadUrl=>3,DelimMinus=>4,
            Number=>5,Percentage=>6,Dimension=>7,CDC=>8,OpenParen=>9,AtKeywordOrHash=>10,
            DelimHash=>11,DelimPercent=>12,DelimAt=>13,DelimDotOrPlus=>14,DelimAssorted=>15,
            DelimAsterisk=>16,DelimEquals=>17,DelimBar=>18,DashMatch=>19,DelimSlash=>20,SubstringMatch=>21,
            _=>22,
        }
    }
    pub fn ends(v:&Value) -> (u32,u32) { (kind(v.first),kind(v.last)) }
}

fn emit(s:&str,decl:bool,budget:usize){
    let mut left=budget;
    let mut scope=css::Scope::new();
    let mut entries=Vec::new();
    for (name,text) in [("--ink","#123456"),("--gap","12px"),("--n","5"),("--empty",""),("--é","red")] {
        let value=css::resolve(text,&[],false,&mut 100).unwrap();
        entries.push((name,text,css::ends(&value)));
        scope.insert(name,value);
    }
    let answer=match css::resolve(s,&[scope],decl,&mut left) {
        Ok(v)=>json!([0,v.text,left,v.changed,css::ends(&v),v.reads]),
        Err(e)=>json!([1,e,left,false,[0,0],[]]),
    };
    println!("{}",json!([s,decl,budget,entries,answer]));
}
fn main(){
    let fixture=include_str!(concat!(env!("CARGO_MANIFEST_DIR"),"/tests/it/migrate.rs"));
    for s in ["var(--ink)","var(--gap)","var(--ink, red)","var(--frozen)","VAR(--ink, var(--other))","calc(var(--gap) + 2px)","var(--n)px","var(--ink","/*rule*/ inherit","var(--good, var(--ink))","var(--exact-safe-area-inset-top)"]{
        assert!(fixture.contains(s));
        emit(s,false,16777216);
        emit(s,true,16777216);
    }
    for s in ["envx","var(--n)var(--empty)px","","red","VAR( --é )","var(--n)%","var(--n)123","var(--n).2","var(--n)-5px",
        "var(--n)var(--é)","var(--empty)","var(--n, var(bad))","var(--n, var(--n))",
        "var(--a, var(--n)) var(--bbb) var(--a)","var(--z) var(--a) var(--b)",
        "var(foo)","var(--)","var(1)","var()","var(--a x)","var(--n, [)","var(--n, )","var(--n, env(x))","var(--ink, var(--n)",
        "var(--n, var(123))","var(--missing,red)","a var(--é)(","attr(data-x)","ENV(safe-area-inset-top)",
        "env","iNiTiaL"," inherit  ","UNSET","revert","revert-layer /*hi*/","revert-layer x","inherit!",
        "foo('var(--n)')","[a]","{ x }","[","{","()","()]",")","[]","a{b[c]}","a{b[c)}",
        "1","1%","1em","1E+2","-1.2e-2em","5.45px","+.3","0","-","--", "3e-","@a","#a","#1","--9","--2x",
        "A","Z","a","z","_","é","0A","9Z","A0","A9","A_","-A","--a","@","^","~","$","*","|","|=","*=","/","/**/","=","%","+","." ,"#","<!--","-->","\"test\"","'abc\n","url(a)","url(\"a\")","url(foo(abc))","var( --n /*x*/ , z )","VAr(--n)","\\x","/*end"] {
        emit(s,true,120);
    }
    for s in [r"\69 nherit", r"\76 ar(--n)",r"var(--\6e )",r"var(\2d -n)",r"var(--\e9)",r"var(--\61 )",r"var(--\D800)",r"var(--\110000)",r"var(--\000000)",r"var(--\61 x)",r"var(--\61bc)",r"var(--\00006e)",r"var(--\6e\74 )","var(--\0)","url(a\u{7f})","url(a\u{1})"] {
        emit(s,true,100);
    }
    for depth in [63,64,65] { emit(&format!("{}x{}","(".repeat(depth),")".repeat(depth)),false,100); }
    for budget in [0,1,2,3,4,5] {emit("var(--n)var(--n)",false,budget);}
    let mut seed=8871u32;
    for _ in 0..32{
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let a=["var(--n)","var(--ink)","[","calc("][(seed%4)as usize];
        let b=["px","0","var(--a)","var(--n)"][(seed>>8)as usize%4];
        let c=["","}","]",")"][(seed>>16)as usize%4];
        emit(&format!("{a}{b}{c}"),seed&16!=0,12);
    }
    assert_eq!(contract::migrate_source("").unwrap(),"");
}
