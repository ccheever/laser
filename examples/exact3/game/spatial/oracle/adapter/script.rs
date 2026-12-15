// Host bindings for the engine's Game callbacks and typed component borrows.
use exact_game_core::math::{Pose,Quat,Vec3};
use exact_game_core::*;
use exact_game_spatial::{self as spatial,Extent,Filter,Grid,InBox,Layers,RayRequest,Within};
use game_k::shape as k;
struct Cells;
impl Grid for Cells {const CELL:f32=3.;const COARSE:u32=16;}
fn xyz(v:Vec3)->k::SpacePoint3{k::SpacePoint3{x:v.x,y:v.y,z:v.z}}
fn vec(v:k::SpacePoint3)->Vec3{Vec3::new(v.x,v.y,v.z)}
fn spawn(w:&mut World,key:u64)->Entity{
    let rolls=["x","y","z","turn","size","h","layer","which"].map(|tag|w.roll(key,tag));
    let s=k::game_space_spawn(&rolls).unwrap();
    assert!(s.ok);
    let pose=Pose{translation:vec(s.position),rotation:Quat{x:s.zero,y:s.zero,z:s.sine,w:s.cosine},..Pose::IDENTITY};
    let e=w.spawn((Transform(pose),Extent{half:vec(s.half)}));
    if s.layer!=0{w.insert(e,Layers(s.layer));}
    e
}
fn draw(w:&World,key:u64,tag:&str)->Entity{
    let all:Vec<_>=w.query::<&Extent>().iter().map(|r|r.0).collect();
    all[k::game_space_draw(w.roll(key,tag),u32::try_from(all.len()).expect("swarm size")).unwrap() as usize]
}
struct Swarm;
impl Game for Swarm{
    type Args=();
    fn registration()->Registration{
        let cfg=k::game_space_swarm().unwrap();
        assert_eq!((cfg.cell,cfg.coarse),(Cells::CELL,Cells::COARSE));
        spatial::register::<Cells>(Registration::new())
    }
    fn setup(w:&mut World,_:&()){
        let cfg=k::game_space_swarm().unwrap();
        let all:Vec<_>=(0..cfg.population).map(|i|spawn(w,i.into())).collect();
        for (i,e) in all.iter().enumerate(){
            if let Some(p)=all.get(k::game_space_parent(u32::try_from(i).expect("swarm index")).unwrap() as usize){let _=w.set_parent(*e,Some(*p));}
        }
    }
    fn tick(w:&mut World,_:&Input,_:&()){
        let cfg=k::game_space_swarm().unwrap();
        let hunters:Vec<_>=w.query::<&Layers>().iter().filter(|(_,l)|l.0==cfg.hunter_layer).map(|r|r.0).take(cfg.hunters as usize).collect();
        for e in hunters{
            let at=w.require::<WorldPose>(e).0.translation;
            let prey=spatial::of(w).nearest(at,Some(cfg.prey_max),1,Filter::layers(cfg.prey_layer).except(e));
            if let Some(n)=prey.first(){
                let to=w.require::<WorldPose>(n.entity).0.translation;
                if w.parent(e).is_none(){
                    w.require_mut::<Transform>(e).0.translation=vec(k::game_space_chase(xyz(at),xyz(to)).unwrap());
                    w.propagate();
                }
            }
        }
        for j in 0..u64::from(cfg.movers){
            let e=draw(w,j,"mover");
            let (x,y)=(w.roll(j,"dx"),w.roll(j,"dy"));
            if let Some(mut pose)=w.get_mut::<Transform>(e){
                pose.0.translation=vec(k::game_space_move(xyz(pose.0.translation),x,y).unwrap());
            }
        }
        let key=k::game_space_replacement(w.tick().0).unwrap();
        if key!=0{w.despawn(draw(w,0,"gone"));spawn(w,key);}
    }
}
fn survey(w:&mut World,h:&mut k::GDSip){
    let v=spatial::of(w);
    let cfg=k::game_space_swarm().unwrap();
    let mut within=Vec::new();
    let mut boxes=Vec::new();
    let mut rays=Vec::new();
    let mut answer=|op,e:Entity,d,p,n|*h=k::game_space_hash_answer(h,op,e.index,e.generation,d,xyz(p),xyz(n)).unwrap();
    for j in 0..cfg.singles+3*cfg.width{
        let q=k::game_space_survey(j).unwrap();
        let (a,b)=(vec(q.a),vec(q.b));
        let f=if q.mask==u32::MAX{Filter::ALL}else{Filter::layers(q.mask)};
        match q.op{
            0=>for e in v.within(a,q.distance,f){answer(q.op,e,0.,Vec3::ZERO,Vec3::ZERO)},
            1=>for e in v.in_box(a,b,f){answer(q.op,e,0.,Vec3::ZERO,Vec3::ZERO)},
            2=>for n in v.nearest(a,None,q.k as usize,f){answer(q.op,n.entity,n.distance,Vec3::ZERO,Vec3::ZERO)},
            3=>for r in v.ray(a,b,Some(q.distance),f){answer(q.op,r.entity,r.distance,r.point,r.normal)},
            4=>if let Some(r)=v.ray_first(a,b,Some(q.distance),f){answer(q.op,r.entity,r.distance,r.point,r.normal)},
            5=>within.push(Within{center:a,radius:q.distance,filter:f}),
            6=>boxes.push(InBox{min:a,max:b,filter:f}),
            7=>rays.push(RayRequest{origin:a,direction:b,max:Some(q.distance),filter:f}),
            _=>unreachable!(),
        }
    }
    let mut a=vec![vec![];within.len()];
    let mut b=vec![vec![];boxes.len()];
    let mut c=vec![vec![];rays.len()];
    v.within_each(&within,&mut a);v.in_box_each(&boxes,&mut b);v.ray_each(&rays,&mut c);
    for e in a.into_iter().flatten(){answer(5,e,0.,Vec3::ZERO,Vec3::ZERO);}
    for e in b.into_iter().flatten(){answer(6,e,0.,Vec3::ZERO,Vec3::ZERO);}
    for r in c.into_iter().flatten(){answer(7,r.entity,r.distance,r.point,r.normal);}
}
pub fn digest()->u64{digest_with(|_|{})}
pub fn digest_with(prepare:impl FnOnce(&mut Sim))->u64{
    let cfg=k::game_space_swarm().unwrap();
    let mut sim=Sim::new::<Swarm>((),cfg.seed,Identity::default()).expect("the script's registration");
    prepare(&mut sim);
    let mut h=k::game_space_hash_start().unwrap();
    for _ in 0..cfg.ticks{sim.step(1);sim.edit(|w|survey(w,&mut h));}
    k::game_space_hash_end(&h,sim.hash()).unwrap()
}
