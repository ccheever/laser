// Apply the same edits to a registered World and to a borrowed K page.
// The expected descriptor is derived only from World's public read.
use exact_game_collide::{self as collide, Collider, Shape};
use exact_game_core::{Entity, Game, Identity, Input, Registration, Sim, Transform, World};
use exact_game_math::{Pose, Vec3};
use exact_game_spatial::Grid;
mod k { include!(concat!(env!("S"), "/abi/port.rs")); }

struct Two;
impl Grid for Two { const CELL:f32=2.; const COARSE:u32=64; }
struct Empty;
impl Game for Empty {
    type Args=();
    fn registration()->Registration { collide::register::<Two>(Registration::new()) }
    fn setup(_: &mut World,_:&()) {}
    fn tick(_: &mut World,_:&Input,_:&()) {}
}

fn id(e:Entity)->u64 { (u64::from(e.generation)<<32)|u64::from(e.index) }

fn words(c:Collider)->[u32;10] {
    let (tag,a,b,d)=match c.shape {
        Shape::Sphere{radius}=>(0,radius,0.,0.),
        Shape::Capsule{radius,half_height}=>(1,radius,half_height,0.),
        Shape::Box{half}=>(2,half.x,half.y,half.z),
        _=>unreachable!(),
    };
    [tag,a.to_bits(),b.to_bits(),d.to_bits(),c.offset.x.to_bits(),c.offset.y.to_bits(),
     c.offset.z.to_bits(),c.on,c.touches,u32::from(c.sensor)]
}

fn main() {
    let mut sim=Sim::new::<Empty>((),1,Identity::default()).unwrap();
    let mut checks=0;
    sim.edit(|w|{
        let entities:Vec<_>=(0..130).map(|_| w.spawn(Transform(Pose::IDENTITY))).collect();
        let first=entities[0].index;
        let g:Vec<_>=entities.iter().enumerate().map(|(i,e)| {
            assert_eq!(e.index,first+i as u32);
            e.generation
        }).collect();
        let mut rows=vec![k::CoCollider::default();g.len()];
        let mut present=[0u64;3];
        for phase in 0..3 {
            for (i,&e) in entities.iter().enumerate() {
                if phase==2 {
                    assert!(w.remove::<Collider>(e).is_some());
                    assert!(k::co_collider_remove(&g,&mut present,first,id(e)).unwrap());
                } else {
                    let r=(i as f32+1.)/8.;
                    let (shape,ks)=match (i+phase)%3 {
                        0=>(Shape::Sphere{radius:r},k::co_sphere(r.to_bits())),
                        1=>(Shape::Capsule{radius:r,half_height:2.},k::co_capsule(r.to_bits(),2f32.to_bits())),
                        _=>(Shape::Box{half:Vec3::new(r,3.,4.)},k::co_box(r.to_bits(),3f32.to_bits(),4f32.to_bits())),
                    };
                    let ks=ks.unwrap();
                    let (c,row)=if (i+phase)%2==0 {
                        (Collider::sensor(shape),k::co_collider_sensor(&ks))
                    } else { (Collider::new(shape),k::co_collider_new(&ks)) };
                    let off=Vec3::new(-0.,r,-r);
                    let on=1u32.rotate_left(i as u32);
                    let touches=!(i as u32);
                    w.insert(e,c.at(off).on(on).touches(touches));
                    let row=k::co_collider_at(&row.unwrap(),off.x.to_bits(),off.y.to_bits(),off.z.to_bits()).unwrap();
                    let row=k::co_collider_on(&row,on).unwrap();
                    let row=k::co_collider_touches(&row,touches).unwrap();
                    assert!(k::co_collider_store(&mut rows,&g,&mut present,first,id(e),&row).unwrap());
                }
            }
            for &e in &entities {
                for key in [e,Entity{generation:e.generation^1,..e}] {
                    let expected=w.get::<Collider>(key).map(|v| words(*v));
                    let mut out=[0xdeadbeef;10];
                    let ok=k::co_collider_read(&rows,&g,&present,first,id(key),&mut out).unwrap();
                    assert_eq!(ok,expected.is_some());
                    assert_eq!(out,expected.unwrap_or([0xdeadbeef;10]));
                    checks+=1;
                }
            }
        }
    });
    assert_eq!(checks,780);
    println!("{checks}");
}
