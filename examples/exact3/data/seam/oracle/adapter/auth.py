def install(replace):
    def auth(name,body):
        replace("auth",name,body)
    auth("parse",'''let mut f=[0;5];
        if !seam_k::seam_auth_offsets(text.as_bytes(),&mut f).unwrap(){return None}
        let [c,h,p,q,end]=f.map(|i|i as usize);
        Some(Url{scheme:crate::wire::text(c,|b|seam_k::seam_auth_scheme(&text.as_bytes()[..c],b)),authority:(h!=p).then(||&text[h..p]),path:&text[p..q],query:(q<end).then(||&text[q+1..end]),fragment:(end<text.len()).then(||&text[end+1..])})''')
    auth("from_json",'''let mut url=vec![0;json.len()];
        let (mut cb,mut state,mut message)=(url.clone(),url.clone(),url.clone());
        let mut f=[0;5];
        let error=crate::wire::text(256,|dst|seam_k::seam_auth_load(json.as_bytes(),&mut url,&mut cb,&mut state,&mut message,&mut f,dst));
        if !error.is_empty(){return Err(error)}
        let take=|mut b:Vec<u8>,n:u32|{b.truncate(n as usize);String::from_utf8(b).unwrap()};
        Ok(Session{url:take(url,f[0]),callback:take(cb,f[1]),state:take(state,f[2]),message:(f[3]!=u32::MAX).then(||take(message,f[3])),ephemeral:f[4]!=0})''')
    auth("to_json",'''let m=self.message.as_deref().unwrap_or("");
        crate::wire::text(128+6*(self.url.len()+self.callback.len()+self.state.len()+m.len()),|dst|seam_k::seam_auth_json(self.url.as_bytes(),self.callback.as_bytes(),self.state.as_bytes(),m.as_bytes(),self.ephemeral,self.message.is_some(),dst))''')
    auth("summary_with",'''let n=self.url.len()*3;
        crate::wire::text(256+30*n+6*(self.callback.len()+self.state.len()),|dst|seam_k::seam_auth_summary(self.url.as_bytes(),self.callback.as_bytes(),self.state.as_bytes(),fixture.unwrap_or("").as_bytes(),self.ephemeral,&mut vec![0;n],&mut vec![0;n],&mut vec![0;n],dst))''')
    auth("same","seam_k::seam_auth_same(a.as_bytes(),b.as_bytes()).unwrap()")
    auth("decode","crate::wire::text(text.len()*3,|dst|seam_k::seam_auth_decode(text.as_bytes(),&mut vec![0;text.len()],dst))")
    auth("declared_fixture","value.filter(|s|seam_k::seam_auth_loopback(s.as_bytes(),true,agent).unwrap()!=0)")
    auth("loopback_callback",'''let result=seam_k::seam_auth_loopback(callback.as_bytes(),false,false).unwrap();
        (result!=0).then(||(if result>>16&65535==5{"[::1]"}else{"127.0.0.1"},result as u16,callback[(result>>32) as usize..].into()))''')
    for name,callback,state,code in [('accept','session.callback.as_bytes()','session.state.as_bytes()','false'),('one_code_or_error','&[]','&[]','true')]:
        auth(name,f'''let n=3*got.len();
        let error=crate::wire::text(256,|dst|seam_k::seam_auth_accept({callback},{state},got.as_bytes(),{code},&mut vec![0;n],&mut vec![0;n],&mut vec![0;n],dst));
        if error.is_empty(){{Ok(())}}else{{Err(error)}}''')
    auth("carrier_callback",'''let web=web_origin.unwrap_or("");
        let mut out=vec![0;grants.len()+web.len()+64];
        let n=seam_k::seam_auth_carrier(grants.as_bytes(),web.as_bytes(),web_origin.is_some(),&mut out).unwrap();
        if n==u32::MAX{return None}
        out.truncate(n as usize);
        Some(String::from_utf8(out).unwrap())''')
    auth("session_grant_refusal",'''let s=crate::wire::text(256+2*grants.len(),|dst|seam_k::seam_auth_refusal(grants.as_bytes(),&mut vec![0;grants.len()],dst));
        (!s.is_empty()).then_some(s)''')
    auth("check_grants",'''let n=1024+8*(session.url.len()+session.callback.len()+admitted.len()+scope.unwrap_or("").len()+web_origin.unwrap_or("").len());
        let result=crate::wire::text(n,|dst|seam_k::seam_auth_check(session.url.as_bytes(),session.callback.as_bytes(),admitted.as_bytes(),scope.unwrap_or(admitted).as_bytes(),web_origin.unwrap_or("").as_bytes(),scope.is_some(),web_origin.is_some(),&mut vec![0;n],&mut vec![0;n],&mut vec![0;n],&mut vec![0;n],&mut vec![0;n],&mut vec![0;n],dst));
        if result.is_empty(){Ok(())}else{Err(result)}''')
    auth("query_pairs",'''let mut cursor=[0];
        let mut tmp=vec![0;query.len()];
        let mut k=vec![0;query.len()*3];
        let mut v=k.clone();
        std::iter::from_fn(move ||{
            let n=seam_k::seam_auth_next(query.as_bytes(),&mut cursor,&mut tmp,&mut k,&mut v).unwrap();
            if n==u64::MAX{return None}
            Some((String::from_utf8(k[..(n>>32) as usize].to_vec()).unwrap(),
                String::from_utf8(v[..(n & 0xffff_ffff) as usize].to_vec()).unwrap()))
        })''')
    auth("origin",'''let authority=self.authority.unwrap_or_default();
        crate::wire::optional(self.scheme.len()+authority.len()+3,|dst|seam_k::seam_auth_authority(self.scheme.as_bytes(),authority.as_bytes(),self.authority.is_some(),dst))''')
    auth("origin_admits",'''let origin=url.origin().unwrap_or_default();
        let n=1024+8*(origin.len()+grant.len());
        seam_k::seam_auth_admits(grant.as_bytes(),origin.as_bytes(),&mut vec![0;n],&mut vec![0;n],&mut vec![0;n],&mut vec![0;n],&mut vec![0;n]).unwrap()''')
    auth("callbacks",'''let mut cursor=[0];
        std::iter::from_fn(||crate::wire::span(grants,seam_k::seam_auth_callback(grants.as_bytes(),&mut cursor).unwrap()).map(str::to_owned)).collect()''')
    auth("fixture_origin",'''let var=|agent|crate::wire::text(32,|dst|seam_k::seam_auth_variable(agent,dst));
        let agent=std::env::var_os(var(true)).is_some();
        declared_fixture(std::env::var(var(false)).ok(),agent)''')
