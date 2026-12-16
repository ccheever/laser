# The generated Rust bindings live in a separate crate so forbid(unsafe_code)
# still applies to the fixture and its tests.
def adapt(source, dst, replace):
    p=source/'src/lib.rs'
    text=p.read_text()
    text=replace(text,'pub fn sounds()', '''
        let mut bytes = [0;1190];
        let n=k::sounding_bank(&mut bytes).unwrap();
        Audio::decode(&bytes[..n as usize]).unwrap()
    ''')
    text=text.replace('let bodies = args.bodies;', 'let mut placements=[k::SourcePlacement::default();5];let bodies=args.bodies;')
    text=text.replace('if args.rest { 0 } else { 2 }','''{k::sound_setup(args.rest,&mut placements).unwrap()}''')
    text=text[:text.index('        for [x, y] in PROPS.0')] + '''
        for row in placements {
            let t=Transform(at(Vec3::new(row.x,row.y,row.z)));
            match row.kind {
                0=>{w.spawn(t);},
                1=>{w.spawn((Ears,t));},
                2=>{w.spawn((Orbit,t));},
                _=>unreachable!()
            }
        }
    }
    '''+text[text.index('fn tick(w:'):]
    text=replace(text,'fn tick(w:', '''
        let tick=w.tick().0;
        match k::sound_gate(tick,args.panic_at,cfg!(port_checked)).unwrap() {
            0=>(),
            1=>panic!("fixture panic at tick {}",args.panic_at),
            2=>panic!("attempt to add with overflow"),
            _=>unreachable!()
        }
        Base::tick(w, input, &exact_game_drift::Args::default());
        let orbit=w.query::<&Orbit>().iter().next().map(|(e,_)|e).expect("the circling source is spawned at setup");
        let hum=w.query::<&Hum>().iter().next().map(|(e,_)|e);
        let mut events=[k::SoundEvent::default();8];
        let frame=k::sound_frame(tick,input.player(Player(0)).pressed("gust"),hum.is_some(),&mut events).unwrap();
        *w.require_mut::<Transform>(orbit)=Transform(at(Vec3::new(frame.x,0.,frame.z)));
        for e in &events[..frame.count as usize] {
            match e.op {
                0=>{
                    audio::play(w,BLIP).bus(BusId::named("effects")).gain(Gain::new(e.gain));
                    w.emit("blip",frame.period);
                    w.cue(FLASH,None,frame.period);
                }
                1=>{audio::play(w,BELL).gain(Gain::new(e.gain));}
                2=>{audio::play(w,HISS).gain(Gain::new(e.gain));}
                3=>{audio::play(w,CLICK).at(orbit).gain(Gain::new(e.gain));}
                4=>{audio::play(w,TAP).gain(Gain::new(e.gain));}
                5=>drop(w.spawn((Hum{pitch:e.gain},))),
                6=>w.require_mut::<Hum>(hum.unwrap()).pitch=e.gain,
                7=>drop(w.despawn(hum.unwrap())),
                _=>unreachable!()
            }
        }
    ''')
    text=text.replace('.gain(0.15)', '.gain(k::sounding_voice(5).unwrap())').replace('.gain(0.1)', '.gain(k::sounding_voice(6).unwrap())')
    text=replace(text,'fn identity()', 'Identity{logic:k::sounding_identity().unwrap(), content:0}')
    text=replace(text,'fn banked(hex:', '''
        let mut b=vec![0;hex.len()];
        let n=k::sounding_banked(hex.as_bytes(),&mut b).unwrap();
        Audio::decode(&b[..n as usize]).expect("the bank decodes")
    ''')
    (dst/'lib.rs').write_text(text.replace('math::{sin_cos, Pose','math::{Pose').replace('Drift as Base, PROPS','Drift as Base'))
