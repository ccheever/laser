pub fn script(text:&str)->Result<Vec<(u64,Line)>,String>{
    let (mut out,mut slots,mut bytes)=(vec![],[0;4],Vec::new());
    for (n,line) in text.lines().enumerate(){
        bytes.resize(line.len()/2,0);
        let tag=gn::gn_script(line.as_bytes(),&mut slots,&mut bytes).unwrap();
        let [tick,a,b,c]=slots;
        let xy=||[f64::from_bits(a),f64::from_bits(b)];
        let step=match tag {
            0=>continue,
            1=>Line::Event(Event::Key(line[a as usize..(a+b)as usize].into(),c!=0)),
            2=>Line::Event(Event::PointerLock(a!=0)),
            3=>Line::Event(Event::Motion(xy())),
            4=>Line::Event(Event::Wheel(xy())),
            5=>Line::Event(Event::Button(PointerButton::ALL[a as usize],b!=0)),
            6=>Line::Event(Event::Pointer(xy(),[Phase::Down,Phase::Move,Phase::Up,Phase::Cancel][c as usize])),
            7=>Line::Event(Event::Focus(a!=0)),
            8=>Line::Event(Event::Pad(a as u32,Pad::Joined(Player(b as u8)))),
            9=>Line::Event(Event::Pad(a as u32,Pad::Left)),
            10=>Line::Event(Event::Pad(a as u32,Pad::Button(PadButton::ALL[b as usize],c!=0))),
            11=>Line::Event(Event::Pad(a as u32,Pad::Axis(Axis::ALL[b as usize],f32::from_bits(c as u32)))),
            12=>Line::Draw(f32::from_bits(a as u32)),
            13=>Line::Args(bytes[..a as usize].to_vec()),
            14=>return Err(format!("script line {}: `{}` refused; fix: {GRAMMAR}",n+1,line.trim())),
            15=>return Err(format!("script line {}: fix: order lines by tick",n+1)),
            17=>Line::Event(Event::Size([a as u32,b as u32],f64::from_bits(c))),
            _=>unreachable!()
        };
        out.push((tick,step));
    }
    Ok(out)
}
