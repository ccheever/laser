// The check extracts the original private comparisons from the pinned
// character module. Only the seed lookup and World callbacks are stubbed.
use exact_game_core::math::Vec3;
use exact_game_physics_kinematic::Character;
#[allow(dead_code)]
mod k { include!(concat!(env!("S"),"/abi/port.rs")); }
enum Seed { SlopeLoose, NeverRests, Unrounded }
fn has(bits:u32, seed:Seed) -> bool { bits & (1 << seed as u32) != 0 }
struct Probe { cos:f32, least:f32, flags:u32 }
include!(concat!(env!("S"),"/comparisons.rs"));

fn main() {
    let mut s=0x4b1d_1135u32;
    let mut count=0;
    use exact_game_collide::{Hit,Part};
    use exact_game_core::Entity;
    let mut hits=Vec::new();
    let mut expected=Vec::new();
    let mut rows=Vec::new();
    let special=|i:u32,random:u32| f32::from_bits(match i%16 {
        0=>0, 1=>1, 2=>0x80000000, 3=>0x80000001, 4=>0x7f800000,
        5=>0xff800000, 6=>0x7fc0abcd, 7=>0x7f7fffff, _=>random,
    });
    let mut motion=Vec::new();
    let mut keys=Vec::new();
    let mut order=Vec::new();
    let mut by_entity=Vec::new();
    for i in 0..1_000_000u32 {
        s=s.wrapping_mul(1664525).wrapping_add(1013904223);
        let bits=match i%16 {
            0=>0, 1=>1, 2=>0x80000000, 3=>0x80000001, 4=>0x7f800000,
            5=>0xff800000, 6=>0x7fc0abcd, 7=>0x7f7fffff, _=>s,
        };
        let x=f32::from_bits(bits);
        let to=special(i+5,s.rotate_left(17));
        let p=Probe{cos:(s&65535) as f32/65536.,least:f32::from_bits(s&0x7f7fffff),flags:i/3%8};
        let near=|v:f32| match i%3 {0=>v.next_down(),1=>v,_=>v.next_up()};
        let loose=has(p.flags,Seed::SlopeLoose);
        let y=near(p.cos-if loose {1e-4} else {SLOPE});
        let distance=near(p.least);
        assert_eq!(k::kin_walkable(y,p.cos,loose).unwrap(),p.walkable(Vec3::new(0.,y,0.)),"slope {i} {s}");
        assert_eq!(k::kin_makes(distance,p.least,has(p.flags,Seed::NeverRests)).unwrap(),p.makes(distance),"rest {i} {s}");
        let v=Vec3::new(p.cos,0.,0.);
        let w=k::GMV3{x:p.cos,y:0.,z:0.};
        let room=near(p.cos*SLOPE);
        assert_eq!(k::kin_commit_direct(w,w,room,has(p.flags,Seed::Unrounded)).unwrap(),p.direct(v,v,room),"rounding {i} {s}");
        let a=Character::new(x,to);
        let b=k::kin_character_new(x,to).unwrap();
        for (actual,expected) in [(k::kin_toward(x,to).unwrap(),toward(x,to)),(b.radius,a.radius),(b.height,a.height),
            (b.slope,a.slope),(b.step,a.step),(b.skin,a.skin),(b.snap,a.snap)] {
            assert!(actual.is_nan() && expected.is_nan() || actual.to_bits()==expected.to_bits(),
                "case {i} x={bits:08x} to={:08x}: {actual:?} vs {expected:?}",to.to_bits());
        }
        assert_eq!((b.touches,b.planar),(a.touches,a.plane.is_some() as u32));
        // Include equal keys, colliders, parts, both signed zeros and NaNs.
        let penetrating=i&16!=0;
        hits.clear(); expected.clear(); rows.clear();
        for j in 0..i%16 {
            let key=s.rotate_left(j%7);
            let owner=Entity{index:key%3,generation:(key>>3)%2};
            let distance=match j%5 {0=>x,1=>-0.,2=>0.,_=>to};
            let depth=special(i+j+2,key);
            let point=Vec3::new(special(i+j,key),special(i+j+3,!key),special(i+j+4,s));
            let normal=Vec3::new(special(i+j+5,key),special(i+j+6,!key),special(i+j+7,s));
            let mut hit=Hit::new(owner,distance,point,normal,depth);
            hit.exact=key&2!=0;
            if key&1==1 {hit.part=Some(Part::cell([key as i32,key.rotate_right(7) as i32]));}
            rows.push(k::KinHitRow{
                owner:(u64::from(owner.index)<<32)|u64::from(owner.generation),
                part:hit.part.map_or(0,|p|p.bits()),present:hit.part.is_some().into(),exact:hit.exact.into(),
                distance:distance.to_bits(),depth:depth.to_bits(),px:point.x,py:point.y,pz:point.z,nx:normal.x,ny:normal.y,nz:normal.z,sequence:0
            });
            hits.push(hit); expected.push(j);
        }
        expected.sort_by(|&ia,&ib| {
            let (a,b)=(&hits[ia as usize],&hits[ib as usize]);
            if penetrating {b.depth.total_cmp(&a.depth).then(a.entity.cmp(&b.entity))}
            else {a.order(b)}
        });
        assert_eq!(k::kin_hits(&mut rows,penetrating).unwrap() as usize,expected.len());
        for (row,&j) in rows.iter().zip(&expected) {
            let h=&hits[j as usize];
            assert_eq!(row.sequence,j,"sort {i} seed {s}");
            assert_eq!((row.owner,row.part,row.present,row.exact),
                ((u64::from(h.entity.index)<<32)|u64::from(h.entity.generation),
                 h.part.map_or(0,|p|p.bits()),h.part.is_some().into(),h.exact.into()));
            assert_eq!([f32::from_bits(row.distance),f32::from_bits(row.depth),row.px,row.py,row.pz,row.nx,row.ny,row.nz].map(f32::to_bits),
                [h.distance,h.depth,h.point.x,h.point.y,h.point.z,h.normal.x,h.normal.y,h.normal.z].map(f32::to_bits),
                "payload {i} seed {s}");
        }
        motion.clear();
        motion.extend(hits.iter().map(|h|k::KinMotionRow{entity:(u64::from(h.entity.index)<<32)|u64::from(h.entity.generation),
            x:h.point.x,y:h.point.y,z:h.point.z}));
        let given=i&32!=0;
        by_entity.clear();
        by_entity.extend_from_slice(&hits);
        if !given {by_entity.sort_by_key(|h|h.entity);}
        order.resize(hits.len(),0); keys.resize(hits.len(),0);
        assert!(k::kin_motion_rows(&mut motion,&mut keys,&mut order,given).unwrap());
        for (row,h) in motion.iter().zip(&by_entity) {
            assert_eq!(row.entity,(u64::from(h.entity.index)<<32)|u64::from(h.entity.generation));
            assert_eq!([row.x,row.y,row.z].map(f32::to_bits),[h.point.x,h.point.y,h.point.z].map(f32::to_bits),"move {i} seed {s}");
        }
        // Exercise the original benchmark's final sort and println with a
        // deterministic clock. Include signed zeros, both infinities and
        // the two signs of NaN, followed by finite nanosecond durations.
        let op=i%3;
        let what=["raycast","sweep","walk"][op as usize];
        let edges=[0.,-0.,f64::INFINITY,f64::NEG_INFINITY,f64::NAN,-f64::NAN,
            f64::from_bits(1),f64::MAX,f64::MIN,0.125,0.375,0.005,123456.5];
        let inputs=std::array::from_fn(|j| {
            if i<edges.len() as u32*3 {return edges[i as usize/3]}
            let n=s.wrapping_mul(j as u32+1).rotate_left(j as u32);
            if i%8==0 && j<edges.len(){return edges[j]}
            let us=std::time::Duration::from_nanos(n as u64).as_secs_f64()*1e6/100.;
            if i%4==0 && j<16 {-us} else {us}
        });
        let (word,want)=rust_timing(what,inputs);
        let med=k::kin_median(&inputs.map(f64::to_bits)).unwrap();
        assert_eq!(med.to_bits(),word,"median {i}");
        let mut buf=[0;400];
        let n=k::kin_timing(op,med,&mut buf).unwrap();
        assert_eq!(&buf[..n as usize],want.as_bytes(),"timing {i}");
        count+=1;
    }
    println!("generated {count}");
}
