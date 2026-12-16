use exact_game_render_core::Shader;
use std::{time::Instant,hint::black_box};
mod k{include!("abi/unit.rs");}
fn run(which:u32,base:&str)->(u128,u64){
    let before=Instant::now();
    let mut sum=0u64;
    for i in 0..3000{
        let text=black_box("fn effect() {}");
        let timed=i%2==0;
        let shader=if which==1{
            let len=k::rc_assemble(text.as_bytes(),timed,&mut []).unwrap();
            let mut b=vec![0;len as usize];
            assert_eq!(k::rc_assemble(text.as_bytes(),timed,&mut b).unwrap(),len);
            String::from_utf8(b).unwrap()
        }else if which==2{
            let mut b=String::with_capacity(text.len()+base.len()+17);
            if timed{
                let at=base.find(">,\n}").unwrap()+3;
                b.push_str(&base[..at]);
                b.push_str("    time: vec4u,\n");
                b.push_str(&base[at..]);
            }else{b.push_str(base)}
            b.push_str(text);
            b
        }else if timed{Shader::assemble_with_time("p",text).text}else{Shader::assemble("p",text).text};
        sum+=u64::from(black_box(shader.as_bytes())[i%shader.len()]);
    }
    (before.elapsed().as_nanos(),sum)
}
fn main(){
    let base=Shader::assemble("p","").text;
    if let Some(arm)=std::env::args().nth(1) {
        println!("{}",run(arm.parse().unwrap(),&base).1);
        return;
    }
    println!("pair,first,rust_ns,k_ns,flat_ns,checksum");
    for i in 0..24{
        let mut samples=[(0,0);3];
        for j in 0..3{
            let arm=(i+j)%3;
            samples[arm]=run(arm as u32,&base);
        }
        let [r,k,f]=samples;
        assert_eq!(r.1,k.1);
        assert_eq!(r.1,f.1);
        if i>=3{println!("{},{},{},{},{},{}",i-3,i%3,r.0,k.0,f.0,r.1)}
    }
}
