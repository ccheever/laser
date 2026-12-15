use std::time::{Duration,Instant};
const CLAIMED:Duration=Duration::from_secs(1);
const REPACE:Duration=Duration::from_secs(1);
const SURFACE:u32=0;
const WAIT:u32=0;
#[derive(Clone,Copy)]enum Presented{Shown,Again,Lost,Device}
enum Pacing{Undetached,NextDrawable(())}
struct MetalDevice{lost:bool,held:bool,pace:u8,get:u8,calls:u32}
impl MetalDevice{
    fn is_lost(&self)->bool{self.lost}
    fn read_window(&mut self,_:u32,_:u32)->Result<(),String>{self.calls=self.calls*10+2;Ok(())}
    fn holds_drawable(&mut self,_:u32)->bool{self.calls=self.calls*10+3;self.held}
    fn metal_pacing(&mut self,_:u32)->Option<Pacing>{
        self.calls=self.calls*10+4;
        match self.pace{1=>Some(Pacing::Undetached),2=>Some(Pacing::NextDrawable(())),_=>None}
    }
    fn has_display_link()->bool{true}
    fn pace_metal_layer(&mut self,_:u32,_:Option<()>){self.calls=self.calls*10+5}
    fn acquire_drawable(&mut self,_:u32,_:u32)->Result<bool,String>{
        self.calls=self.calls*10+6;
        self.lost=self.get==3;
        match self.get{0=>Ok(false),1=>Ok(true),_=>Err("lost".into())}
    }
}
struct Screen{device:MetalDevice,repaced:Option<Instant>,read:Option<u32>,claimed:Option<Instant>,attached:bool}
impl Screen{
    fn attach(&mut self)->Result<bool,String>{self.device.calls=1;Ok(self.attached)}
    // PREPARE
}
// ADMIT
fn main(){
    for made in [false,true]{
        for apple in [false,true]{
            let s=if made {Ok((apple,"gpu".into()))}else{Err("lost".into())};
            let code=match unserved(&s){None=>0,Some(e) if e.contains("not Apple's")=>1,Some(_)=>2};
            println!("admit {made} {apple} {code}");
        }
    }
    for row in [(0,1,2),(2,4,3),(2,4,0),(2,0,3),(4,4,3)]{
        for driver in [None,Some(0),Some(23),Some(11)]{
            let system=System;
            // MEASURED
            println!("measured {} {} {} {} {} {measured}",row.0,row.1,row.2,driver.is_some(),driver.unwrap_or_default());
        }
    }
    for flags in 0..128{
        let bit=|i|flags&(1i32<<i)!=0;
        let mut screen=Screen{
            device:MetalDevice{lost:flags==127,held:bit(0),pace:if bit(1){2}else{0},get:((flags>>2)&3) as u8,calls:0},
            repaced:None,read:bit(4).then_some(1),claimed:bit(5).then(||Instant::now()-Duration::from_secs(3)),attached:bit(6)
        };
        if flags==64 {screen.device.pace=1;}
        let d=&screen.device;
        print!("prepare {} {} {} {} {} {} {} ",d.lost,screen.attached,bit(4),bit(5),d.held,d.pace,d.get);
        let status=screen.prepare().map(|p|10+p as u32).unwrap_or(14);
        println!("{} {status}",screen.device.calls);
    }
}
struct System;
impl System{
    fn population(&self)->&'static [((u32,u32,u32),u32)]{&[((0,1,2),0),((2,4,3),23)]}
}
