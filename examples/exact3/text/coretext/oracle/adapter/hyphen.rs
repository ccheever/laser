        let mut event=0;
        let mut reply:Option<(Option<u16>,f64)>=None;
        let mut base=0.;
        loop{
            let next=k::ct_hyphen(event,reply.is_some(),reply.is_some_and(|r|r.0.is_some())).unwrap();
            match next{
                0=>return (0,font,0.),
                1=>{reply=set(&last.font,&before);base=reply.map_or(0.,|r|r.1);}
                2|3=>{
                    before.truncate(alone);
                    before.push(k::ct_hyphen_unit(next).unwrap() as u16);
                    reply=set(&last.font,&before);
                }
                4|5=>{
                    let mut fonts=self.fonts.borrow_mut();
                    reply=set(fonts.font(authored),&[k::ct_hyphen_unit(next).unwrap() as u16]);
                }
                6=>{
                    let (glyph,width)=reply.unwrap();
                    let (face,advance)=if event<4{(font,width-base)}else{(authored,width)};
                    return (glyph.unwrap().into(),face,advance);
                }
                _=>unreachable!()
            }
            event=next;
        }
    }
