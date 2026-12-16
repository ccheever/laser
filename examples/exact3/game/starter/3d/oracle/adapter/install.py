def patch(text,start,end,body):
    i=text.index(start)
    return text[:i]+body+text[text.index(end,i):]
s=lib.read_text().replace('stride: 8,','stride: k::ct_default().unwrap() as u8,')
s=patch(s,'        match self {','    }\n\n    pub fn lighting','''        [Self::GoldenHour,Self::Day,Self::Twilight,Self::Night][k::ct_next(self as u32).unwrap() as usize]
''')
s=patch(s,'        world.spawn((','    }\n\n    fn tick','''        let mut r=[0;4];
        assert!(k::ct_setup(&mut r).unwrap());
        world.spawn((Rover{x:r[0],z:r[1],target_x:r[2],target_z:r[3]},
            Transform(Pose{translation:Vec3::new(k::ct_coordinate(r[0]).unwrap(),0.62,k::ct_coordinate(r[1]).unwrap()),..Pose::IDENTITY})));
''')
s=patch(s,'        let moving =','    }\n\n    fn present','''        let mut keys=0;
        for (i,action) in ["right","left","back","forward"].iter().enumerate(){
            keys |= u32::from(player.held(action)||player.pressed(action))<<i;
        }
        let found=world.query::<&Rover>().iter().next().map(|(id,r)|(id,*r));
        let Some((id,r))=found else{return};
        let mut row=[r.x,r.z,r.target_x,r.target_z];
        let op=k::ct_tick(&mut row,keys,args.stride.into()).unwrap();
        if op==0{return}
        *world.require_mut::<Rover>(id)=Rover{x:row[0],z:row[1],target_x:row[2],target_z:row[3]};
        if op>=2{
            let t=&mut world.require_mut::<Transform>(id).0.translation;
            t.x=k::ct_coordinate(row[0]).unwrap();
            t.z=k::ct_coordinate(row[1]).unwrap();
        }
        if op==3{world.emit("arrived",Arrived{x:row[0],z:row[1]});}
''')
for size in ('512','1024'):
    s=s.replace('.size('+size+')','.size(k::ct_quality(LOW_POWER).unwrap())')
lib.write_text(s)
s=patch(s,'    let focus =','    Camera::new','''    let (x,z)=read.query::<&Rover>().iter().next().map(|(_,r)|(r.x,r.z)).unwrap_or_default();
    let mut a=[0.;7];
    assert!(k::ct_camera(x,z,&mut a).unwrap());
    let pose=Pose{translation:Vec3::new(a[0],a[1],a[2]),rotation:Quat{x:a[3],y:a[4],z:a[5],w:a[6]},scale:Vec3::splat(1.)};
''')
s=patch(s,'            let glow_unit','    fn view(','''            let mut glow=[0.;6];
            assert!(k::ct_glow(mood as u32,lighting.exposure,&mut glow).unwrap());
            for i in 0..57 {
                let mut a=[0.;8];
                let mut name=[0u8;16];
                let mut ids=[0;2];
                let len=k::ct_scene(i,&mut a,&mut name,&mut ids).unwrap();
                let name=std::str::from_utf8(&name[..len as usize]).unwrap();
                let pose=Place(Pose{translation:Vec3::new(a[0],a[1],a[2]),rotation:Quat{x:0.,y:a[6],z:0.,w:a[7]},scale:Vec3::new(a[3],a[4],a[5])});
                if ids[0]==255{
                    out.instance(name).look(pose).look(Lamp::new([1.0,0.64,0.26],glow[4],11.0));
                }else{
                    let solid=Solid::new(ShapeId(ids[0]),MaterialId(ids[1]));
                    let solid=match ids{
                        [6,13]=>solid.emissive([glow[3],glow[5],glow[2]]),
                        [15,13]=>solid.emissive([glow[0],glow[1],glow[2]]),
                        _=>solid
                    };
                    out.instance(name).look(pose).look(solid);
                }
            }
        });
        present.each::<Rover>(read, |_,_,out|{
            let mut ids=[0;2];
            assert_eq!(k::ct_scene(57,&mut [0.;8],&mut [0;16],&mut ids).unwrap(),255);
            out.look(Solid::new(ShapeId(ids[0]),MaterialId(ids[1])));
        });
    }

''')
s=s.replace('if mood == Mood::Night { 0.30 } else { 0.45 }','k::ct_strength(mood as u32).unwrap()')
s=patch(s,'    let terrain =','    solids\n}', '''    for id in 0..19 {
        let mut a=[0.;13];
        let shape=match k::ct_shape(id,&mut a).unwrap(){
            1=>Shape::heightfield(a[0] as u32,a[1] as u32,a[2],a[3],|x,z|k::ct_height(x,z).unwrap()),
            2=>Shape::beveled_cuboid(Vec3::new(a[0],a[1],a[2]),a[3]),
            3=>Shape::arch(a[0],a[1],a[2],a[3],a[4] as u32),
            4=>Shape::gable_roof(a[0],a[1],a[2],a[3]),
            5=>Shape::plane(a[0],a[1]),
            6=>Shape::cylinder(a[0],a[1],a[2] as u32),
            7=>Shape::cone(a[0],a[1],a[2] as u32),
            8=>Shape::lathe(a[1..].as_chunks::<2>().0,a[0] as u32),
            9=>Shape::torus(a[0],a[1],a[2] as u32,a[3] as u32),
            10=>Shape::sphere(a[0],a[1] as u32),
            11=>Shape::capsule(a[0],a[1],a[2] as u32),
            12=>Shape::grass_tuft(a[0] as u32,a[1],a[2]),
            13=>Shape::wedge(Vec3::new(a[0],a[1],a[2])),
            _=>unreachable!()
        };
        assert_eq!(solids.shape(shape),ShapeId(id));
    }
    use SurfacePattern::*;
    for id in 0..14 {
        let mut a=[0.;7];
        let op=k::ct_material(id,&mut a).unwrap();
        let m=Material::new([a[0],a[1],a[2]]).roughness(a[3]);
        let m=match op{
            1..=8=>m.clearcoat(a[6]).pattern([Grass,Stone,Cobble,Stucco,Shingles,Brick,Planks,Water][op as usize-1],a[4],a[5]),
            9=>m.sway(a[4]).translucency(a[5]),
            10=>m.metallic(a[4]),
            11=>m.clearcoat(a[4]),
            12=>m.casts(false),
            _=>unreachable!()
        };
        assert_eq!(solids.material(m),MaterialId(id));
    }
''')
lib.write_text(s)
exec((oracle/"adapter/launcher.py").read_text(),globals())
s=lib.read_text()
s=patch(s,'        let mut game = Registration::new()', '    fn setup(','''        let mut lists=[0;11];
        let count=k::ct_registration(LOW_POWER,&mut lists).unwrap();
        let mut game=Registration::new().hz(60).pause("paused");
        for tag in &lists[..count as usize] {
            game=match tag {
                0=>game.list(list()),
                1=>game.list(exact_game_3d::list()),
                2=>game.list(effects_list()),
                3=>game.list(lamp_list()),
                4=>game.list(exact_game_post::list()),
                5=>game.list(exact_game_post::grade_list()),
                6=>game.list(exact_game_post::tone_map_list()),
                7=>game.list(ao_list()),
                8=>game.list(contact_shadows_list()),
                9=>game.list(bloom_list()),
                10=>game.list(exact_game_render_core::list()),
                _=>unreachable!()
            };
        }
        game
    }

''')
s=patch(s,'                    let solid=match ids','                    out.instance(name)', '''                    let mut rgb=[0.;3];
                    let solid=if k::ct_emission(ids[0],ids[1],&glow,&mut rgb).unwrap(){solid.emissive(rgb)}else{solid};
''')
s=s.replace('let contact_strength = k::ct_strength(mood as u32).unwrap();','let contact_strength = plan[3];')
s=s.replace('        if LOW_POWER {\n            look.apply_builtins', '''        let mut plan=[0.;7];
        if k::ct_view(LOW_POWER,mood as u32,&mut plan).unwrap()==2 {
            look.apply_builtins''').replace('.max_distance(0.38)','.max_distance(plan[2])')
s=s.replace('let shadows = Shadows::new().distance(38.0);','let mut plan=[0.;7];let cascades=k::ct_view(LOW_POWER,0,&mut plan).unwrap();let shadows=Shadows::new().distance(plan[4]);')
s=s.replace('solids.shadows(if LOW_POWER {','solids.shadows(if cascades==2 {').replace('.filter_radius(1.6)','.filter_radius(plan[5])')
s=s.replace('Camera::new(pose, Lens::perspective(0.64, 0.1))','let mut plan=[0.;7]; k::ct_view(false,0,&mut plan).unwrap();Camera::new(pose,Lens::perspective(plan[0],plan[1]))')
s=s.replace('match self {','match [Self::GoldenHour,Self::Day,Self::Twilight,Self::Night][(k::ct_preset(self as u32).unwrap()-1) as usize] {')
lib.write_text(s)
