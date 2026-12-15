// Execute each original example against a recording set of external calls.
use std::{cell::Cell,process::ExitCode};
thread_local!{
    static CASE: Cell<u32> = const {Cell::new(0)};
    static TRACE: Cell<u64> = const {Cell::new(0)};
    static GAME: Cell<u32> = const {Cell::new(0)};
}
fn mark(code:u64){TRACE.set(TRACE.get()*10+code)}
struct Renderer(u32);
impl Renderer {fn add(&mut self,n:u32){self.0=self.0*10+n}}
#[derive(Default)] struct Args {moths:u32}
const IDENTITY:u32=9;
struct Drift;
struct WharfGame;
struct LanternField;
struct Start {args:Args,seed:u64,producers:fn(&mut Renderer)}
impl Start {
    fn new(id:u32,args:Args)->Self{assert_eq!(id,IDENTITY);mark(1);Self{args,seed:0,producers:|_|{}}}
    fn seed(mut self,s:u64)->Self{self.seed=s;self}
    fn producers(mut self,p:fn(&mut Renderer))->Self{self.producers=p;self}
    fn shaders(self,s:Vec<u8>)->Self{assert_eq!(s,[1,2]);mark(4);self}
}
struct Options {title:&'static str,start:Start,bindings:Option<u32>,size:[f32;2]}
mod exact_game_drift {
    // SEED
    pub fn bindings()->u32{0}
    pub fn sprites()->u32{1}
    pub fn meshes()->u32{2}
}
fn sprites()->u32{1}
fn producers(r:&mut Renderer){r.add(3)}
fn bindings()->u32{2}
mod keys {
    pub fn bindings()->u32{1}
    pub const SIZE:[f32;2]=[960.,540.];
}
mod bundle {
    pub fn beside(name:&str)->Result<Option<Vec<u8>>,String>{
        super::mark(2);
        assert_eq!(name,if super::GAME.get()==0{"drift.shaders"}else{"wharf.shaders"});
        match super::CASE.get(){0=>Ok(None),1=>Err("read".into()),_=>Ok(Some(vec![1,2]))}
    }
}
mod screen {pub(super) use super::run;}
fn run<T>(o:Options)->ExitCode{
    mark(5);
    assert_eq!(o.bindings,Some(GAME.get()));
    let mut r=Renderer(0);
    (o.start.producers)(&mut r);
    let title=o.title.as_bytes().iter().map(|x|format!("{x:02x}")).collect::<String>();
    println!("fixture {} {} {} {} {} {} {}",GAME.get(),o.start.seed,o.size[0],o.size[1],o.start.args.moths,r.0,title);
    ExitCode::SUCCESS
}
fn admit(data:Vec<u8>)->Result<Vec<u8>,String>{
    mark(3);
    if CASE.get()==3 {Err("admit".into())} else {Ok(data)}
}
// BODIES
fn main(){
    for variant in 0..5{
        let game=[0,1,2,0,1][variant];
        GAME.set(game);
        for case in 0..if variant<3{1}else{4}{
            CASE.set(case);
            TRACE.set(0);
            let result=match variant{
                0=>e0::main(),1=>e1::main(),2=>e2::main(),3=>e3::main(),
                _=>e4::main(run::<WharfGame>,admit),
            };
            if result==ExitCode::FAILURE {mark(6)}
            println!("launch {game} {} {case} {}",variant>=3,TRACE.get());
        }
    }
}
