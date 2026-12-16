    fn owner(w:&World,e:Entity)->Result<Option<(Entity,Pose)>,StepError>{
        let mut at=e;
        let mut step=kp::p3_owner_begin().unwrap();
        loop {
            let parent=w.parent(at);
            let pose=w.get::<Transform>(at);
            step=kp::p3_owner_next(&step,w.has::<RigidBody3D>(at),parent.is_some(),
                pose.is_some(),&body::kp(pose.map_or(Pose::IDENTITY,|p|p.0))).unwrap();
            match step.action {
                0=>at=parent.unwrap(),
                1=>return Ok(Some((at,body::rp(step.local)))),
                2=>return Ok(None),
                3=>{body::status(step.status)?;unreachable!()},
                _=>unreachable!(),
            }
        }
    }
