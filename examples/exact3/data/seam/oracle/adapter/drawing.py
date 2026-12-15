def install(replace):
    replace("canvas","default",'''let mut fields=[0;3];
        assert!(seam_k::seam_canvas_limits(0,false,true,&mut fields).unwrap());
        Self{max_side:u32::try_from(fields[0]).unwrap(),max_area:fields[1],budget:fields[2]}''')
    replace("canvas","native",'''let mut fields=[0;3];
        assert!(seam_k::seam_canvas_limits(physical,ios,false,&mut fields).unwrap());
        Self{max_side:u32::try_from(fields[0]).unwrap(),max_area:fields[1],budget:fields[2]}''')
    replace("canvas","from_seam",'''let n=512+8*json.len();
        let mut dst=vec![0;n];
        let size=seam_k::seam_canvas_reply(json.as_bytes(),&mut vec![0;n],&mut vec![0;n],&mut dst).unwrap() as usize;
        let mut bytes=&dst[2..size];
        let error=if bytes.starts_with(&[255;4]){bytes=&bytes[4..];None}else{Some(crate::wire::take_blob(&mut bytes))};
        let lists=(0..crate::wire::take_word(&mut bytes)).map(|_|{
            let n=crate::wire::take_word(&mut bytes);
            let (b,tail)=bytes.split_at(n);bytes=tail;b.to_vec()
        }).collect();
        let notes=(0..crate::wire::take_word(&mut bytes)).map(|_|crate::wire::take_blob(&mut bytes)).collect();
        Self{lists,wants_frame:dst[1]!=0,error,notes}''')
    replace("canvas","json",'''let (mut names,mut keys,mut values,mut ends)=(vec![],vec![],vec![],vec![]);
        for name in self.names{
            names.extend_from_slice(name.as_bytes());
            keys.push(crate::wire::table_size(names.len()));
        }
        for arg in self.args{
            crate::wire::wire_value(&mut values,arg,false);
            ends.push(crate::wire::table_size(values.len()));
        }
        let mut tape=vec![0;2+keys.len()*5+names.len()+values.len()];
        let n=seam_k::seam_canvas_arguments(&names,&keys,&values,&ends,&mut tape).unwrap() as usize;
        let args=crate::wire::write_tape(&tape[..n],1).unwrap().0;
        let f=&self.frame;
        let frame=[f.time.to_bits(),f.mounted.to_bits(),f.width.to_bits(),f.height.to_bits(),f.pixel_width as u64,f.pixel_height as u64,f.scale.to_bits(),f.cause.0 as u64];
        let color=self.current_color.map(|c|vec![c.r as u64,c.g as u64,c.b as u64,c.a.to_bits()]).unwrap_or_default();
        crate::wire::text(4096+6*self.surface.len()+args.len(),|dst|seam_k::seam_canvas_draw(self.canvas,self.generation,self.seq,self.surface.as_bytes(),args.as_bytes(),&frame,&color,self.p3,self.rtl,dst))''')
    replace("canvas_capture","from_fetch",'''let n=request.body.len()+16;
        let mut name=vec![0;n];let mut path=vec![0;n];let mut media=vec![0;n];
        let mut fields=[0;5];
        let action=seam_k::seam_canvas_fetch(request.url.as_bytes(),&request.body,crate::wire::flags(request),&mut vec![0;n],&mut name,&mut path,&mut media,&mut fields).unwrap();
        if action==0{return}
        assert_eq!(action,1);
        let take=|mut b:Vec<u8>,n:u64|{b.truncate(n as usize);String::from_utf8(b).unwrap()};
        let encoding=Encoding{media_type:take(media,fields[2]),quality:(fields[3]!=0).then(||f64::from_bits(fields[4]))};
        let work=SurfaceRequest::Canvas{name:take(name,fields[0]),path:take(path,fields[1]),encoding,job:None};
        *request=Request{surface:Some(Box::new(work)),grants:request.grants.take(),fetch:request.fetch,due_ms:request.due_ms,wake_ms:request.wake_ms,..Request::get("")}''')
    replace("canvas_capture","refused",'''json(400,crate::wire::text(128+6*(name.len()+message.len()),|dst|seam_k::seam_canvas_image(name.as_bytes(),message.as_bytes(),0,0,0,true,dst)))''')
    replace("canvas_capture","captured_image",'''let Outcome::Response(r)=outcome else{return Err(format!("EncodingError: {}",outcome.summary()))};
        let n=r.body.len()+128;
        let mut path=vec![0;n];let mut media=vec![0;n];let mut fields=[0;5];
        let error=crate::wire::text(n,|dst|seam_k::seam_canvas_read(r.status as u32,&r.body,&mut vec![0;n],&mut path,&mut media,&mut fields,dst));
        if !error.is_empty(){return Err(error)}
        path.truncate(fields[0] as usize);media.truncate(fields[1] as usize);
        Ok(CapturedImage{path:String::from_utf8(path).unwrap(),width:u32::try_from(fields[2]).unwrap(),height:u32::try_from(fields[3]).unwrap(),scale:f64::from_bits(fields[4]),media_type:String::from_utf8(media).unwrap()})''')
    replace("grants","normalized_json",'''let n=1024+128*spec.len();
        crate::wire::text(n,|dst|seam_k::seam_grants_normalized(spec.as_bytes(),&mut vec![0;n],&mut vec![0;n],&mut vec![0;n],&mut vec![0;n],dst))''')
