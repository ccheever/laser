use exact_game_physics_core::{*,query::{geometry::Work,request::*}};
use exact_game_math::{Vec3,Pose};
use super::{wide::{v,f},geometry::shape};
fn key(index:u32)->EntityKey{EntityKey{index,generation:1}}
pub fn cases(){
    let all=QueryFilter::ALL;println!("pc_all_test(layers: {}, sensors: {}, has_except: {})",all.layers,all.include_sensors,all.except.is_some());
    let z=Vec3::ZERO;
    let x=Vec3::X;
    let y=Vec3::Y;
    let large=Vec3::new(f32::MAX,f32::MAX,0.);
    for planar in [true,false]{
        for (k,a,b,d) in [(0,z,x,8.),(0,z,Vec3::new(f32::NAN,1.,0.),1.),(4,z,Vec3::new(0.,0.,f32::NAN),0.),(0,z,z,1.),(0,z,z,0.),(0,z,x,-2.),(0,z,x,f32::NAN),
            (0,z,Vec3::Z,2.),(0,Vec3::new(f32::NAN,0.,0.),x,0.),(1,large,z,0.),(1,x*6.,z,0.),
            (2,large,z,0.),(2,z,z,0.),(3,z,z,0.),(4,x,y,0.),(4,z,z,0.),(4,z,x,0.),(4,z,x+y,0.),
            (4,z,Vec3::new(2.,2.,2.),0.),(4,z,Vec3::new(0.,2.,2.),0.),(5,z,z,1.),(5,y,z,10.)]{
            let s=ShapeSource::convex(0);
            let pose=Pose::IDENTITY;
            let q=match k{
                0=>Query::Ray{origin:a,direction:b,max_distance:d},
                1=>Query::Sweep{shape:s,pose,delta:a},
                2=>Query::OverlapPoint(a),
                3=>Query::OverlapShape{shape:s,pose},
                4=>Query::OverlapRegion{min:a,max:b},
                _=>Query::Nearest{point:a,max_distance:d}
            };
            for i in [1,3,6]{
                let mut w=Work::default();
                let mut status=0;
                let (mut lo,mut hi)=(z,z);
                let mut h=None;
                match Request::new(q,planar,|_,_|Ok(shape(3))){
                    Ok(r)=>{lo=r.bounds.min;hi=r.bounds.max;h=r.against(&shape(i),&mut w).map(|a|r.hit(key(1),key(2),a));}
                    Err(StepError::Invalid(l))=>status=["","query coordinates","query maximum distance","ray direction","query region","query segment length","query bounds"].iter().position(|&s|s==l).unwrap(),
                    _=>unreachable!()
                }
                println!("pc_request_test(k: {k}, a: {}, b: {}, d: {}, planar: {planar}, i: {i}, status: {status}, lo: {}, hi: {}, parts: {}, features: {}, found: {}, dist: {}, fraction: {}, pos: {}, normal: {})",
                    v(a),v(b),f(d),v(lo),v(hi),w.counts.parts,w.counts.feature_tests,h.is_some(),h.map_or(0,|h|h.distance.to_bits()),h.map_or(0,|h|h.fraction.to_bits()),v(h.map_or(z,|h|h.point)),v(h.map_or(z,|h|h.normal)));
                if status!=0{break;}
            }
        }
    }
    for budget in [0,1,2,3,6]{
        let mut hits=vec![];
        for (i,d) in [2.,1.,1.,-0.,0.,5.,1.].into_iter().enumerate(){
            let h=QueryHit{collider:key(9-i as u32),body:key(2),point:z,normal:z,distance:d,fraction:0.};
            let mut data=String::new();
            for old in &hits{let old:&QueryHit=old;for n in [old.distance.to_bits(),old.collider.index]{for b in n.to_le_bytes(){data+=&format!("\\x{b:02x}");}}}
            let old=hits.clone();
            retain(&mut hits,h,budget);
            let slots=hits.iter().map(|a|format!("\\x{:02x}",old.iter().position(|v|v==a).unwrap_or(old.len()))).collect::<String>();
            let at=hits.iter().position(|a|*a==h).map_or(u32::MAX,|i|i as u32);
            println!("pc_retain_test(keys: b\"{data}\", d: {}, id: {}, budget: {budget}, slots: b\"{slots}\", expected: {})",d.to_bits(),h.collider.index,(u64::from(at)<<32)|hits.len() as u64);
        }
    }
}
