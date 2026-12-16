use exact_game_core::{Data,Track,Look,Component};
use exact_game_asset::{assets,Picture,Rectangle,Sound,Texture,Model};
use exact_game_derive::components;
assets! {
    pub KEEPER: Picture = "art/keeper.png", facts(frames,size);
    DROP: Sound = code "beep";
    FRAME: Rectangle = "a#b#frame";
    TOP: Texture = "π";
    OBJ: Model = "";
}
#[derive(Clone, Copy,Data)]
#[data(name="saved.wide")]
struct Wide(u32);
#[derive(Clone, Copy, Data)]
struct Auto;
#[derive(Clone,PartialEq)]
struct Glow(Track<f32>);
#[derive(Clone,PartialEq)]
struct Still;
#[derive(Clone,Copy,Data)]
struct Res;
components!{resources:[Res], looks:[Still,Glow], tracks:[Glow(0)], engine_saved:[Auto],saved:[Wide]}
fn main(){
    let handles=[(KEEPER.0,0),(DROP.0,0),(FRAME.picture.0,FRAME.key),(TOP.0,0),(OBJ.0,0)];
    for (d,(id,key)) in ASSETS.iter().zip(handles) {
        println!("A {} {} {} {} {} {} {} {}",d.path,d.kind,d.code as u32,d.line,d.facts.len(),id,key,d.name);
    }
    for (name,idx,id) in [("Wide",Wide::INDEX,Wide::ID),("Auto",Auto::INDEX,Auto::ID),("Glow",Glow::INDEX,Glow::ID),("Still",Still::INDEX,Still::ID),("Res",Res::INDEX,Res::ID)] {
        println!("L {name} {idx} {id}");
    }
    assert!(Still.until().is_none() && list().deadlines.is_some());
    println!("M {} {} {} {}",list().columns.len(),list().looks.len(),list().resources.len(),LIST_ID.0);
}
