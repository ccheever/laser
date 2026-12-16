// The module below this harness comes from the unmodified Rust publisher.
mod k {include!("viewport.rs");}
use exact_plan::Opcode;
use exact_plan_analysis::viewport_reads::Constant;
use std::fmt::Write;

fn probe(op:u32, value:Constant, input:&str, save:bool, dst:&mut [u8]) -> bool {
    use Opcode::*;
    let mut text=String::new();
    let (kind,a,b)=match &value {
        Constant::Number(n)=>(0,n.to_bits() as u32,(n.to_bits()>>32) as u32),
        Constant::Bool(v)=>(2,*v as u32,0),
        Constant::Str(v)=>{text.push_str(v);(1,0,v.len() as u32)}
    };
    let meta=[0,op,kind,a,b,0];
    let opcode=match op {0=>Lt,1=>Le,2=>Gt,3=>Ge,4=>Eq,5=>Ne,_=>Return};
    let expected=reference::viewport_comparison(opcode,&value,input);
    if save {
        println!("{}",serde_json::to_string(&(13,0,0,input,&text,meta,&expected)).unwrap());
    }
    let mut tag=[99];
    let n=k::web_viewport_emit(13,0,0,input.as_bytes(),text.as_bytes(),&meta,&mut tag,dst).unwrap();
    let refused=expected.is_err();
    let want=expected.unwrap_or_else(|e|e);
    assert!(n==want.len() as i64 && tag[0]==if refused {5} else {0} && dst[..want.len()]==*want.as_bytes(),
        "input {input:?} text {text:?} meta {meta:?} expected {want:?} received {tag:?} length {n} bytes {:?}",
        &dst[..(n.max(0) as usize).min(160)]);
    refused
}

// The internal wire accepts exactly numbers, booleans and counted UTF-8.
fn scalar(seed:u64,i:u32)->bool {
    let mut v=match i%6 {
        0=>vec![0],
        1=>vec![1,(seed&1) as u8],
        2=>vec![1,(seed>>32) as u8],
        3|4=>vec![2],
        _=>vec![(i/6) as u8],
    };
    if v[0]==0 {v.extend(seed.to_le_bytes());}
    if v[0]==2 {
        let n=if i==3 {65536} else {(seed%80) as usize};
        v.extend((n as u32).to_le_bytes());
        v.resize(n+5,b'a');
        if i%6==4 && n!=0 {v[5]=(seed>>40) as u8;}
    }
    match (seed>>28)%8 {
        0=>{v.pop();},
        1=>v.push(0),
        2 if v.len()>4=>v[4]=255,
        3=>v.clear(),
        _=>{}
    }
    let valid=match v.as_slice(){
        [0,_,_,_,_,_,_,_,_] | [1,0..=1]=>true,
        [2,a,b,c,d,text @ ..]=>u32::from_le_bytes([*a,*b,*c,*d]) as usize==text.len()
            && std::str::from_utf8(text).is_ok(),
        _=>false
    };
    assert_eq!(k::web_viewport_scalar(&v).unwrap(),valid,"{i} {v:?}");
    valid
}

fn main(){
    let skip=std::env::args().nth(1).unwrap_or_default();
    let gated=if skip.is_empty() || matches!(skip.as_str(),"gate"|"arguments"){action_cases(&skip)}else{0};
    let visible=if skip.is_empty() || matches!(skip.as_str(),"literal"|"visibility"){pointer_cases(&skip)}else{0};
    let kept=list_cases(&skip);
    let mut dst=vec![0;524288];
    let mut seed=1879u64;
    let mut rejected=0;
    let mut cases=0;
    let mut invalid=0;
    for op in [0,1,2,3,4,5,6,1006,2006] {
        for v in [false,true] {probe(op,Constant::Bool(v),"v[4]",true,&mut dst);}
    }
    let special=[-0.0,f64::NAN,f64::INFINITY,f64::NEG_INFINITY,f64::MAX,f64::from_bits(1),
        1e21,1e-7,4294967296.0,9007199254740992.0];
    for v in special {probe(4,Constant::Number(v),"n",true,&mut dst);}
    let parts=["","</script>","<!--","-->","--!>","\u{2028}","\u{2029}","\u{85}","\u{feff}",
        "\0","\x1f","\u{10ffff}","\n","\\","\"","λ","😀"];
    probe(5,Constant::Str(parts.concat()),"v[2]",true,&mut dst);
    for i in 0..1_000_000u32 {
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        invalid+=(!scalar(seed,i)) as u32;
        let op=((seed>>32)%7) as u32;
        let value=match i%3 {
            0=>Constant::Number(if i%97==0 {special[seed as usize%10]}else{f64::from_bits(seed)}),
            1=>Constant::Bool(seed&1!=0),
            _=>{
                let mut s=String::new();
                for j in 0..seed%9 {s.push_str(parts[((seed>>(j*6))%parts.len() as u64) as usize]);}
                if let Some(c)=char::from_u32((seed as u32)%0x110000) {s.push(c);}
                if i%100000==2 {s.push_str(&"<!--".repeat(20000));}
                Constant::Str(s)
            }
        };
        let mut input=String::new();
        write!(input,"v[{}]",seed%64).unwrap();
        rejected+=probe(op,value,&input,false,&mut dst) as usize;
        cases+=1;
    }
    dst.resize(8*1024*1024,0);
    probe(4,Constant::Str("</script>\u{2028}".repeat(262144)),"v[4]",false,&mut dst);
    println!("{cases} {rejected} {invalid} {gated} {visible} {kept}");
}
