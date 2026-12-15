use std::{path::{Path,PathBuf}, cell::Cell};
struct Entity {index:u32,generation:u32}
enum Owner { Entity(Entity), Instance {scope:(u32,u32),key:Vec<u8>} }
struct Report {pixels:[u32;2]}
struct Drawn {picture:Option<Vec<u8>>,report:Report,sound:Option<String>,hash:u64}
struct Command {screenshot:Option<PathBuf>,report:Option<PathBuf>,frames:Option<PathBuf>,save:Option<PathBuf>,hash:bool}
struct World {session:Session,frames:Option<Vec<u8>>,flip:bool}
struct Session;
enum Seed {ScreenshotFlipped}
thread_local!{
    static STOP:Cell<u32>=const{Cell::new(0)};
    static TRACE:Cell<u64>=const{Cell::new(0)};
}
fn step(n:u32)->Result<(),String>{
    TRACE.set(TRACE.get()*16+n as u64);
    if n==STOP.get(){Err("injected".into())}else{Ok(())}
}
impl World {
    fn is(&self,_:Seed)->bool{self.flip}
    fn persist(&mut self)->Result<(),String>{step(6)}
}
impl Session {
    fn save(&mut self)->Result<Vec<u8>,String>{step(4).map(|_|vec![5])}
}
mod durable {
    pub struct Writer;
    impl Writer {
        pub fn replace(&mut self,_:&super::Path,bytes:&[u8],_:impl Fn(u8))->Result<(),String>{
            super::step(bytes[0].into())
        }
    }
}
fn png(_:&[u8],_:[u32;2],flip:bool)->Vec<u8>{vec![if flip{11}else{1}]}
fn json(_:&Drawn)->String{"\x02".into()}
fn write_file(_:&Path,bytes:&[u8])->Result<(),String>{step(bytes[0].into())}
fn hex(s:&[u8])->String{if s.is_empty(){return "-".into()}s.iter().map(|b|format!("{b:02x}")).collect()}
fn main(){
    let mut seed=41u32;
    let mut bytes=vec![];
    for _ in 0..35 {
        println!("fh {} {}",hex(&bytes),hash(&bytes));
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        bytes.push((seed>>16)as u8);
    }
    for n in [0,1,0x7f7fffff,0x7f800000,0xff800000,0x7fc12345,0x80000000,0x40200000,0x3dcccccd,0x00800000,0x007fffff,0xc3000001]{
        println!("rf {n} {}",hex(json_f32(f32::from_bits(n)).as_bytes()));
    }
    for (a,b) in [(0,1),(u32::MAX,u32::MAX)]{
        println!("owner false {a} {b} - {}",hex(format_owner(&Owner::Entity(Entity{index:a,generation:b})).as_bytes()));
        for key in [&b""[..],b"a",b"\0\0\0\0",b"\x01\0\0\0",b"\x01\0\0\0a",b"\x01\0\0\0\xff",b"\x02\0\0\0\xc2\xa3"] {
            println!("owner true {a} {b} {} {}",hex(key),hex(format_owner(&Owner::Instance{scope:(a,b),key:key.to_vec()}).as_bytes()));
        }
    }
    for n in [0usize,4095,4096,4097,usize::MAX]{
        println!("report_limit {n} {}",n.min(MAX_REPORT_SEEN));
    }
    for v in [-1.,0.,1.,2.,3.,f32::INFINITY,f32::NEG_INFINITY,f32::NAN]{
        for rect in [[v,0.,3.,2.],[0.,v,2.,3.],[0.,0.,v,1.],[0.,0.,1.,v],[-1.,-1.,v,1.],[-1.,-1.,1.,v]]{
            let [l,t,r,b]=rect;
            println!("vis {} {} {} {} {}",l.to_bits(),t.to_bits(),r.to_bits(),b.to_bits(),visible(rect));
        }
    }
    for flags in (0u32..1024).filter(|n|n%17==0||[511,1023,0x103,0x10b,0x11b,0x123,0x3,0x1b,0xff,0x7f].contains(n)){
        for fail in [0,1,2,3,4,5,6,11]{
            TRACE.set(0);
            STOP.set(fail);
            let has=|n:u32|flags&n!=0;
            let path=|n|has(n).then(||PathBuf::from("output"));
            let command=Command{screenshot:path(1),report:path(4),frames:path(8),save:path(32),hash:has(64)};
            let drawn=Drawn{picture:has(2).then(Vec::new),report:Report{pixels:[1,1]},hash:15,sound:has(128).then(||"snd".into())};
            let mut world=World{frames:has(16).then(||vec![3]),session:Session,flip:has(256)};
            let result=if has(512){
                write_capture(&drawn,command.screenshot.as_deref(),command.report.as_deref(),world.flip).map(|_|String::new())
            }else{write_with(&command,&mut world,&drawn,&mut durable::Writer)};
            let status=match result.as_deref(){Err(_)=>10,Ok("")=>7,Ok("000000000000000f\n")=>8,Ok("000000000000000f\nsnd\n")=>9,_=>panic!()};
            if fail==0||status==10 {println!("publish {flags} {fail} {} {status}",TRACE.get())}
        }
    }
}
