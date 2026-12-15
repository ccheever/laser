use exact_game_steer::*;
fn main(){
    std::panic::set_hook(Box::new(|_|{}));
    let inputs=include!(concat!(env!("S"),"/limits.rs"));
    let mut seed=93u32;
    for (s,r,h) in inputs.into_iter().chain([(0.,0.,1),(1.,1.,u32::MAX),(-1.,1.,2),(1.,-1.,2)])
        .chain((0..8).map(|_|{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);(1.,1.,seed)})){
        let v=std::panic::catch_unwind(||Limits::new(s,r,h));
        let (code,dt)=match v{
            Ok(l)=>(0,l.dt().to_bits()),
            Err(e)=>{
                let text=e.downcast_ref::<String>().map(String::as_str).or_else(||e.downcast_ref::<&str>().copied()).unwrap();
                (if text.contains("max_speed"){1}else if text.contains("turn_rate"){2}else{assert!(text.contains("hz"));3},0)
            }
        };
        println!("st_case(s: {},r: {},h: {h},code: {code},dt: {dt})",s.to_bits(),r.to_bits());
    }
}
