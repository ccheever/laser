use super::*;
use crate::k;
include!("height.rs");
include!("glow.rs");

fn compare(want:f32,got:f32,x:f32,z:f32) {
    if want.is_nan() && got.is_nan(){return}
    assert_eq!(want.to_bits(),got.to_bits(),"x={:08x}, z={:08x}",x.to_bits(),z.to_bits());
}

#[test]
fn generated_floats(){
    let special=[0.,-0.,f32::INFINITY,f32::NEG_INFINITY,f32::NAN,f32::from_bits(1),-f32::from_bits(1)];
    let mut seed=20292u32;
    let mut count=0usize;
    for i in 0..8192 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let x=special.get(i).copied().unwrap_or(f32::from_bits(seed));
        let z=special.get(i).copied().unwrap_or(f32::from_bits(seed.rotate_left(11)));
        let (s,c)=sin_cos(x);
        let turn=k::gm_sin_cos(x).unwrap();
        compare(s,turn.sine,x,z);
        compare(c,turn.cosine,x,z);
        compare(powf(x,z),k::gm_powf(x,z).unwrap(),x,z);
        compare(height(x,z),k::ct_height(x,z).unwrap(),x,z);
        let mood=[Mood::GoldenHour,Mood::Day,Mood::Twilight,Mood::Night][i%4];
        let mut got=[0.;6];
        assert!(k::ct_glow(mood as u32,x,&mut got).unwrap());
        for (a,b) in reference_glow(mood,x).into_iter().zip(got){compare(a,b,x,z);}
        let expected=reference_glow(mood,x);
        for (cursor,color,op) in [
            (14,[expected[3],expected[5],expected[2]],2),
            (19,[expected[0],expected[1],expected[2]],2),
            (20,[1.,0.64,0.26],3)
        ] {
            let mut row=k::CtDraw{cursor,..Default::default()};
            assert_eq!(k::ct_draw(&mut row,&got,&mut [0.;8],&mut [0;16]).unwrap(),op);
            for (a,b) in color.into_iter().zip([row.r,row.g,row.b]){compare(a,b,x,z)}
            if op==3{compare(expected[4],row.gain,x,z)}
        }
        // The intermediate loan also accepts arbitrary channel bit patterns.
        let mut arbitrary=[0.;6];
        for (j,v) in arbitrary.iter_mut().enumerate(){
            *v=special.get(i).copied().unwrap_or(f32::from_bits(seed.rotate_left(j as u32)));
        }
        for (shape,indices) in [(6,[3,5,2]),(15,[0,1,2])]{
            let mut rgb=[0.;3];
            assert!(k::ct_emission(shape,13,&arbitrary,&mut rgb).unwrap());
            for (index,value) in indices.into_iter().zip(rgb){
                assert_eq!(arbitrary[index].to_bits(),value.to_bits());
            }
        }
        count+=1;
    }
    std::fs::write(concat!(env!("PORT"),"/float-count"),count.to_string()).unwrap();
}

#[test]
fn generated_turns(){
    let mut seed=7612u32;
    let mut count=0usize;
    for stride in [0,1,7,8,9,24,128,255]{
        let mut sim=Sim::new::<TheGame>(Args{paused:false,stride},SEED,IDENTITY).unwrap();
        let mut state=k::CtTurn{rover:k::CtRover{x:-24,z:72,target_x:-24,target_z:72},..Default::default()};
        for _ in 0..64{
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let mask=seed>>27;
            for (bit,key) in ["right","left","back","forward","mood"].iter().enumerate(){
                if mask&(1<<bit)!=0{
                    for kind in [InputKind::Pressed(key.to_string()),InputKind::Released(key.to_string())]{
                        sim.input(InputEvent{at:sim.tick(),player:Player(0),kind}).unwrap();
                    }
                }
            }
            sim.step(1);
            let op=k::ct_turn(&mut state,true,0,mask,stride.into()).unwrap();
            let world=sim.world();
            let r=*world.query::<&Rover>().iter().next().unwrap().1;
            assert_eq!(state.mood,world.resource::<SkyMood>().mood as u32,"{seed} {mask}");
            assert_eq!(state.rover,k::CtRover{x:r.x,z:r.z,target_x:r.target_x,target_z:r.target_z},"{seed} {mask}");
            if op&2!=0{
                let t=world.query::<&Transform>().iter().next().unwrap().1.0.translation;
                compare(t.x,state.x,t.x,t.z);
                compare(t.z,state.z,t.x,t.z);
            }
            count+=1;
        }
    }
    std::fs::write(concat!(env!("PORT"),"/turn-count"),count.to_string()).unwrap();
}
