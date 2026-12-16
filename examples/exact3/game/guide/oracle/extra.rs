fn bits(pair:[f32;2])->[u32;2] {pair.map(f32::to_bits)}
fn main() {
    let special=[-0f32,0.,f32::INFINITY,f32::NEG_INFINITY,f32::NAN,f32::from_bits(1),f32::MAX,f32::MIN,-1.,1.];
    let mut n=0;
    for edge in special {
        for i in 0..4 {
            let mut v=[2f32,3.,5.,7.];
            v[i]=std::hint::black_box(edge);
            let [x,y,tx,ty]=v;
            let mut p=[0.;3];
            assert!(k::guide_pose(x,y,&mut p).unwrap());
            let at=exact_game_guide::physics::at(x,y).translation;
            assert_eq!(p.map(f32::to_bits),[at.x,at.y,at.z].map(f32::to_bits));
            let mut velocity=[0.;2];
            for (mode,want) in [[tx,y],[0.,0.],[tx,ty]].into_iter().enumerate(){
                assert!(k::guide_actor(mode as u32,x,y,tx,ty,&mut velocity).unwrap());
                assert_eq!(bits(velocity),bits(want));
            }
            for wobble in [0u64,1] {
                assert_eq!(k::guide_tick(u64::MAX,wobble,x,y,tx,&mut velocity).unwrap(),0);
                let jitter=if wobble & 1 == 0 {-0.01} else {0.01};
                assert_eq!(bits(velocity),bits([x+jitter,y+tx]));
            }
            assert_eq!(k::guide_shift(x,y).unwrap().to_bits(),(x+y).to_bits());
            assert_eq!(k::guide_lift(x,b"guide.nudge",true,y).unwrap().to_bits(),(x+y).to_bits());
            assert_eq!(k::guide_motion_axis(x,60).unwrap().to_bits(),(x/60.).to_bits());
            assert_eq!(k::guide_pointer(192,edge).unwrap().to_bits(),(192f32/edge).to_bits());
            let mut r=[0.;6];
            assert_eq!(k::guide_motion(x,true,true,&mut r).unwrap(),7);
            assert_eq!(r[0].to_bits(),(x+0.02).to_bits());
            assert_eq!(k::guide_publish(x,y,1,1,true).unwrap(),x!=y);
            n+=1;
        }
    }
    println!("{n}");
}
