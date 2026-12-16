import shutil
def adapt(source,dst,replace):
    # Keep the exact included chapter text for the guide's own source tests.
    for p in (source/'src').glob('*.rs'):shutil.copyfile(p,dst/p.name)
    shutil.copyfile(source/'SPATIAL.md',dst.parent/'SPATIAL.md')
    shutil.copyfile(source.parent/'GUIDE.md',dst.parent.parent/'GUIDE.md')
    s=(dst/'lib.rs').read_text().replace('pub mod physics;', '#[path="solver.rs"] pub mod physics;')
    s=s.replace('dots: 8,','dots:k::guide_defaults().unwrap() as u16,',1)
    s=s.replace('args.dots > 0,','k::guide_valid(args.dots.into()).unwrap(),')
    s=s.replace('    let bob = world.resource', '''    let mut dots=vec![k::DotPlacement::default();args.dots as usize];
    let init=k::guide_spawn(&mut dots).unwrap();
    let bob = world.resource''',1)
    s=s.replace('voice_started: Tick(0)','voice_started: Tick(init.start)',1)
    s=s.replace('Transform(at(0.0, 0.0))','Transform(at(init.x,init.y))',1)
    s=s.replace('radius: 0.3,','radius:init.radius,',1).replace('half_height: 0.0,','half_height:init.half_height,',1)
    s=s.replace('Character::new(0.3, 0.6)','Character::new(init.radius,init.height)',1)
    a=s.index('    for index in 0..args.dots')
    b=s.index('        world.spawn((',a)
    s=s[:a]+'''    for dot in dots {
        let (x,y)=(dot.x,dot.y);
'''+s[b:].replace('half: Vec3::splat(0.05)','half: Vec3::splat(dot.radius)',1).replace('Sphere { radius: 0.05 }','Sphere { radius:dot.radius }',1)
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
    s=s[:i]+'''    world.resource_mut::<GuideClock>().ticks=k::guide_clock(tick.0).unwrap();
    for i in 0.. {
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
    i=s.index('    let nudges =')
    j=s.index('\n}',i)
    s=s[:i]+'''    let mut v=[0.;2];
    let mut lift=-0.0f32;
    for m in input.messages().iter(){
        let number=m.value::<f32>();
        lift=k::guide_lift(lift,m.topic.as_bytes(),number.is_ok(),number.unwrap_or_default()).unwrap();
    }
    let _pointer=pointer_in_points(input);
    k::guide_tick(world.tick().0,wobble,x,y,lift,&mut v).unwrap();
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
    let mut bytes=[0;14];
    let n=k::guide_level(&mut bytes).unwrap();
    Layer::from_text([0,0],std::str::from_utf8(&bytes[..n as usize]).unwrap(),&legend).unwrap()}''')
    s=replace(s,'pub fn text_and_number_options()', '''let mut title=[0;9];
    let mut values=[k::Counter::default();2];
    let c=k::guide_layout(&mut title,&mut values).unwrap();
    let mut text=Text::new(std::str::from_utf8(&title).unwrap(),c.height,c.colour.to_le_bytes())
        .line_gap(c.gap).layer(c.layer as i16);
    if c.centered!=0 {text=text.alignment(Alignment::Center);}
    if c.order_y!=0 {text=text.order(Order::Y);}
    if c.alpha!=0 {text=text.blend(Blend::Alpha);}
    (text,values.map(|n| Number::new(n.value,c.height,c.colour.to_le_bytes())
        .digits(n.digits as u8).zero_pad(n.pad!=0).decimals(n.places as u8)
        .percent(n.percent!=0).minutes_seconds(n.clock!=0)))''')
    s=replace(s,'pub fn pixel_art()', '''let p=k::guide_pixels().unwrap();
    let mut pixel=PixelArt::new([p.width,p.height]).integer_scale(p.bars.to_le_bytes());
    if p.snap!=0 {pixel=pixel.snapping();}
    pixel.parallax(p.layer as i16,p.factor)''')
    s=s.replace('pose.0.translation.x += dx','pose.0.translation.x=k::guide_shift(pose.0.translation.x,dx).unwrap()')
    s=replace(s,'pub fn check_examples(','''let status=k::guide_check(guide.as_bytes(),source.as_bytes()).unwrap();
    if status==0 {return Ok(());}
    let mut label=[0;32];let len=k::guide_section((status-1)/3,&mut label).unwrap();
    let mut msg=[0;96];
    let n=k::guide_diagnostic(status,&label[..len as usize],&mut msg).unwrap();
    Err(String::from_utf8(msg[..n as usize].to_vec()).unwrap())''')
    s=replace(s,'pub fn bindings()', '''let mut bindings=Bindings::new();
    let mut names=[[0;9];4];
    let keys: Vec<&str>=names.iter_mut().enumerate().map(|(i,key)|{
        let len=k::guide_binding(i as u32,key).unwrap() as usize;
        std::str::from_utf8(&key[..len]).unwrap()
    }).collect();
    let axis=AxisConfig::new(0.0,1.0).unwrap();
    bindings.bind_composite(Player(0),keys[0],Composite::wasd(),axis).unwrap();
    for key in &keys[2..]{bindings.bind_action(Player(0),keys[1],key).unwrap();}
    bindings.validate().unwrap();
    bindings''')
    s=replace(s,'pub fn shape_examples()', '''std::array::from_fn(|i|{
        let mut p=[0.;4]; let white=[255;4];
        match k::guide_shape(i as u32,&mut p).unwrap(){
            1=>DrawShape::circle(p[0],white),
            2=>DrawShape::ring(p[0],p[1],white),
            3=>DrawShape::arc(p[0],p[1],p[2],p[3],white),
            4=>DrawShape::rounded_box(Vec2::splat(p[0]),p[1],white),
            5=>DrawShape::line(Vec2::new(p[0],p[1]),p[2],white),
            6=>DrawShape::capsule(Vec2::new(p[0],p[1]),p[2],white),
            _=>unreachable!()
        }
    })''')
    s=s.replace('let view_flags=', 'let mut cam=[0.;6];assert!(k::guide_camera(&mut cam).unwrap());let view_flags=')
    for prev,new in [('Lens::orthographic(6.0)','Lens::orthographic(cam[0])'),('offset(Vec3::new(0.0, 0.0, 10.0))','offset(Vec3::new(0.,0.,cam[1]))'),('dead_zone(Vec2::splat(0.15))','dead_zone(Vec2::splat(cam[2]))'),('half_life(4.0)','half_life(cam[3])'),('Place(at(-2.7, 1.5))','Place(at(cam[4],cam[5]))')]:
        s=s.replace(prev,new)
    s=s.replace('ConditionValue::new(ticks == 6,','ConditionValue::new(k::guide_condition(ticks).unwrap(),')
    start=s.index('    let nudge = data::encode',s.index('pub fn scenario()'))
    end=s.index('    #[cfg(debug_assertions)]',start)
    s=s[:start]+'''    let mut scenario=Scenario::new("the guide game ticks",start);
    for i in 0.. {
        scenario=match k::guide_steps(1,i).unwrap() as u8 {
            b'C'=>scenario.step(Step::press(Player(0),"chime")),
            b'P'=>scenario.step(Step::pointer(Player(0),0,PointerPhase::Down,[120.,80.])),
            b'N'=>scenario.step(Step::message(Player(0),"guide.nudge",data::encode(&0.5f32))),
            b'A'=>scenario.step(Step::advance(1)),
            b'X'=>scenario.expect(Expect::cue("guide.chime",None,1,JournalRange::SinceTicks(4))),
            b'Y'=>scenario.expect(Expect::message("score",1,JournalRange::SinceTicks(4))),
            b'R'=>scenario.step(Step::release(Player(0),"chime")),
            b'S'=>scenario.step(Step::save_load()),
            b'B'=>scenario.step(Step::rollback(1)),
            b'F'=>scenario.step(Step::record_replay()),
            b'W'=>scenario.expect(Expect::world(Condition::new("six ticks",ticked))),
            b'E'=>scenario.expect(Expect::budget(Budget{kind:BudgetKind::RowsWritten,at_most:32})),
            0=>break,
            _=>unreachable!()
        }
    }
''' + s[end:]
    a=s.index('    present.each::<Actor>')
    b=s.index('    tile_picture(read, present);',a)
    body=s[a:b].strip()+'\n    tile_picture(read, present);'
    sections=[body.index(token) for token in ['present.each::<Actor>', 'present.each::<Dot>', 'present.global(', 'tile_picture(read, present);']]+[len(body)]
    calls=[body[i:j] for i,j in zip(sections,sections[1:])]
    s=s[:a]+'''    for i in 0.. {
        match k::guide_steps(2,i).unwrap() as u8 {
''' + ''.join("            b'"+op+"'=>{"+call+"},\n" for op,call in zip('ADGT',calls))+'''            0=>break,_=>unreachable!()
        }
    }'''+s[b+len('    tile_picture(read, present);'):]
    s=s.replace('let work = sim.counters();','let work = sim.counters();assert!(k::guide_dense(work.guards_made() as u64,work.mark_passes() as u64).unwrap());')
    assert s[s.index('mod tests {'):]=='mod tests {'+(dst/'lib.rs').read_text().split('mod tests {',1)[1]
    (dst/'bridge.rs').write_text(s)
    s=(dst/'physics.rs').read_text()
    fields='max_entity_slots max_bodies max_colliders max_active_pairs max_manifolds max_touching_pairs max_constraint_rows max_impacts max_scratch_bytes max_map_row_slots'.split()
    s=replace(s,'pub fn limits()', 'physics::Limits{'+''.join(f'{key}:k::guide_limits({i}).unwrap() as _,' for i,key in enumerate(fields))+'..Default::default()}')
    s=replace(s,'pub fn at(','''let mut p=[0.;3];assert!(k::guide_pose(x,y,&mut p).unwrap());
    Pose{translation:Vec3::new(p[0],p[1],p[2]),..Pose::IDENTITY}''')
    s=s.replace('half: Vec3::new(x, y, 0.5)','half: Vec3::new(x,y,k::guide_half_depth().unwrap())')
    i=s.index('        let floor =')
    j=s.index('        w.insert_resource(shelf);',i)
    s=s[:i]+'''        let mut rows=[k::ShelfBody::default();5];
        let layout=k::shelf_layout(&mut rows).unwrap();
        let bodies=rows.map(|b| {
            let motion=match b.kind {1=>Motion::Static,2=>Motion::Kinematic,3=>Motion::Dynamic,_=>unreachable!()};
            physics::spawn_body(w,BodyDef::new(motion,at(b.x,b.y)),&[block(b.half_x,b.half_y)]).unwrap()
        });
        let shelf=Shelf{paddle:bodies[layout.paddle as usize],boxes:bodies[layout.first_box as usize..].try_into().unwrap(),paddle_x:layout.x,touches:layout.touches,seen:None};
'''+s[j:]
    s=s.replace('if player.held("push") {','let mut p=[0.;6];let op=k::guide_motion(shelf.paddle_x,player.held("push"),player.pressed("hop"),&mut p).unwrap();if op&2!=0 {')
    s=s.replace('shelf.paddle_x += 0.02;', 'shelf.paddle_x=p[0];').replace('at(shelf.paddle_x, 0.3)','at(p[0],p[1])')
    s=s.replace('if player.pressed("hop") {','if op&4!=0 {').replace('Vec2::new(0., 4.)','Vec2::new(0.,p[2])')
    a=s.index('    let began = contacts.')
    b=s.index('    // Queries',a)
    s=s[:a]+'''    let phases:Vec<u8>=contacts.0.iter().map(|c|u8::from(c.phase==physics::Phase::Began)).collect();
    let next=k::shelf_contacts(shelf.touches,&phases,cfg!(port_checked)).unwrap();
    if next.overflow!=0 {panic!("attempt to add with overflow");}
    shelf.touches=next.touches;
'''+s[b:]
    s=s.replace('Vec3::new(-6., 0.2, 0.)','Vec3::new(p[3],p[4],0.)').replace('Vec3::X, 12., filter','Vec3::X,p[5],filter')
    s=s.replace('if *w.resource::<Shelf>() != shelf {','let old=*w.resource::<Shelf>(); if k::guide_publish(old.paddle_x,shelf.paddle_x,old.touches,shelf.touches,old.seen==shelf.seen).unwrap() {')
    s=replace(s,'pub fn asleep(','''let flags=w.resource::<Shelf>().boxes.map(|e|w.get::<physics::Velocity2D>(e).map(|v|v.flags as u32));
    match k::shelf_sleep(&flags.map(|v|v.unwrap_or_default()),&flags.map(|v|u8::from(v.is_some())),physics::FLAG_ASLEEP as u32).unwrap(){
        0=>false,1=>true,2=>panic!("called Option::unwrap() on a None value"),_=>unreachable!()
    }''')
    for i,n in enumerate([90,150,120]):s=s.replace(f'.step({n});',f'.step(k::guide_trial({i}).unwrap() as _);')
    (dst/'solver.rs').write_text(s)
