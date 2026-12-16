use exact_game_core::*;
use exact_game_drift::{interactive,Body};
use exact_game_web::{Renderer,WebGame};
pub use interactive::{Args,Receipt,IDENTITY};
mod bindings {include!(env!("TINY_ABI"));}
pub use bindings::ffi as k;
pub struct Drift;
impl Game for Drift {
    type Args=Args;
    fn registration()->Registration {interactive::Drift::registration()}
    fn setup(w:&mut World,args:&Args) {
        let a=k::gwf_setup(args.bodies,args.rest,args.panic_at).unwrap();
        interactive::Drift::setup(w,&Args{bodies:a.bodies,rest:a.rest,panic_at:a.panic_at});
    }
    fn tick(w:&mut World,input:&Input,args:&Args) {
        match k::gwf_tick_mode(w.tick().0,args.panic_at,env!("TINY_OVERFLOW")=="yes").unwrap() {
            0=>interactive::Drift::tick(w,input,args),
            1=>{exact_game_2d::Atlas::new([2,3],[1,1],Vec::new());}
            2=>{
                let mut msg=[0;64];
                let n=k::gwf_panic(args.panic_at,&mut msg).unwrap();
                panic!("{}",std::str::from_utf8(&msg[..n as usize]).unwrap());
            }
            3=>panic!("attempt to add with overflow"),
            _=>unreachable!()
        }
    }
    fn present(w:&Read,p:&mut Present,settings:&Settings){interactive::Drift::present(w,p,settings)}
    fn view(w:&Read,v:&mut ViewTick){interactive::Drift::view(w,v)}
}
impl WebGame for Drift {
    fn producers(r:&mut Renderer){interactive::producers(r)}
    fn identity()->Identity {
        Identity{logic:k::gwf_identity(false).unwrap(),content:k::gwf_identity(true).unwrap()}
    }
    fn inspect(sim:&Sim)->String{
        let w=sim.world();
        let mut bodies=w.query::<&Body>();
        let x=bodies.iter().next().map(|(_,b)|b.position.x.to_bits());
        drop(bodies);
        let [a,b]=w.resource::<Receipt>().pointer;
        let mut dst=[0;128];
        let delivery=cfg!(all(target_arch="wasm32",not(debug_assertions)));
        let n=k::gwf_inspect(delivery,x.is_some(),x.unwrap_or_default(),a,b,&mut dst).unwrap();
        String::from_utf8(dst[..n as usize].to_vec()).unwrap()
    }
}
exact_game_web::export!(Drift);
