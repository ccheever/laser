// Raw text boundary and the full channel domain. The module containing
// this harness also contains the unmodified private Rust contrast helpers.
use std::hint::black_box;
#[path="abi/content.rs"]
mod api;

include!("text_random.rs");

fn main(){
    let mut seed=0x91a717u32;
    let mut choose=|n:usize|{
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        ((seed as u64*n as u64)>>32) as usize
    };
    let colors=["#fff","White","transparent","black","red","rgb(0,0,0)",
        "rgba(0,0,0,0.5)","#00000080","nope","",")","(","é","x,y","\0","((),)",
        "rgb(0 0 0 / 0%)","hsl(0,0%,0%)","color(display-p3 0 0 0)"];
    let mut pairs=0;
    let mut accepted=0;
    let mut same=0;
    for i in 0..1_000_000{
        let prefix=["light-dark(","LIGHT-DARK(","\u{2003}Light-Dark(","","light-dark (","light-dark("][choose(6)];
        let sep=[",",",\n",",","","(,)","\u{a0}, "][choose(6)];
        let suffix=[")","))","",")\t",")",")\u{3000}"][choose(6)];
        let a=colors[choose(colors.len())];
        let b=if i%4==0{a}else{colors[choose(colors.len())]};
        let raw=format!("{prefix}{a}{sep}{b}{suffix}");
        let mut cuts=[0;4];
        let found=api::cl_warnings_split_light_dark(raw.as_bytes(),&mut cuts).unwrap();
        let got=found.then(||(&raw[cuts[0] as usize..cuts[1] as usize],&raw[cuts[2] as usize..cuts[3] as usize]));
        assert_eq!(got,split_light_dark(&raw),"split {i} {raw:?}");
        let ident=api::cl_warnings_same_light_dark(raw.as_bytes()).unwrap();
        assert_eq!(ident,same_light_dark(&raw),"rgba {i} {raw:?}");
        let e=Expr::Str(raw.clone(),contract_syntax::Span::at(1,1,1,1));
        let mut t=tree::Tree::new();
        t.expr(&e);
        t.end();
        let dark=api::cl_warnings_dark_accent_fill(&t.data).unwrap();
        assert_eq!(dark,dark_accent_fill(&e),"fill {i} {raw:?}");
        pairs+=1;
        same+=ident as u32;
        accepted+=found as u32;
    }
    let mut invalid=0;
    for i in 0..=255 {
        let mut data=b"light-dark(".to_vec();
        data.extend([i,b',',b'a',b')']);
        if std::str::from_utf8(&data).is_err(){
            assert!(!api::cl_warnings_split_light_dark(&data,&mut [0;4]).unwrap());
            assert!(!api::cl_warnings_same_light_dark(&data).unwrap());
            assert_eq!(api::cl_warnings_applied(&data).unwrap(),0);
            invalid+=1;
        }
    }
    let mut bits=String::new();
    let mut changed=0;
    let mut max=0;
    for i in 0..256{
        let c=black_box(i as f32)/255.;
        let platform=linear_channel(c).to_bits();
        let expected=if c<=0.04045{ c/12.92 }else{libm::powf((c+0.055)/1.055,2.4)}.to_bits();
        bits.push_str(&format!("{i}\t{expected}\n"));
        let actual=api::cl_wc_test_channel(i).unwrap();
        assert_eq!(actual,expected,"byte {i}");
        if expected!=platform{changed+=1;}
        max=max.max(expected.abs_diff(platform));
    }
    std::fs::write("channels.tsv",&bits).unwrap();
    println!("{pairs} {accepted} {same} {invalid} {} {changed} {max}",bits.lines().count());
    generated_text();
}
