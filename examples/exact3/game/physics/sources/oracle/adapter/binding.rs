    use exact_game_collide::Collider;
    use exact_game_core::{math::Vec3, Transform};
    use exact_game_physics_core::KinematicTarget;
    use crate::windows::{motion,pose,vector};
    let owner=b.collider;
    let check=|code:u32|match code{
        0=>Ok(()),
        4=>Err(Refusal::local(3,owner,None,"")),
        _=>Err(Refusal::local(2,owner,None,match code{
            1=>"source collider is not live",
            2=>"source material",
            3=>"offset or sensor source collider",
            5=>"nonplanar source placement",
            6=>"source root is not a live root",
            7=>"offset source in its root",
            8=>"source is outside its root",
            _=>"source motion disagrees with its rigid root",
        })),
    };
    let wire=motion(m,planar);
    let alive=w.alive(owner);
    let c=alive.then(||w.get::<Collider>(owner)).flatten();
    check(k::ps_check_binding(alive,b.friction,b.restitution,c.as_ref().is_some_and(|c|c.sensor),
            &vector(c.map_or(Vec3::ZERO,|c|c.offset)),&wire).unwrap())?;
    let root=b.root.unwrap_or(owner);
    let live=w.alive(root);
    check(k::ps_root(live,live && w.parent(root).is_some()).unwrap())?;
    let read=|e|pose(w.get::<Transform>(e).map_or(Pose::IDENTITY,|p|p.0));
    let current=read(root);
    let mut at=owner;
    while at!=root {
        let body=kind(at).is_some();
        let parent=w.parent(at);
        check(k::ps_ancestor(body,&read(at),parent.is_some()).unwrap())?;
        at=parent.unwrap();
    }
    let target=w.get::<KinematicTarget>(root).and_then(|t|(t.active!=0).then(||pose(t.pose)));
    let code=match (b.root,m){
        (None,SourceMotion::Fixed)|(Some(_),SourceMotion::Advance{..}|SourceMotion::Jump{..})=>kind(root).map_or(256,u32::from),
        _=>256,
    };
    if k::ps_agrees(b.root.is_some(),code,&current,target.as_ref().map_or(&[][..],|a|a.as_slice()),&wire).unwrap(){Ok(())}else{check(9)}
