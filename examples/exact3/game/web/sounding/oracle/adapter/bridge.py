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
    text=text.replace('if args.rest { 0 } else { 2 }','k::sounding_setup(args.rest).unwrap()')
    text=text[:text.index('        for [x, y] in PROPS.0')] + '''
        for i in 0..5 {
            let mut p=[0.;3];
            assert!(k::sounding_origin(i,&mut p).unwrap());
            let t=Transform(at(Vec3::new(p[0],p[1],p[2])));
            match i {
                3=>{w.spawn((Ears,t));},
                4=>{w.spawn((Orbit,t));},
                _=>{w.spawn(t);},
            }
        }
    }
    '''+text[text.index('fn tick(w:'):]
    text=replace(text,'fn tick(w:', '''
        let tick=w.tick().0;
        if k::sounding_panic(tick,args.panic_at).unwrap() {panic!("fixture panic at tick {}",args.panic_at);}
        Base::tick(w, input, &exact_game_drift::Args::default());
        let orbit=w.query::<&Orbit>().iter().next().map(|(e,_)|e).expect("the circling source is spawned at setup");
        let hum=w.query::<&Hum>().iter().next().map(|(e,_)|e);
        let mut p=[0.;2];
        let m=k::sounding_tick(tick,input.player(Player(0)).pressed("gust"),hum.is_some(),&mut p).unwrap();
        *w.require_mut::<Transform>(orbit)=Transform(at(Vec3::new(p[0],0.,p[1])));
        for (slot,id) in [BLIP,BELL,HISS,CLICK,TAP].into_iter().enumerate() {
            if m & (1<<slot)==0 {continue}
            let gain=Gain::new(k::sounding_voice(slot as u32).unwrap());
            match slot {
                0=>{
                    audio::play(w,id).bus(BusId::named("effects")).gain(gain);
                    let t=k::sounding_period(tick).unwrap();
                    w.emit("blip",t);
                    w.cue(FLASH,None,t);
                }
                3=>{audio::play(w,id).at(orbit).gain(gain);}
                _=>{audio::play(w,id).gain(gain);}
            }
        }
        if m&32!=0 {drop(w.spawn((Hum{pitch:k::sounding_voice(7).unwrap()},)));}
        if m&64!=0 {w.require_mut::<Hum>(hum.unwrap()).pitch=k::sounding_voice(8).unwrap();}
        if m&128!=0 {drop(w.despawn(hum.unwrap()));}
    ''')
    text=text.replace('.gain(0.15)', '.gain(k::sounding_voice(5).unwrap())').replace('.gain(0.1)', '.gain(k::sounding_voice(6).unwrap())')
    text=replace(text,'fn identity()', 'Identity{logic:k::sounding_identity().unwrap(), content:0}')
    text=replace(text,'fn banked(hex:', '''
        let mut b=vec![0;hex.len()];
        let n=k::sounding_banked(hex.as_bytes(),&mut b).unwrap();
        Audio::decode(&b[..n as usize]).expect("the bank decodes")
    ''')
    (dst/'lib.rs').write_text(text.replace('math::{sin_cos, Pose','math::{Pose').replace('Drift as Base, PROPS','Drift as Base'))
