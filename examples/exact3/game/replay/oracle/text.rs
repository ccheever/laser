fn tokens(){
    for text in ["", "jump", "ring", "bell", "hello world", "a%/;\n", "X_0.7-/", "é 🦀", "\0"] {
        let mut sim=still();
        let mut r=Recorder::start(&sim,1).unwrap();
        sim.input(InputEvent{kind:InputKind::Pressed(text.into()),..press(0)}).unwrap();
        sim.step(1);
        r.observe(&sim).unwrap();
        let c=r.finish().unwrap();
        let plain=c.to_text().unwrap();
        let name=plain.lines().find_map(|l|l.split_once(" press ")).unwrap().1;
        let args=plain.lines().find_map(|l|l.strip_prefix("arguments ")).unwrap();
        for (is_name,src,expected) in [(1,text.as_bytes(),name),(0,&c.header().initial_arguments[..],args)]{
            let mut w=exact_game_data::Writer::new();
            w.u8(is_name);
            w.bytes(src);
            w.raw(expected.as_bytes());
            vector("token",w.as_bytes());
        }
    }
}
