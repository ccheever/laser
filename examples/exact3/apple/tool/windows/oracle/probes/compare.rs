extern crate alloc;
mod motion { include!("motion.rs"); }
mod k { include!("abi/fixtures.rs"); }
use motion::{WireAnim,WireStop,WireEasing};
use std::{cell::RefCell,fs};
thread_local! { static DOCS:RefCell<Vec<Vec<u8>>>=RefCell::new(vec![]); }
fn word(v:&mut Vec<u8>,n:u32){v.extend(n.to_le_bytes())}
fn bytes(v:&mut Vec<u8>,s:&[u8]){word(v,s.len() as u32); v.extend(s)}
fn encode_wire(a:&[WireAnim],b:&[WireAnim])->Result<Vec<u8>,&'static str>{
    DOCS.with(|x|x.borrow_mut().push(anims(a,b)));
    motion::encode_wire(a,b)
}
fn wire(a:&[WireAnim],b:&[WireAnim])->String{
    DOCS.with(|x|x.borrow_mut().push(anims(a,b)));
    motion::encode_base64_wire(a,b).unwrap()
}
fn collect(name:&str,docs:&[Vec<u8>])->(Vec<u32>,Vec<u8>){
    let mut data=vec![];
    let ends:Vec<_>=docs.iter().map(|d|{data.extend_from_slice(d); data.len() as u32}).collect();
    fs::write(format!("{name}.bin"),&data).unwrap();
    fs::write(format!("{name}.ends"),ends.iter().map(u32::to_string).collect::<Vec<_>>().join(" ")).unwrap();
    (ends,data)
}
fn generated(limit:usize)->usize{
    let mut count=0;
    let mut seed=0x719dc341u32;
    let mut dst=vec![0;90000];
    let mut encoded=vec![0;120000];
    for i in 0..limit{
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut f=[0.5;19];
        let bits=[0,0x80000000,0x7f800000,0xff800000,0x7fc00001,1,0x80000001,0x3f800001,seed];
        f[i%19]=f32::from_bits(bits[(i/19)%bits.len()]);
        let curve=|j:usize| WireEasing::CubicBezier{x1:f[j],y1:f[j+1],x2:f[j+2],y2:f[j+3]};
        let stop=WireStop{offset:f[3],opacity:Some(f[4]),translate:Some([f[5],f[6],f[7],f[8]]),
            scale:Some(f[9]),rotate:Some(f[10]),background:Some([seed,!seed]),easing:Some(curve(15))};
        let mut a=WireAnim{name:format!("\0\n🧪{seed}"),duration_ms:f[0],delay_ms:f[1],iterations:f[2],
            infinite:seed&1!=0,paused:seed&2!=0,direction:(seed>>2) as u8&3,fill_mode:(seed>>4) as u8&3,
            easing:curve(11),stops:vec![stop]};
        if i>=171 {match seed%97 {
            0=>a.direction=(seed>>8) as u8,1=>a.fill_mode=(seed>>8) as u8,
            2=>a.stops.resize((seed>>12) as usize%70,a.stops[0]),
            3=>a.name.clear(),4=>a.stops.push(op_stop(0.0,1.0)),
            5=>a.stops.clear(),6=>a.stops[0].translate=None,_=>()
        }}
        if i==171 || i==172 {a.name="a".repeat(65535+i-171)}
        let row=[a];
        let (e,z):(&[_],&[_])=if seed&16==0{(&row,&[])}else{(&[],&row)};
        let input=anims(e,z);
        let n=k::scene_motion(&input,true,&mut dst).unwrap();
        let expected=motion::encode_wire(e,z);
        let (value,answer)=match &expected{
            Ok(v)=>(v.len() as i64,v.as_slice()),
            Err(s)=>(-2-s.len() as i64,s.as_bytes())
        };
        if n!=value || &dst[..answer.len()]!=answer {panic!("case {i} input {input:?} expected {expected:?} got {n} {:?}",&dst[..answer.len()])}
        let m=k::at_windows_wire_trial(&input,&mut dst,&mut encoded).unwrap();
        match motion::encode_base64_wire(e,z){
            Ok(v)=>{
                assert_eq!(m as usize,v.len()+2,"{input:?}");
                assert_eq!(encoded[0],b'"');
                assert_eq!(encoded[v.len()+1],b'"');
                assert_eq!(&encoded[1..=v.len()],v.as_bytes(),"{input:?}");
            },
            Err(msg)=>{
                assert_eq!(m,-2-msg.len() as i64,"{input:?}");
                assert_eq!(&dst[..msg.len()],msg.as_bytes(),"{input:?}");
            }
        }
        count+=1
    }
    count
}
fn main(){
    let expected=run_ios_simulator_motion_host_probe();
    let docs=DOCS.with(|d|d.take());
    let part=round3::swift_checks();
    let children=DOCS.with(|d|d.take());
    let boundary=docs.len()-children.len();
    assert_eq!(&docs[boundary..],&children);
    let (ends,data)=collect("main",&docs[..boundary]);
    let mut scratch=vec![0;4096];
    let mut result=vec![0;expected.len()];
    let (child_ends,child_data)=collect("third",&children);
    let mut rendered=vec![0;part.len()];
    let n=k::at_windows_probe_third(&child_ends,&child_data,&mut scratch,&mut rendered).unwrap();
    assert_eq!(n as usize,part.len());
    assert_eq!(rendered.iter().zip(part.bytes()).position(|(a,b)|*a!=b),None);
    fs::write("third.swift",&rendered).unwrap();
    let size=k::at_windows_probe_main(&ends,&data,&rendered,&mut scratch,&mut result).unwrap();
    assert_eq!(size as usize,expected.len());
    assert_eq!(result.iter().zip(expected.bytes()).position(|(a,b)|*a!=b),None);
    fs::write("main.swift",&result).unwrap();
    let trials=generated(std::env::args().nth(1).unwrap().parse().unwrap());
    println!("{{\"main_documents\":{},\"third_documents\":{},\"swift_bytes\":{},\"generated\":{trials}}}",ends.len(),children.len(),result.len());
}

