use std::time::{Duration,Instant};
const VIEW:u32=0;
fn nanos(t:Duration)->u64{t.as_nanos() as u64}
#[derive(PartialEq,Clone,Copy)]
enum Seed {AlwaysDraws,CoveredDraws,StaleAcquire,DrawsArriving,PresentAssumed,RestsOwed,TicksSkipped,TicksTwice}
#[derive(PartialEq,Clone,Copy)]
enum Presented {Shown,Again,Lost,Device}
enum Shown {Done(()),Again,Lost(())}
enum Next {Wait,Sleep(Duration),Frame,Stop}
#[derive(Default)]
struct On {
    closed:bool, suspended:bool, covered:bool, minimised:bool, owed:bool, period:Duration,
    acquired:Option<(Presented,u64)>,start:Option<Duration>
}
#[derive(Clone,Copy)]
struct Turn {ticks:u64,phase:f32,draw:bool}
struct Timed {start:Duration, read:Duration,presented:Duration,encode:Duration,ticks:[u64;2],phase:f32}
#[derive(Default)]
struct Summary{turns:u64,idle:u64,frames:u64,resting:u64,times:Vec<Timed>,first:Option<Instant>}
struct Device(u32);
impl Device{
    fn ready(&self)->Result<bool,String>{Ok(self.0&128!=0)}
    fn configured(&self)->u64{0}
    fn wants_frame(&self,_:u32)->Result<bool,String>{Ok(self.0&256!=0)}
    fn clock(&self)->&Self{self}
    fn resting(&self)->bool{self.0&512!=0}
    fn nudged(&self)->bool{self.0&1024!=0}
    fn stop(&self){}
    fn live(&self,_:u64)->Result<Turn,String>{
        Ok(Turn{ticks:u64::from(self.0&2048!=0),draw:self.0&4096!=0,phase:0.5})
    }
    fn advance(&self,_:u64)->Result<(),String>{Ok(())}
    fn rest(&self,_:bool)->bool{self.0&8192!=0}
    fn arrived(&self)->bool{self.0&16384!=0}
    fn until_next(&self)->Duration{Duration::from_secs(2)}
    fn tick(&self)->(u64,){(0,)}
}
struct World{
    on:On,turned:Option<Turn>,summary:Summary,display:Device,session:Device,timing:bool,
    seed:Option<Seed>,losses_without_frame:u8,uploads:u32,draws:u32
}
impl World {
    fn is(&self,s:Seed)->bool{self.seed==Some(s)}
    fn follow(&self)->Result<(),String>{Ok(())}
    fn serve(&self)->Result<(),String>{Ok(())}
    fn upload(&mut self)->Result<(),String>{self.uploads+=1;Ok(())}
    fn sim(&self)->&Device{&self.session}
    fn draw(&mut self,_:f32,_:bool,f:&mut impl FnMut(()))->Result<Shown,String>{
        f(());
        self.draws+=1;
        Ok(match (self.session.0>>15)%3{0=>Shown::Done(()),1=>Shown::Again,_=>Shown::Lost(())})
    }
    // RUST_BODY
}
fn make(bits:u32,seed:usize)->World {
    let acq=[Presented::Shown,Presented::Again,Presented::Lost,Presented::Device][((bits>>4)&3)as usize];
    let on=On{closed:bits&0x100000!=0,suspended:bits&1!=0,covered:bits&2!=0,minimised:bits&4!=0,
        owed:bits&8!=0,acquired:Some((acq,u64::from(bits&64!=0))),period:Duration::from_secs(1),start:None};
    World{on,turned:None,summary:Summary::default(),display:Device(bits),session:Device(bits),timing:true,
        seed:[Seed::AlwaysDraws,Seed::CoveredDraws,Seed::StaleAcquire,Seed::DrawsArriving,Seed::PresentAssumed,Seed::RestsOwed]
            .get(seed.wrapping_sub(1)).copied(),losses_without_frame:0,uploads:0,draws:0}
}
fn main(){
    let mut random=377439u32;
    for i in 0..256 {
        let seed=if i<128{0}else{i%7};
        random=random.wrapping_mul(1664525).wrapping_add(1013904223);
        let bits=match i{
            0=>0x100000,1=>1,2=>528,3=>512,4=>0,
            _=>(random>>8)&(if i%4==0{0x1ffff}else{0x1ff98})
        };
        let mut world=make(bits,seed);
        let action=match world.turn(Duration::ZERO).unwrap(){
            Next::Stop=>15,Next::Frame=>14,Next::Sleep(d)=>11+d.as_secs(),Next::Wait=>11
        };
        let s=world.summary;
        println!("turn {bits} {seed} {action} {} {} {} {} {} {} {} {}",world.on.owed as u32,s.turns,s.idle,
            s.frames,s.resting,world.turned.is_some(),world.uploads,world.draws);
    }
    for count in [0,1,3,4,5,254,255] {
        for frame in [false,true] {
            for (kind,shown) in [Shown::Done(()),Shown::Again,Shown::Lost(())].into_iter().enumerate(){
                let mut world=make(0,0);
                world.losses_without_frame=count;
                let result=world.observe(&shown,frame);
                let v=world.losses_without_frame as u32+256*u32::from(result.is_err());
                println!("observe {count} {} {frame} {v}",kind+1);
            }
        }
    }
}
