        present.global(|out| {
            let mut item=k::CtDraw::default();
            let mood=out.resource::<SkyMood>(read).mood;
            let lighting=mood.lighting();
            lighting.present_with_atmosphere(out);
            let mut glow=[0.;6];
            assert!(k::ct_glow(mood as u32,lighting.exposure,&mut glow).unwrap());
            let mut a=[0.;8];
            let mut text=[0u8;16];
            loop {
                let op=k::ct_draw(&mut item,&glow,&mut a,&mut text).unwrap();
                if op==4{break}
                let name=std::str::from_utf8(&text[..item.length as usize]).unwrap();
                let pose=Place(Pose{translation:Vec3::new(a[0],a[1],a[2]),rotation:Quat{x:0.,y:a[6],z:0.,w:a[7]},scale:Vec3::new(a[3],a[4],a[5])});
                match op {
                    1|2=>{
                        let solid=Solid::new(ShapeId(item.shape),MaterialId(item.material));
                        let solid=if op==2{solid.emissive([item.r,item.g,item.b])}else{solid};
                        out.instance(name).look(pose).look(solid);
                    }
                    3=>{out.instance(name).look(pose).look(Lamp::new([item.r,item.g,item.b],item.gain,item.radius));}
                    _=>unreachable!()
                }
            }
        });
        present.each::<Rover>(read, |_,_,out|{
            let mut ids=[0;2];
            assert!(k::ct_rover_draw(&mut ids).unwrap());
            out.look(Solid::new(ShapeId(ids[0]),MaterialId(ids[1])));
        });
    }
