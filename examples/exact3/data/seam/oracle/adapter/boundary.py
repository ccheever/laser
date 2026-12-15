def install(replace):
    replace('request','io_grants','crate::wire::text(spec.len(),|dst|seam_k::seam_request_io_grants(spec.as_bytes(),dst))')
    replace('grants','own','seam_k::seam_grants_own(line.as_bytes()).unwrap()')
    replace('grants','redacted','let mut b=vec![0;url.len()];let r=seam_k::seam_grants_redacted(url.as_bytes(),&mut b).unwrap();b.truncate((r & 0xffff_ffff) as usize);(String::from_utf8(b).unwrap(),r>>32!=0)')
    replace('grants','admitting','''let s=scope.unwrap_or(spec);
        let n=1024+8*(spec.len()+s.len()+url.len());
        let v=seam_k::seam_grants_admitting(spec.as_bytes(),s.as_bytes(),url.as_bytes(),scope.is_some(),crate::listen::SUN_PATH.try_into().unwrap(),&mut vec![0;n],&mut vec![0;n],&mut vec![0;n],&mut vec![0;n]).unwrap();
        crate::wire::span(s,v)''')
    replace('listen','grant_prefix','crate::wire::span(line,seam_k::seam_listen_grant_prefix(line.as_bytes()).unwrap())')
    replace('listen','default','''let mut f=[0;5];assert!(seam_k::seam_listen_defaults(&mut f).unwrap());
        Self{takeover:f[0]!=0,first_line_timeout_ms:(f[1]!=0).then_some(f[2]),max_line_bytes:f[3],max_connections:f[4]}''')
    replace('listen','name','crate::wire::word(self as u32+1,seam_k::seam_listen_end_name,"peer app timeout overflow")','impl EndReason {')
    replace('listen','name','crate::wire::word(self as u32+1,seam_k::seam_listen_standing_name,"binding waiting listening displaced")','impl Standing {')
    replace('listen','grant_refusal','seam_k::seam_listen_grant_refusal(line.as_bytes()).unwrap().then(||crate::wire::text(line.len()+80,|b|seam_k::seam_listen_error(6,line.as_bytes(),SUN_PATH.try_into().unwrap(),b)))')
    replace('listen','under','seam_k::seam_listen_under(path.as_bytes(),prefix.as_bytes()).unwrap()')
    replace('listen','refusal','''let code=seam_k::seam_listen_refusal(self.first_line_timeout_ms.is_some(),self.first_line_timeout_ms.unwrap_or_default(),self.max_line_bytes,self.max_connections).unwrap();
        (code!=0).then(||crate::wire::static_text(&["exactListen: firstLineTimeout is 1 to 600000 ms","exactListen: maxLineBytes is 1 to 1048576","exactListen: maxConnections is 1 to 64"],|b|seam_k::seam_listen_error(code+6,&[],SUN_PATH.try_into().unwrap(),b)))''')
    replace('listen','unix_path','''match seam_k::seam_listen_unix_path(address.as_bytes(),SUN_PATH.try_into().unwrap()).unwrap(){
        0=>Ok(&address[5..]),
        code=>Err(crate::wire::text(address.len()+96,|b|seam_k::seam_listen_error(code,address.as_bytes(),SUN_PATH.try_into().unwrap(),b)))}''')
    replace('listen','admitting','''let s=scope.unwrap_or(spec);
        let mut cursor=[0;5];
        let mut real:Option<String>=None;
        loop{
            match seam_k::seam_listen_admitting(spec.as_bytes(),s.as_bytes(),path.as_bytes(),scope.is_some(),real.is_some(),real.as_deref().unwrap_or("").as_bytes(),&mut cursor).unwrap(){
            0=>return None,
            1=>return Some(&s[cursor[1] as usize..][..cursor[2] as usize]),
            2=>real=Some(resolve(&s[cursor[3] as usize..][..cursor[4] as usize])),
            _=>unreachable!()}
        }''')
    replace('local_network','refusal','crate::wire::reason(&["","person-required","local network access is denied"],seam_k::seam_local_network_refusal(self.origin as u32+1,self.substitute.map_or(0,|v|v as u32+1),fact() as u32+1,risk).unwrap())')
    replace('local_network','static_risk','seam_k::seam_local_network_static_risk(host.as_bytes()).unwrap()')
    replace('process','summary','''let part=|program|crate::wire::optional(body.len()+7,|dst|seam_k::seam_process_summary(body,program,&mut vec![0;body.len()],dst));(part(false).unwrap(),part(true))''')
    replace('encoding','base64','''let mut b=vec![0;bytes.len().div_ceil(3)*4];let n=seam_k::base_encode64(bytes,&mut b).unwrap();assert_eq!(n as usize,b.len());String::from_utf8(b).unwrap()''')
    replace('encoding','unbase64','let mut b=vec![0;text.len()];let n=seam_k::seam_encoding_unbase64(text.as_bytes(),&mut b).unwrap();b.truncate(n.try_into().ok()?);Some(b)')
    replace('encoding','quote','out.push_str(&crate::wire::text(6*s.len()+2,|dst|seam_k::seam_encoding_quote(s.as_bytes(),dst)))')
    replace('encoding','field_str','crate::wire::optional(json.len(),|dst|seam_k::seam_encoding_str(json.as_bytes(),key.as_bytes(),dst))')
    replace('encoding','field_num','let mut bits=[0];seam_k::seam_encoding_num(json.as_bytes(),key.as_bytes(),&mut bits).unwrap().then(||f64::from_bits(bits[0]))')
    replace('encoding','field_bool','seam_k::seam_encoding_bool(json.as_bytes(),key.as_bytes()).unwrap()')
    replace('encoding','after_key','json.get(seam_k::seam_encoding_after_key(json.as_bytes(),key.as_bytes()).unwrap() as usize..)')
    replace('encoding','has_duplicate_top_level_key','seam_k::seam_encoding_duplicate(json.as_bytes(),&mut vec![0;json.len()],&mut vec![0;json.len()]).unwrap()')
    replace('canvas_capture','path_refusal','match seam_k::seam_canvas_capture_path(path.as_bytes()).unwrap(){0=>None,1=>Some(format!("the path is longer than {MAX_PATH} bytes")),_=>Some(format!("{path:?} is not an app:/ file"))}')
    replace('canvas_capture','media_type_of','let id=seam_k::seam_canvas_capture_signature(image).unwrap();(id!=0).then(||crate::wire::word(id,seam_k::seam_canvas_capture_media_name,"image/png image/jpeg image/webp image/gif image/tiff image/bmp image/avif image/heic"))')
    replace('canvas_capture','new','Self{media_type:crate::wire::text(media_type.len()+9,|b|seam_k::seam_canvas_capture_type(media_type.as_bytes(),b)),quality:quality.filter(|q|seam_k::seam_canvas_capture_quality(*q).unwrap())}','impl Encoding {')
    replace('launch_env','given','crate::wire::environment(name,environment,&mut Default::default())')
    replace('launch_env','value','''static CACHE:std::sync::Mutex<crate::wire::Cache>=std::sync::Mutex::new((Vec::new(),Vec::new(),[0;4]));
        crate::wire::environment(name,|s|std::env::var(s).ok(),&mut CACHE.lock().unwrap_or_else(|e|e.into_inner()))''')
    for hook, tag in [('begin_effect',9),('finish',10)]:
        replace('secrets', hook, f'assert!(seam_k::seam_secrets_default({tag}).unwrap()); Ok(())')
    for tag,(fn,args) in enumerate([
        ('get','url,&[],0,None'),('native','"",&body,0,None'),('auth','"",&body,0,None'),
        ('socket','url,&[],0,None'),('post_json','url,json.as_bytes(),0,None'),
        ('storage','"",&payload,0,None'),('capture_surface','&name.into(),&[],0,None'),
        ('restore_surface','&name.into(),&bytes,0,None'),('listen','address,&[],0,Some(options)'),
        ('continuation','"",&[],token,None')]):
        replace('request',fn,f'crate::wire::request_new({tag},{args})')
    replace("encoding","push_to",'''out.push_str(&crate::wire::text(400,|dst|seam_k::seam_encoding_number(self.0.to_bits(),dst)))''')
    replace("encoding","fmt",'''f.write_str(&crate::wire::text(400,|dst|seam_k::seam_encoding_number(self.0.to_bits(),dst)))''','impl std::fmt::Display for Num')
    replace('grants','validate','''let n=1024+16*line.len();
        let why=crate::wire::text(n,|b|seam_k::seam_grants_link(line.as_bytes(),&mut vec![0;n],&mut vec![0;n],&mut vec![0;n],b));
        if why.is_empty(){Ok(())}else{Err(why)}''')
    replace('grants','parse_with','''let n=1024+16*spec.len();
        let mut t=vec![0;n];
        let mut tmp=vec![0;n];
        let mut why=vec![0;n];
        let mut dst=vec![0;n];
        let mut state=[0;7];
        let mut lines=vec![];
        let mut errors=vec![];
        let mut reply:Result<(),String>=Ok(());
        loop{
            let message=reply.as_ref().err().map_or("",String::as_str);
            dst.resize(n+message.len(),0);
            let action=seam_k::seam_grants_scan(spec.as_bytes(),link.is_some(),reply.is_ok(),message.as_bytes(),&mut state,&mut t,&mut tmp,&mut why,&mut dst).unwrap();
            let line=||&spec[state[2] as usize..state[3] as usize];
            match action{
                0=>return Ok(Grants{lines}),
                1=>lines.push(line()),
                2=>reply=link.unwrap()(line()),
                3=>errors.push(String::from_utf8(dst[..state[5] as usize].to_vec()).unwrap()),
                4=>return Err(errors),
                _=>unreachable!()
            }
        }''')
    replace('grants','secrets','''self.lines.iter().filter_map(|line|crate::wire::span(line,seam_k::seam_grants_word(line.as_bytes(),false).unwrap()))''')
    replace('grants','launch_names','''spec.lines().filter_map(|line|crate::wire::span(line,seam_k::seam_grants_word(line.as_bytes(),true).unwrap()))''')
    replace('grants','presence','''self.lines.iter().filter_map(|line|{
        let id=seam_k::seam_grants_policy(line.as_bytes(),&mut vec![0;line.len()]).unwrap();
        if id==0{return None}
        let name=crate::wire::span(line,seam_k::seam_grants_word(line.as_bytes(),false).unwrap())?;
        let policy=exact_grants::Policy::ALL[(id&7) as usize-1];
        let words=(1..5).map(|i|(id>>(4*i))&15).take_while(|&id|id!=0).map(|i|exact_grants::PLATFORM_WORDS[i as usize-1].into()).collect();
        Some((name,exact_grants::Presence{policy,optional:id&8!=0,words}))
    })''')
    replace('grants','admitting_request','''let scope=request.grants.as_deref();
        if !request.is_process(){return admitting(spec,scope,&request.url)}
        let program=crate::process::summary(&request.body).1?;
        let s=scope.unwrap_or(spec);
        crate::wire::span(s,seam_k::seam_grants_spawn(spec.as_bytes(),s.as_bytes(),program.as_bytes(),scope.is_some(),&mut vec![0;s.len()],&mut vec![0;program.len()]).unwrap())''')
    for name,items,mode,spec in [('refusal','errors.iter().map(String::as_str)',0,'""'),('declared','plan.fetches.iter().map(|row|plan.str(row.origin))',1,'""'),('with_declared','plan.fetches.iter().map(|row|plan.str(row.origin))',2,'grants')]:
        replace('grants',name,f'''let mut tape=vec![];
        let mut ends=vec![];
        for s in {items}{{tape.extend_from_slice(s.as_bytes());ends.push(crate::wire::table_size(tape.len()));}}
        let spec={spec};
        let n=256+tape.len()+16*ends.len()+spec.len();
        crate::wire::text(n,|b|seam_k::seam_grants_list(spec.as_bytes(),&tape,&ends,{mode},&mut vec![0;n],b))'''+('.lines().map(str::to_owned).collect()' if mode==1 else ''))
