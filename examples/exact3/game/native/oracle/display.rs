use std::time::{Instant,Duration};
mod exact_gpu_device {#[derive(PartialEq,Clone,Copy)]pub enum Format{Bgra8Unorm,Rgba8Unorm}}
use exact_gpu_device::Format;
enum Shown{Again,Lost(u32)}
enum Seed{RecoveryGivesUp}
struct Device(bool);
impl Device {
    fn restore(&mut self,_:bool)->Result<(),String>{if self.0{Ok(())}else{Err("lost".into())}}
    fn generation(&self)->u32{1}
}
struct Gpu{device:Device,lost:(bool,bool,u32),configured:u64,seed:bool}
impl Gpu{
    fn seeded(&self,_:Seed)->bool{self.seed}
    // RECOVER
}
struct Vk{window:Option<Instant>,loss:Option<SurfaceLoss>}
fn window_time(t:&Instant)->Instant{*t}
impl Vk{
    // RENEW
}
const NAME:&str="native";
// FUNCTIONS
fn hex(s:&[u8])->String{if s.is_empty(){"-".into()}else{s.iter().map(|b|format!("{b:02x}")).collect()}}
fn main(){
    for bgra in [true,false]{
        for n in [0,1,3,4,8,11,16]{
            let target:Vec<u8>=(0..n).collect();
            let mut window=target.clone();
            if bgra{for p in window.chunks_exact_mut(4){p.swap(0,2)}}
            for i in 0..n+2 {
                let mut w=window.clone();
                if i<n{w[i as usize]^=1;}
                if i==n+1 {w.push(0);}
                let fmt=if bgra{Format::Bgra8Unorm}else{Format::Rgba8Unorm};
                let result=match same(&target,&w,fmt){
                    Ok(())=>0,
                    Err(e) if e.contains("None")=>u32::MAX,
                    Err(e)=>1+e.split_once("Some(").unwrap().1.split(')').next().unwrap().parse::<u32>().unwrap(),
                };
                println!("same {} {} {bgra} {result}",hex(&target),hex(&w));
            }
        }
    }
    for tries in 0..=4{
        for seed in [true,false]{
            for success in [true,false]{
                let mut gpu=Gpu{device:Device(success),lost:(true,false,tries),configured:0,seed};
                let result=match gpu.recover(){Ok(Shown::Lost(_))=>0,Ok(Shown::Again)=>gpu.lost.2,Err(_)=>4};
                println!("recover {tries} {seed} {success} {result}");
            }
        }
        for since in [1_999_999_999,2_000_000_000,2_000_000_001]{
            for gap in [249_999_999,250_000_000,250_000_001] {
                let now=Instant::now();
                let mut vk=Vk{window:Some(now),loss:Some(SurfaceLoss{since:now-Duration::from_nanos(since),
                    last_try:now-Duration::from_nanos(gap),replacements:tries as u8})};
                let result=match vk.renewal_due(){Ok(v)=>v as u32,Err(_)=>2};
                println!("renew {tries} {since} {gap} {result}");
            }
        }
    }
    for bundle in [false,true]{
        for success in [false,true]{
            let mut called=false;
            let (made,_)=choose(bundle,||{called=true;if success{Ok(("ok".into(),()))}else{Err("refused".into())}});
            println!("choose {bundle} {success} {called} {}",made.is_some());
        }
    }
    for i in 0..16{
        let c=Command{held:i&1!=0,window:i&2!=0,screenshot:(i&4!=0).then_some(()),report:(i&8!=0).then_some(())};
        println!("displays {} {} {} {} {}",c.held,c.window,c.screenshot.is_some(),c.report.is_some(),c.displays());
    }
    for i in 0..32{
        let (committed,reads,armed)=(i&1!=0,i&2!=0,i&4!=0);
        let got=[(i&8!=0).then_some(()),(i&16!=0).then_some(())];
        let mut mask=0;
        for flag in [false,true]{
            let shown=|d:&bool|*d;
            // DONE
            if done(committed,&got,&flag){mask+=1;}
        }
        println!("poll {committed} {reads} {} {armed} {} {mask}",got[0].is_some(),got[1].is_some());
    }
}
