use exact_game_core::{math::Vec3,data::{find,Replaced}};
include!("bounce_body.rs");

fn main(){
    std::panic::set_hook(Box::new(|_|{}));
    let mut bytes=vec![];
    for i in 0..48 {
        let mut light=DiffuseBounce::default();
        let p=&mut light.patches[i%4];
        p.centre=Vec3::new(-1.,2.,-3.);
        p.half_size=[4.,8.];
        p.radiance=[5.,6.,7.];
        if i>=4 {
            let v=[-1.,f32::INFINITY,f32::NAN,f32::NEG_INFINITY,-0.0][(i/8)%5];
            match i%8 {
                0=>p.centre.x=v,1=>p.centre.y=v,2=>p.centre.z=v,
                3=>p.half_size[0]=v,4=>p.half_size[1]=v,
                j=>p.radiance[j-5]=v
            }
        }
        for p in light.patches {
            let c=p.centre;
            for f in [c.x,c.y,c.z].into_iter().chain(p.half_size).chain(p.radiance){
                bytes.extend(f.to_le_bytes());
            }
        }
        match std::panic::catch_unwind(||light.encode()){
            Ok(data)=>{bytes.extend(0u32.to_le_bytes());bytes.extend(data);}
            Err(err)=>{
                let why=err.downcast_ref::<&str>().unwrap();
                let code=match *why{
                    "negative bounce size or radiance"=>1u32,
                    "non-finite bounce patch"=>2,
                    _=>unreachable!()
                };
                bytes.extend(code.to_le_bytes());
                bytes.extend([0;128]);
            }
        }
    }
    std::fs::write("patches.bin",bytes).unwrap();
    let mut text=vec![];
    for slot in [3,0,128,u32::MAX]{
        for suffix in [";", " * m[5].w;"] {
            let mut src=format!("c += ambient * l[4].w{suffix}");
            text.extend(slot.to_le_bytes());
            text.extend((src.len() as u32).to_le_bytes());
            text.extend(src.as_bytes());
            add_bounce(&mut src,slot);
            text.extend((src.len() as u32).to_le_bytes());
            text.extend(src.as_bytes());
        }
    }
    std::fs::write("bounce.bin",text).unwrap();
    let mut listing=vec![];
    for l in [exact_game_3d::bounce_list(), exact_game_3d::cloud_shadow_list()] {
        listing.extend(l.id.0.to_le_bytes());
        listing.extend(l.looks[0].id.to_le_bytes());
        println!("{} {}",l.name,l.looks[0].name);
    }
    std::fs::write("lists.bin",listing).unwrap();
}
