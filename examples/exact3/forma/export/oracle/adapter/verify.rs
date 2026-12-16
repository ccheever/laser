        let mut values=vec![];
        if let Some(checked)=taken.folding.tokens.get(index).filter(|_|!taken.unchanged){
            for (modes,sides) in &tuples{
                let pins=modes.iter().map(|(a,v)|(a.as_str(),v.as_str())).collect::<Vec<_>>();
                let Some(folded)=taken.folding.tuple(&pins).and_then(|i|checked.values.get(i)).and_then(crate::Value::color) else{
                    values.push(0);continue
                };
                let mut operands=vec![];
                for (dark,c) in [(false,&sides[0]),(true,&sides[1])]{
                    let have=side(folded,dark,vocab).map(|(h,_)|rendered(h));
                    if let (Some(h),Some((_,Some(w))))=(have,want(c)){
                        cwide(&mut operands,h);
                        cwide(&mut operands,w)
                    }
                }
                if operands.len()==160{values.push(2);values.extend(operands)}else{values.push(1)}
            }
        }
        let output=refs::receive(|dst|laser_forma::forma_export_verify_colours(taken.unchanged,taken.folding.tokens.get(index).is_some(),taken.rounds as u32,&values,dst).unwrap());
        let mut reply=crate::View(&output);
        match reply.word(){
            4=>return Planned::Cleared,5=>return Planned::Done,
            0=>return refuse("",std::str::from_utf8(reply.0).unwrap()),
            6=>{},_=>unreachable!()
        }
        let mut pins=vec![];
        while !reply.0.is_empty(){
            let (modes,sides)=&tuples[reply.word() as usize];
            match line(modes,sides,true){
                Ok(op)=>pins.push(op),
                Err((b,w))=>return Planned::Report(b,w)
            }
        }
        Planned::Pins(pins)
