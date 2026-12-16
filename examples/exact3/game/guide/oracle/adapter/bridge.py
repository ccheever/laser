import shutil
def adapt(source,dst,replace):
    # Keep the exact included chapter text for the guide's own source tests.
    for p in (source/'src').glob('*.rs'):shutil.copyfile(p,dst/p.name)
    shutil.copyfile(source/'SPATIAL.md',dst.parent/'SPATIAL.md')
    shutil.copyfile(source.parent/'GUIDE.md',dst.parent.parent/'GUIDE.md')
    s=(dst/'lib.rs').read_text().replace('pub mod physics;', '#[path="solver.rs"] pub mod physics;')
    s=s.replace('dots: 8,','dots:k::guide_defaults().unwrap() as u16,',1)
    s=s.replace('args.dots > 0,','k::guide_valid(args.dots.into()).unwrap(),')
    s=s.replace('let x = f32::from(index % 8) * 0.2 - 0.7;','let mut pair=[0.;2];assert!(k::guide_setup(index.into(),&mut pair).unwrap());')
    s=s.replace('let y = f32::from(index / 8) * 0.2 + 0.5;','let [x,y]=pair;')
    s=s.replace('vec![0, 6_000, 0]','(0..3).map(|i|k::guide_samples(i).unwrap() as i16).collect::<Vec<_>>()')
    s=s.replace('world.require_mut::<Actor>(entity).velocity.x = x;', '''let mut a=world.require_mut::<Actor>(entity);let mut p=[0.;2];
        assert!(k::guide_actor(0,a.velocity.x,a.velocity.y,x,0.,&mut p).unwrap());
        a.velocity=Vec2::new(p[0],p[1]);''')
    s=s.replace('actor.velocity = Vec2::ZERO;', '''let mut p=[0.;2];assert!(k::guide_actor(1,actor.velocity.x,actor.velocity.y,0.,0.,&mut p).unwrap());
    actor.velocity=Vec2::new(p[0],p[1]);''')
    s=s.replace('actor.velocity = others.get(target).unwrap().velocity;', '''let v=others.get(target).unwrap().velocity;let mut p=[0.;2];
        assert!(k::guide_actor(2,actor.velocity.x,actor.velocity.y,v.x,v.y,&mut p).unwrap());
        actor.velocity=Vec2::new(p[0],p[1]);''')
    s=s.replace('if world.has::<Dot>(entity)', 'if k::guide_remove(world.has::<Dot>(entity)).unwrap()')
    i=s.index('    world.resource_mut::<GuideClock>().ticks =')
    j=s.index('\n}',i)
    s=s[:i]+'''    for i in 0.. {
        match k::guide_steps(0,i).unwrap() as u8 {
            b'S'=>steer_actor(world,entity),
            b'I'=>apply_input(world,input,entity,wobble),
            b'Q'=>count_nearby(world,args,entity),
            b'M'=>move_and_contact(world,entity),
            b'A'=>{let _=advance_animation(world,entity);},
            b'O'=>send_outputs(world,input,entity),
            0=>break,
            _=>unreachable!()
        }
    }'''+s[j:]
    i=s.index('    let jitter =')
    j=s.index('\n}',i)
    s=s[:i]+'''    let mut v=[0.;2];
    let next=k::guide_tick(world.tick().0,wobble,x,y,lift,&mut v).unwrap();
    world.resource_mut::<GuideClock>().ticks=next;
    world.require_mut::<Actor>(entity).velocity=Vec2::new(v[0],v[1]);'''+s[j:]
    for arg in ['x','y','width','height']:
        s=s.replace(arg+' as f32 / units','k::guide_pointer('+arg+'.into(),units).unwrap()')
    s=replace(s,'pub fn guide_atlas()', '''let colours:[[u8;4];4]=std::array::from_fn(|i|k::guide_art(i as u32).unwrap().to_le_bytes());
    Atlas::flat(1,2,&colours)''')
    s=s.replace('if let Some(target) = target {','let view_flags=k::guide_view(target.is_some(),read.tick().0).unwrap(); if view_flags&1!=0 {let target=target.unwrap();')
    s=s.replace('if read.tick() == Tick(1) {','if view_flags&2!=0 {')
    i=s.index('    let batches = if args.wasteful_query')
    j=s.index('    world.with_scratch',i)
    s=s[:i]+'    let batches=k::guide_batches(args.wasteful_query,args.dots.into()).unwrap() as usize;\n'+s[j:]
    s=s.replace('Vec3::new(velocity.x, velocity.y, 0.0) / world.hz() as f32','Vec3::new(k::guide_motion_axis(velocity.x,world.hz() as u32).unwrap(),k::guide_motion_axis(velocity.y,world.hz() as u32).unwrap(),0.)')
    s=s.replace('if contact.phase == collide::Phase::Began {','if k::guide_contact(0,1,contact.phase==collide::Phase::Began).unwrap()!=0 {')
    s=s.replace('SteerLimits::new(2.0, 4.0,','SteerLimits::new(k::guide_school(0).unwrap(),k::guide_school(1).unwrap(),')
    s=s.replace('.with_weights(1.5, 0.5, 0.25)', '.with_weights(k::guide_school(2).unwrap(),k::guide_school(3).unwrap(),k::guide_school(4).unwrap())')
    s=replace(s,'fn assert_marker_order(','''assert!(k::guide_fade(names.first().map_or(&[],|s|s.as_bytes()),names.get(1).map_or(&[],|s|s.as_bytes()),names.len() as u32).unwrap());''')
    s=s.replace('ticks: 12,','ticks:k::guide_track().unwrap() as _,')
    s=replace(s,'fn send_outputs(','''if input.player(Player(0)).pressed("chime"){
    for i in 0.. {match k::guide_steps(3,i).unwrap() as u8 {
        b'S'=>{world.emit("score",world.tick().0);},
        b'C'=>{world.cue(CHIME,None,());},
        b'H'=>{audio::play(world,HUM).at(entity);},
        0=>break,_=>unreachable!()
    }}}''')
    s=replace(s,'fn identity()', 'Identity{logic:k::guide_host().unwrap(),content:0}')
    s=replace(s,'fn producers(','''for i in 0.. {match k::guide_steps(4,i).unwrap() as u8{
    b'T'=>{renderer.add(Tiles::new(guide_atlas()));},b'S'=>{renderer.add(sprites());},0=>break,_=>unreachable!()
    }}''')
    s=s.replace('48 + u64::from(args.dots) * 2','k::guide_cost(args.dots.into()).unwrap()')
    s=s.replace('for dots in [8, 64] {','for i in 0..2 { let dots=k::guide_sizes(i).unwrap() as u16;')
    s=s.replace('*values.get_mut(17).unwrap() = 9;', '*values.get_mut(17).unwrap()=k::guide_page(17,false).unwrap();')
    s=s.replace('Some(&17)','Some(&k::guide_page(17,true).unwrap())')
    s=s.replace('Layer::from_text([0, 0], "....\\n.==.\\n####", &legend).unwrap()', '''{
    let mut bytes=String::new();
    for y in (0..3).rev(){if y!=2{bytes.push('\\n');} for x in 0..4{bytes.push(legend[k::guide_tile(x,y).unwrap() as usize].0);}}
    Layer::from_text([0,0],&bytes,&legend).unwrap()}''')
    s=s.replace('pose.0.translation.x += dx','pose.0.translation.x=k::guide_shift(pose.0.translation.x,dx).unwrap()')
    s=replace(s,'pub fn check_examples(','''let status=k::guide_check(guide.as_bytes(),source.as_bytes()).unwrap();
    if status==0 {return Ok(());}
    let mut label=[0;32];let len=k::guide_section((status-1)/3,&mut label).unwrap();
    let section=std::str::from_utf8(&label[..len as usize]).unwrap();
    Err(match (status-1)%3 {
    0=>format!("guide source has no '{section}' example"),
    1=>format!("guide source has no end for '{section}' example"),
    _=>format!("guide example '{section}' differs from its compiled source")
    })''')
    (dst/'bridge.rs').write_text(s)
    s=(dst/'physics.rs').read_text()
    fields='max_entity_slots max_bodies max_colliders max_active_pairs max_manifolds max_touching_pairs max_constraint_rows max_impacts max_scratch_bytes max_map_row_slots'.split()
    s=replace(s,'pub fn limits()', 'physics::Limits{'+''.join(f'{key}:k::guide_limits({i}).unwrap() as _,' for i,key in enumerate(fields))+'..Default::default()}')
    s=replace(s,'pub fn at(','''let mut p=[0.;3];assert!(k::guide_pose(x,y,&mut p).unwrap());
    Pose{translation:Vec3::new(p[0],p[1],p[2]),..Pose::IDENTITY}''')
    s=s.replace('half: Vec3::new(x, y, 0.5)','half: Vec3::new(x,y,k::guide_half_depth().unwrap())')
    i=s.index('        let floor =')
    j=s.index('        w.insert_resource(shelf);',i)
    s=s[:i]+'''        let mut bodies=vec![];
        for i in 0..5 {
            let mut args=[0.;4];
            let motion=match k::guide_body(i,&mut args).unwrap(){1=>Motion::Static,2=>Motion::Kinematic,3=>Motion::Dynamic,_=>unreachable!()};
            bodies.push(physics::spawn_body(w,BodyDef::new(motion,at(args[0],args[1])),&[block(args[2],args[3])]).unwrap());
        }
        let mut p=[0.;4];k::guide_body(1,&mut p).unwrap();
        let shelf=Shelf{paddle:bodies[1],boxes:bodies[2..].try_into().unwrap(),paddle_x:p[0],touches:0,seen:None};
'''+s[j:]
    s=s.replace('if player.held("push") {','let mut p=[0.;6];let op=k::guide_motion(shelf.paddle_x,player.held("push"),player.pressed("hop"),&mut p).unwrap();if op&2!=0 {')
    s=s.replace('shelf.paddle_x += 0.02;', 'shelf.paddle_x=p[0];').replace('at(shelf.paddle_x, 0.3)','at(p[0],p[1])')
    s=s.replace('if player.pressed("hop") {','if op&4!=0 {').replace('Vec2::new(0., 4.)','Vec2::new(0.,p[2])')
    s=s.replace('shelf.touches += u32::from(began);','shelf.touches=k::guide_shelf(shelf.touches,began).unwrap();')
    s=s.replace('Vec3::new(-6., 0.2, 0.)','Vec3::new(p[3],p[4],0.)').replace('Vec3::X, 12., filter','Vec3::X,p[5],filter')
    s=s.replace('if *w.resource::<Shelf>() != shelf {','let old=*w.resource::<Shelf>(); if k::guide_publish(old.paddle_x,shelf.paddle_x,old.touches,shelf.touches,old.seen==shelf.seen).unwrap() {')
    s=replace(s,'pub fn asleep(','''let f=|e| w.get::<physics::Velocity2D>(e).unwrap().flags as u32;
      let [a,b,c]=w.resource::<Shelf>().boxes;
      k::guide_asleep(f(a),f(b),f(c),physics::FLAG_ASLEEP as u32).unwrap()''')
    for i,n in enumerate([90,150,120]):s=s.replace(f'.step({n});',f'.step(k::guide_trial({i}).unwrap() as _);')
    (dst/'solver.rs').write_text(s)
