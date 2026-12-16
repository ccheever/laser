#![allow(dead_code,unused_imports)]
mod bindings {include!("abi/unit.rs");}
use bindings::ffi as dt_ffi;
mod rng;
static SKIP:std::sync::OnceLock<String>=std::sync::OnceLock::new();
fn skip(name:&str)->bool {SKIP.get().is_some_and(|x|x==name)}
fn text(s:&str)->String {format!("x{}",stock::hex(s.as_bytes()))}
fn lines(ss:&[String])->String {ss.iter().map(|s|text(s)).collect::<Vec<_>>().join(" ")}
fn vcheck(a:&[String],b:Option<&[String]>,print:bool) {
    let (r,t)=stock::verdict(a,b);
    let (s,u)=adapt::verdict(a,b);
    assert_eq!(format!("{r:?}"),format!("{s:?}"),"{a:?} {b:?}");
    assert_eq!(t,u,"{a:?} {b:?}");
    if !print {return}
    let note=t.as_deref().map(text).unwrap_or("-".into());
    let result=match &r {
        Verdict::Agree=>"0".into(),
        Verdict::ExpandError(e)=>format!("1 {}",text(e)),
        Verdict::Diverge{at,flat,comp}=>format!("2 {at} {} {} {}",flat.len(),lines(flat),lines(comp)),
        Verdict::Structure(m)=>format!("4 {}",text(m)),
        _=>unreachable!()
    };
    println!("V {} {} {} {} | {note} {result}",a.len(),b.is_some(),lines(a),lines(b.unwrap_or_default()));
}
fn lower(s:&str,bytes:&[u8],print:bool) {
    let expected=stock::category(s);
    assert_eq!(adapt::category(s),expected,"{s:?}");
    let h=stock::hex(bytes);
    assert_eq!(adapt::hex(bytes),h,"{bytes:?}");
    if print {println!("L {} {} x{h}",text(s),text(&expected));}
}
fn main(){
    SKIP.set(std::env::args().nth(1).unwrap_or_default()).unwrap();
    let all:Vec<u8>=(0..=255).collect();
    for width in [1,2,3,7,128,255,256,257] {
        assert_eq!(adapt::hex_parts(&all,width),stock::hex(&all));
    }
    let cases=["", "BOTH", "BOTH handler-c a: vm `xx` / error: `yy", "BOTH k n a`","STRUCT k n at 1: rust store 2, lean read 4",
        "STRUCT k n no colon `x`","STRUCT a-b-c n x: , , ", "REFUSED  abc  `a","REFUSED cmd x hello `foo` and `💡`",
        "DIVERGE x x `````", "  ", "STRUCT - : a: r, l", "BOTH a b: q`", "T a-b n k``", "X  1 \r\n\0"];
    for (i,s) in cases.iter().enumerate(){lower(s,&[0,1,9,10,15,16,254,255][..i.min(8)],true);}
    let pack=|v:&[&str]| v.iter().map(|s|s.to_string()).collect::<Vec<_>>();
    let choices=["","a","b","#flat","#comp","#struct ok","#struct bad","#types ok","#types ","#types mismatch",
        "#expand-error ","#expand-error reason","slot s#0 n","slot a a#b","ran ","ran","#","\r\n","\na\nb\r\n","x\r",
        "== tap \"go\"","ran handler k ok","slot foo n2","💡","x\n#struct q","ran k\nxx"," a","#flat\r"];
    vcheck(&pack(&["#struct ok","#flat","== tap \"go\"","outcome ok","ran task tick ok","ran then finished ok","ran handler go ok","slot count n3ff0000000000000","slot local#0 n4000000000000000","#comp","== tap \"go\"","outcome ok","slot count n3ff0000000000000"]),None,true);
    for (f,c) in [("outcome ok","outcome refused\n# missing handler"),("slot count n3ff0000000000000","slot count n4000000000000000"),
        ("command focus \"a\"","command focus \"b\""),("view \"label\" \"a\"","view \"label\" \"b\""),("trace disagrees","")] {
        vcheck(&pack(&["#flat","ran handler go ok",f,"#comp",c]),None,true);
    }
    for s in choices {
        vcheck(&pack(&["#flat",s,"#comp","a"]),Some(&pack(&["b"])),true);
        vcheck(&pack(&["#flat","a","#comp","a",s]),Some(&pack(&["b"])),true);
        vcheck(&pack(&["#flat","a","#comp","a",s]),None,true);
    }
    vcheck(&pack(&["#types a","#types b","#types ok","#struct a","#struct bad","#struct ok"]),None,true);
    vcheck(&pack(&["#struct z","#expand-error a","#expand-error b","#flat","b","#types e","#comp","a"]),Some(&[]),true);
    let mut r=rng::Rng::new(0x3613);
    let mut total=0usize;
    for i in 0..1_000_000 {
        let mut a=vec!["#flat".into()];
        let mut b=Vec::new();
        for _ in 0..r.below(11){a.push(r.pick(&choices).to_string())}
        a.push("#comp".into());
        for _ in 0..r.below(4){a.push(r.pick(&choices).to_string());b.push(r.pick(&choices).to_string());}
        vcheck(&a,if r.chance(1,2){Some(&b)}else{None},i<30);
        let mut s=r.pick(&["BOTH","STRUCT","REFUSED","X",""]).to_string();
        let mut bytes=Vec::new();
        for _ in 0..r.below(20) {
            s.push_str(r.pick(&[" ","-","💡","field","\r",": ",", ","`","x","0","\0","\t","  ","☃"]));
            let x=r.below(256) as u8; bytes.push(x);
            if i%7==0 {s.push(char::from(x));}
        }
        lower(&s,&bytes,i<40);
        total+=1;
    }
    println!("COUNT {total}");
}
