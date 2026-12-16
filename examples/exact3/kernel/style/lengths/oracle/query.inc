let mut phase = 0;
    let mut accepted = false;
    let mut span = [0; 2];
    let text = loop {
        phase = laser_style::ks_len_query(text.as_bytes(),depth as u32,phase,accepted,&mut span).unwrap();
        let query = &text[span[0] as usize..span[1] as usize];
        match phase {
            0 => return None,
            1 | 2 => accepted = takes(Kind::Length,phase==2),
            3 => if let Some(value) = math(query,takes,depth) {
                return Some((Kind::Length,value.into()));
            },
            4 => break query,
            _ => unreachable!(),
        }
    };
