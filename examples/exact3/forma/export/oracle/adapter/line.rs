        let line=|modes:&Modes,sides:&[String;2],_pin:bool|->Result<Op,(String,String)>{
            let light=tuple_of(&base_of(modes)).map_or(&sides[0],|(_,s)|&s[0]);
            let a=side_of(modes,light,false);
            let b=side_of(modes,&sides[1],true);
            let raw=refs::receive(|dst|laser_forma::forma_export_line(
                a.as_deref().unwrap_or_default().as_bytes(),b.as_deref().unwrap_or_default().as_bytes(),
                sides[0].as_bytes(),sides[1].as_bytes(),a.is_some()&&b.is_some(),dst).unwrap());
            let mut reply=crate::View(&raw);
            if reply.word()==0{return Err((reply.text(),String::from_utf8(reply.0.to_vec()).unwrap()))}
            Ok(Op::SetToken{name:written.clone(),when:modes.clone(),value:String::from_utf8(reply.0.to_vec()).unwrap(),at:None,comment:None})
        };
