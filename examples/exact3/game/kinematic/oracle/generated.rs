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
    let mut owners=Vec::new();
    let mut parts=Vec::new();
    let mut ranks=Vec::new();
    let mut order=Vec::new();
    for i in 0..1_000_000u32 {
        s=s.wrapping_mul(1664525).wrapping_add(1013904223);
        let bits=match i%16 {
            0=>0, 1=>1, 2=>0x80000000, 3=>0x80000001, 4=>0x7f800000,
            5=>0xff800000, 6=>0x7fc0abcd, 7=>0x7f7fffff, _=>s,
        };
        let x=f32::from_bits(bits);
        let to=f32::from_bits(s.rotate_left(17));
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
        hits.clear(); expected.clear(); owners.clear(); parts.clear(); ranks.clear();
        for j in 0..i%16 {
            let key=s.rotate_left(j%7);
            let owner=Entity{index:key%3,generation:(key>>3)%2};
            let distance=match j%5 {0=>x,1=>-0.,2=>0.,_=>to};
            let mut hit=Hit::new(owner,distance,Vec3::ZERO,Vec3::ZERO,distance);
            if key&1==1 {hit.part=Some(Part::cell([key as i32,key.rotate_right(7) as i32]));}
            owners.push((u64::from(owner.index)<<32)|u64::from(owner.generation));
            parts.push(hit.part.map_or(0,|p|p.bits()));
            ranks.push(u64::from(distance.to_bits())|(u64::from(hit.part.is_some())<<32));
            hits.push(hit); expected.push(j);
        }
        expected.sort_by(|&ia,&ib| {
            let (a,b)=(&hits[ia as usize],&hits[ib as usize]);
            if penetrating {b.depth.total_cmp(&a.depth).then(a.entity.cmp(&b.entity))}
            else {a.order(b)}
        });
        order.resize(expected.len(),0);
        assert!(k::kin_hits(&ranks,&owners,&parts,&mut order,penetrating).unwrap());
        assert_eq!(order,expected,"sort {i} seed {s}");
        count+=1;
    }
    println!("generated {count}");
}
