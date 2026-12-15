def install(replace):
    replace("fetches","declared_request","request_of(plan,crate::wire::declared(plan,source),source,args,read_secret)")
    replace("fetches","decode_source_reply","decode_reply_of(plan,crate::wire::declared(plan,source),ty,source,outcome)")
    replace("fetch_template","encode","crate::wire::text(3*text.len(),|dst|seam_k::seam_fetch_template_encode(text.as_bytes(),dst))")
    replace("fetch_template","expand",'''let mut cursor=[0;4];
        let mut dst=vec![0;template.len()];
        let mut answer=String::new();
        loop {
            dst.resize(cursor[1] as usize+template.len()+answer.len(),0);
            let status=seam_k::seam_fetch_template_expand(template.as_bytes(),answer.as_bytes(),&mut cursor,&mut dst).unwrap();
            if status==0{dst.truncate(cursor[1] as usize);return Some(String::from_utf8(dst).unwrap())}
            let name=&template[cursor[2] as usize..cursor[3] as usize];
            answer=fill(match status{1=>Part::Param(name),2=>Part::Secret(name),_=>return None})?;
        }''')
    replace("fetch_template","argument",'''let mut bytes=Vec::new();
        let mut ends=Vec::new();
        for n in names{bytes.extend(n.as_bytes());ends.push(crate::wire::table_size(bytes.len()))}
        text(args.get(seam_k::seam_fetch_template_argument(&bytes,&ends,name.as_bytes()).unwrap() as usize)?)''')
    replace("fetch_template","text",'''let mut tape=vec![];
        match value {Value::Option(_)=>tape.push(9),_=>crate::wire::wire_value(&mut tape,value,false)}
        crate::wire::write_tape(&tape,3).map(|x|x.0)''')
    replace("fetch_template","request_json_into",'''let mut tape=vec![];
        crate::wire::tape(&mut tape,json);
        let (s,_count)=crate::wire::write_tape(&tape,0).unwrap();
        out.push_str(&s);
        #[cfg(test)]{*visits+=_count;}''')
    replace('encoding','untyped_json','''let mut wire=vec![];
        crate::wire::plan_value(&mut wire,v);
        out.push_str(&crate::wire::text(64*wire.len()+400,|dst|seam_k::seam_lib_untyped(&wire,dst)))''')
    for mode,name,arg in [(1,'value_json','value')]:
        replace('encoding',name,f'''let mut tape=vec![];
        crate::wire::wire_value(&mut tape,{arg},false);
        out.push_str(&crate::wire::write_tape(&tape,{mode}).unwrap().0)''')
    replace("request_preload","secret_in_origin",'''let mut dst=vec![0;target.len()+32];
        let n=seam_k::seam_request_preload_marker(target.as_bytes(),prefix.as_bytes(),&mut dst).unwrap();
        if n==u32::MAX{return true}
        let Some(parsed)=parse_url(target) else{return true};
        parse_url(std::str::from_utf8(&dst[..n as usize]).unwrap())!=Some(parsed)''')
    replace("fetches","decode_reply_of",'''let (kind,status,message,body)=match outcome{
            Outcome::Response(r)=>(0,r.status as u32,String::new(),r.body),
            Outcome::Failed{kind,message}=>(1,kind as u32,message,vec![]),
            _=>(2,0,String::new(),vec![])
        };
        let origin=plan.str(row.origin);
        let mut dst=vec![0;256+source.len()+origin.len()+message.len()];
        let result=seam_k::seam_fetches_reply(source.as_bytes(),origin.as_bytes(),message.as_bytes(),kind,status,&mut dst).unwrap();
        if result!=0{
            dst.truncate((result & 0xffff_ffff) as usize);
            return Err(failed(FailureCode::ALL[(result>>32) as usize-1],String::from_utf8(dst).unwrap()))
        }
        let spec=crate::wire::projection(plan,row,ty);
        dst.resize(4096+32*(spec.len()+body.len()),0);
        let n=seam_k::jv_project_source(&spec,&body,&mut dst).unwrap() as usize;
        let mut payload=&dst[1..n];
        match dst[0]{
            0=>Ok(crate::wire::take_value(&mut payload)),
            1=>Err(failed(FailureCode::Shape,String::from_utf8(payload.to_vec()).unwrap())),
            2=>{let reason=crate::wire::take_blob(&mut payload);Err(DataError::Failed(FailureCode::Error,String::from_utf8(payload.to_vec()).unwrap(),reason))}
            3=>Err(DataError::Unavailable(String::from_utf8(payload.to_vec()).unwrap())),
            _=>unreachable!()
        }''')
    replace("fetches","request_of",'''let origin=plan.str(row.origin);
        if origin==Plan::SERVING_ORIGIN{return Err(failed(FailureCode::Refused,format!("{source}: {}",Plan::MISSING_SERVING_ORIGIN)))}
        let names:Vec<_>=plan.fetch_parts(row.params).map(|(n,_)|n).collect();
        let url=template::expand(plan.str(row.url),|p|match p{
            Part::Param(n)=>template::argument(&names,args,n).map(|s|template::encode(&s)),Part::Secret(_)=>None
        }).ok_or_else(||DataError::BadArguments(format!("{source}: an argument its URL names is not text")))?;
        let mut q=Request::get(&url);
        q.method=plan.str(row.method).into();
        q.grants=Some(crate::wire::text(16+origin.len(),|dst|seam_k::seam_fetches_scope(origin.as_bytes(),dst)));
        let mut flags=0;
        for (name,template) in plan.fetch_parts(row.headers){
            let mut absent=String::new();
            let value=template::expand(template,|p|match p{
                Part::Param(n)=>template::argument(&names,args,n),
                Part::Secret(n)=>read_secret(n).or_else(||{absent=n.into();None})
            }).ok_or_else(||failed(FailureCode::Refused,format!("{source}: the kept secret \x60{absent}\x60 its header \x60{name}\x60 names is absent or not granted, so nothing was sent")))?;
            flags=seam_k::seam_fetches_header(name.as_bytes(),value.as_bytes(),flags).unwrap();
            if flags==u32::MAX{return Err(failed(FailureCode::Error,format!("{source}: the header \x60{name}\x60 would have a line break")))}
            q.headers.push((name.into(),value));
        }
        if flags&1==0{q.headers.push(("Accept".into(),"application/json".into()))}
        let body=plan.str(row.body);
        if !body.is_empty(){
            if args.len()<names.len(){return Err(DataError::BadArguments(format!("{source}: argument {} is missing",args.len()+1)))}
            let (spec,values)=crate::wire::request_rows(plan,row,&args[..names.len()]);
            let doc=plan.str(row.document);
            let len=4096+64*(spec.len()+values.len()+doc.len());
            let mut dst=vec![0;len];
            let n=seam_k::seam_fetches_body(&spec,&values,doc.as_bytes(),body=="graphql",&mut vec![0;len],&mut dst).unwrap() as usize;
            if n>len{return Err(DataError::Unavailable("unsupported plan rows".into()))}
            if dst[0]!=0{return Err(DataError::BadArguments(format!("{source}: {}",String::from_utf8_lossy(&dst[1..n]))))}
            q.body=dst[1..n].to_vec();
            if flags&2==0{q.headers.push(("Content-Type".into(),"application/json".into()))}
        }
        Ok(q)''')
    replace('request_preload','new','''let mut slot=[0;2];
        let stored=crate::wire::text(name.len(),|b|seam_k::seam_request_preload_launch(name.as_bytes(),1,&mut slot,b));
        let mut functions=[None,Some(Arc::new(run) as Arc<LaunchFunction>)];
        assert_eq!(stored,name);
        Self{name,run:functions[slot[0] as usize].take().unwrap()}''','impl Launch {')
    replace('request_preload','new','''let name=name.into();
        let mut slot=[0;2];
        let name=crate::wire::text(name.len(),|b|seam_k::seam_request_preload_launch(name.as_bytes(),1,&mut slot,b));
        Self{name,request,when:[PreloadWhen::Start,PreloadWhen::Foreground][slot[1] as usize]}''','impl LaunchRequest {')
    replace("request_preload","fill",'''let mut names=Vec::new();
        let mut values=Vec::new();
        let mut ends=Vec::new();
        let render=|parts:&[PreloadPart],safe:bool,keys:&[u8],answers:&[u8],indices:&[u32]|->Result<(String,u32),PreloadFillError>{
            let mut dst=Vec::new();
            let mut cursor=[0;2];
            for part in parts{
                let (tag,key,build)=match *part{
                    PreloadPart::Literal(s)=>(0,s,""),
                    PreloadPart::Secret(k)=>(1,k,""),
                    PreloadPart::Env(k,d)=>(2,k,d)
                };
                let mut reply=None::<String>;
                let mut read=false;
                loop{
                    let env=reply.as_deref().unwrap_or_default();
                    dst.resize(cursor[0] as usize+key.len()+build.len()+6+env.len()+answers.len(),0);
                    match seam_k::seam_request_preload_part(tag,key.as_bytes(),build.as_bytes(),safe,read,reply.is_some(),env.as_bytes(),keys,answers,indices,&mut cursor,&mut dst).unwrap(){
                        0=>break,
                        2=>{reply=crate::launch_env::value(key);read=true;}
                        5=>return Err(PreloadFillError::MissingSecret(key)),
                        _=>unreachable!()
                    }
                }
            }
            dst.truncate(cursor[0] as usize);
            Ok((String::from_utf8(dst).unwrap(),cursor[1]))
        };
        let (safe,first)=render(self.url,true,&[],&[],&[])?;
        let mut state=[0;2];
        let mut ok=true;
        loop{
            match seam_k::seam_request_preload_step(&mut state,crate::wire::table_size(self.secrets.len()),first!=0,ok).unwrap(){
                0=>break,
                1=>ok=parse_url(&safe).is_some(),
                2=>ok=!secret_in_origin(&safe,&safe[..first as usize-1],&parse_url),
                3=>{
                    let key=self.secrets[state[1] as usize];
                    let reply=lookup(key);
                    ok=reply.is_some();
                    if let Some(v)=reply{
                        names.extend_from_slice(key.as_bytes());
                        values.extend_from_slice(v.as_bytes());
                        ends.extend([crate::wire::table_size(names.len()),crate::wire::table_size(values.len())]);
                    }
                }
                4=>return Err(PreloadFillError::InvalidUrl),
                5=>return Err(PreloadFillError::MissingSecret(self.secrets[state[1] as usize])),
                _=>unreachable!()
            }
        }
        let fill=|parts:&[PreloadPart]|render(parts,false,&names,&values,&ends).map(|p|p.0);
        let mut q=None::<Request>;
        for i in 0u32..{
            match seam_k::seam_request_preload_field(i,crate::wire::table_size(self.headers.len()),self.body.is_some()).unwrap(){
                0=>return Ok(q.unwrap()),
                1=>q=Some(Request{method:self.method.into(),timeout_ms:self.timeout_ms,..Request::get(&fill(self.url)?)}),
                2=>{let (k,v)=self.headers[i as usize-1];q.as_mut().unwrap().headers.push((k.into(),fill(v)?));}
                3=>q.as_mut().unwrap().body=fill(self.body.unwrap())?.into_bytes(),
                _=>unreachable!()
            }
        }
        unreachable!()''')
