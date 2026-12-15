use std::cell::RefCell;
use exact_game_3d::EnvironmentMap;
use exact_game_core::data::Replaced;
mod text;
include!("ibl_cases.rs");
thread_local!{static FILES:RefCell<Vec<u8>>=RefCell::new(vec![])}
fn observe(b:&[u8])->Result<EnvironmentMap,&'static str>{
    let result=EnvironmentMap::from_bytes(b);
    let status=match &result{
        Ok(_)=>0u32,
        Err(s) if s.starts_with("invalid EIBL")=>1,
        Err(s) if s.starts_with("environment map dimensions")=>2,
        Err(s) if s.starts_with("environment map pixel")=>3,
        Err(s) if s.starts_with("environment map max_range")=>4,
        Err(s) if s.starts_with("environment map SH")=>5,
        Err(e)=>panic!("{e}"),
    };
    FILES.with(|list|{
        let mut data=list.borrow_mut();
        data.extend(status.to_le_bytes());
        data.extend((b.len() as u32).to_le_bytes());
        data.extend(b);
        if let Ok(m)=&result{data.extend(encode(m));}
    });
    result
}
fn main(){
    environment_map_round_trips_and_validates();
    seeded_invalid_environment_map_and_mip_bias_are_refused();
    let mut sh=[[0.;3];9];
    for (j,v) in sh.as_flattened_mut().iter_mut().enumerate(){*v=j as f32*0.125-1.75;}
    observe(&eibl_bytes(32,24,32.0,-0.5,sh,&vec![51;3072])).unwrap();
    for j in 0..27{
        let mut broken=sh;
        broken.as_flattened_mut()[j]=f32::INFINITY;
        assert!(observe(&eibl_bytes(32,24,32.,-0.5,broken,&vec![31;3072])).is_err());
    }
    FILES.with(|f|std::fs::write("eibl.bin",&*f.borrow()).unwrap());
    let mut words=vec![];
    let mut source="let glossy = mix(lit_sky(r), lit_hemisphere(r.y), rough);\nlit_hemisphere(n.y) lit_hemisphere(-n.y)\nvar c = lit_sky(d);\nvar c = lit_sky(d) + 1;\nlit_sky(r)".to_owned();
    for item in [&source[..],WGSL]{
        words.extend((item.len() as u32).to_le_bytes());
        words.extend(item.as_bytes());
    }
    insert(&mut source,2026);
    words.extend(source.as_bytes());
    std::fs::write("ibl.bin",words).unwrap();
}
