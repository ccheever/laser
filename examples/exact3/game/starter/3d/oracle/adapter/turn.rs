        let mut held=0;
        let mut pressed=0;
        for (i,key) in ["right","left","back","forward","mood"].iter().enumerate(){
            held|=u32::from(player.held(key))<<i;
            pressed|=u32::from(player.pressed(key))<<i;
        }
        let found=world.query::<&Rover>().iter().next().map(|(id,r)|(id,*r));
        let rover=found.map(|(_,r)|k::CtRover{x:r.x,z:r.z,target_x:r.target_x,target_z:r.target_z}).unwrap_or_default();
        let mut state=k::CtTurn{rover,mood:world.resource::<SkyMood>().mood as u32,..Default::default()};
        let op=k::ct_turn(&mut state,found.is_some(),held,pressed,args.stride.into()).unwrap();
        if op&4!=0{
            let mood=[Mood::GoldenHour,Mood::Day,Mood::Twilight,Mood::Night][state.mood as usize];
            world.resource_mut::<SkyMood>().mood=mood;
            world.emit("mood",MoodChanged{mood});
        }
        if op&3==0{return}
        let (id,_)=found.unwrap();
        let k::CtRover{x,z,target_x,target_z}=state.rover;
        *world.require_mut::<Rover>(id)=Rover{x,z,target_x,target_z};
        if op&2!=0{
            let t=&mut world.require_mut::<Transform>(id).0.translation;
            t.x=state.x;
            t.z=state.z;
        }
        if op&3==3{world.emit("arrived",Arrived{x,z});}
    }
