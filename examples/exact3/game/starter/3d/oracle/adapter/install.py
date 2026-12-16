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
