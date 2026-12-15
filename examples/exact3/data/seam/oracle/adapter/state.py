def install(replace):
    replace("request","check_surface_grant","crate::wire::surface(self,admitted)")
    replace("request","summary","crate::wire::summary(self)")
    replace("request","body_written",'''let mut v=[0];let (_,n)=self.headers.iter().find(|(key,_)|key==BODY_WRITTEN)?;
        seam_k::seam_request_body_written(n.as_bytes(),&mut v).unwrap().then_some(v[0])''')
    for i,(name,payload) in enumerate([('message','Outcome::Message(message)'),('send','outcome'),('drop','unreachable!()')]):
        replace("request",name,'''let mode=match &self.0{None=>0,Some(Deliver::Once(_))=>1,Some(Deliver::Many(_))=>2};
        let step=seam_k::seam_request_reply(mode,EVENT).unwrap();
        if step==0{return}
        let value=match step&255{
            2=>Outcome::Failed{kind:FailureKind::Aborted,message:"the owner ended without a reply".into()},
            _=>PAYLOAD
        };
        match self.0.take().unwrap(){
            Deliver::Once(f)=>f(value),
            Deliver::Many(mut f)=>{f(value);if step>>8==2{self.0=Some(Deliver::Many(f));}}
        }'''.replace('EVENT',str(i)).replace('PAYLOAD',payload),'impl Reply {')
    replace("source","text",'''let (kind,index,n)=match self{Target::Resource(i)=>(0,i,0),Target::Mutation(i)=>(1,i,0),Target::Sent(i,n)=>(2,i,n)};
        crate::wire::text(64,|dst|seam_k::seam_source_target(kind,index as u64,n,dst))''')
    replace("store","runner_owned",'seam_k::seam_store_runner_owned(name.as_bytes()).unwrap()')
    replace("store/presence","has",'''self.reads.set(self.reads.get()+1);
        seam_k::seam_store_presence_has(self.is_granted(name),self.values.contains_key(name),self.occupancy(name).map_or(0,|o|o as u32+1)).unwrap()''')
    replace('store/presence','writes_locked','''seam_k::seam_store_presence_writes_locked(self.presence_of(name).map_or(0,|p|1+p.optional as u32),self.occupancy(name).map_or(0,|o|o as u32+1)).unwrap()''')
    replace('store/presence','settle_entries','''let mut locked=false;
        for (name,policy) in presence {
            let key=entry_name(name);
            let said=values.get(&key).and_then(|s|Occupancy::from_word(s)).map_or(0,|o|o as u32+1);
            let id=seam_k::seam_store_presence_settle(1+policy.optional as u32,said,values.contains_key(name)).unwrap();
            let occ=[Occupancy::Absent,Occupancy::Plain,Occupancy::Pending,Occupancy::Locked][id as usize-1];
            values.insert(key,occ.word().as_bytes().to_vec());
            if occ.locked(){values.remove(name);locked=true;}
        }
        locked''')
    replace('store/presence','adopt_occupancy','''let before=self.occupancy(name).map_or(0,|o|o as u32+1);
        let result=seam_k::seam_store_presence_adopt(before,occupancy as u32+1,self.values.contains_key(name)).unwrap();
        if result&1!=0{
            let key=entry_name(name);
            self.remember(name);
            self.remember(&key);
            self.values.insert(key,occupancy.word().as_bytes().to_vec());
        }
        if result&2!=0{self.values.remove(name);}
        if result&4!=0{if let Some(value)=plain(){self.values.insert(name.into(),value);}}
        self.revision+=u64::from(result&8!=0);
        result&8!=0''')
    replace("store/socket","is_open","let rows:Vec<_>=store.socket_open.iter().flat_map(|&(r,t)|[r as u64,t]).collect();seam_k::seam_store_socket_open(&rows,self.resource as u64,self.ticket).unwrap()")
    replace("store/socket","buffered_amount",'''let rows:Vec<_>=store.socket_open.iter().flat_map(|&(r,t)|[r as u64,t]).collect();
        let transport:Vec<_>=store.socket_buffered.iter().flat_map(|&(r,n)|[r as u64,n]).collect();
        let staged:Vec<_>=store.sockets.iter().flat_map(|(r,op)|[*r as u64,0,op.size() as u64]).collect();
        seam_k::seam_store_socket_amount(&rows,&transport,&staged,self.resource as u64,self.ticket).unwrap()''')
    replace("store/socket","send",'''let rows:Vec<_>=store.socket_open.iter().flat_map(|&(r,t)|[r as u64,t]).collect();
        let transport:Vec<_>=store.socket_buffered.iter().flat_map(|&(r,n)|[r as u64,n]).collect();
        let mut staged:Vec<_>=store.sockets.iter().flat_map(|(r,op)|[*r as u64,2*(matches!(op,SocketOp::Close{..}) as u64),op.size() as u64]).collect();
        staged.extend([0;3]);
        let (mode,resource,ticket,label)=match store.socket_call{
            SocketCall::None=>(0,0,0,""),
            SocketCall::Mapper(s)=>(2,s.resource as u64,s.ticket,"mapper call"),
            SocketCall::Mutation=>(1,0,0,"mutation")
        };
        let mut call=[mode,resource,ticket,0,store.sockets.len() as u64];
        let (kind,code,size)=match &op{SocketOp::Text(s)=>(0,0,s.len()),SocketOp::Binary(b)=>(1,0,b.len()),SocketOp::Close{code,reason}=>(2,*code as u32,reason.len()),_=>(3,0,0)};
        let result=seam_k::seam_store_socket_send(&rows,&transport,&mut staged,&mut call,self.resource as u64,self.ticket,kind,code,size as u64).unwrap();
        let message=match result {
            0=>{store.sockets.push((self.resource,op));return Ok(())}
            1=>"InvalidAccessError: invalid socket close code".into(),
            2=>"SyntaxError: socket close reason exceeds 123 UTF-8 bytes".into(),
            3=>"a socket handle sends text, binary or a close".into(),
            4=>return Err(invalid("a mapper sends only on its own socket")),
            5=>return Err(invalid("a socket sends only from a mutation's answer or its own mapper")),
            6=>return Err(invalid("the socket is not open")),
            7=>format!("QuotaExceededError: socket {label} exceeds 256 operations"),
            8=>format!("QuotaExceededError: socket {label} exceeds 1 MiB"),
            9=>"QuotaExceededError: socket buffer exceeds 1 MiB".into(),
            _=>unreachable!()
        };
        if call[3]!=0{store.socket_overload=Some(message.clone())}
        Err(DataError::Unavailable(message))''')
    replace('store','is_granted','''let mut names=Vec::new();
        let mut ends=Vec::new();
        for g in &self.granted{names.extend(g.as_bytes());ends.push(names.len() as u32)}
        seam_k::seam_store_membership(name.as_bytes(),&names,&ends).unwrap()''')
    replace('store','read','''let v=self.values.get(name);
        let action=seam_k::seam_store_read(name.as_bytes(),v.map_or(&[],Vec::as_slice),self.is_granted(name),v.is_some(),self.occupancy(name).map_or(0,|o|o as u32+1)).unwrap();
        self.reads.set(self.reads.get()+usize::from(action!=0));
        match action{
            0|1=>Ok(None),
            2=>Err(StoreError::Locked(name.to_owned())),
            3=>Ok(Some(std::str::from_utf8(v.unwrap()).unwrap())),
            _=>unreachable!()
        }''','impl Store {')
    for method in ['set','set_durable','forget','forget_durable']:
        value='None' if method.startswith('forget') else 'Some(value)'
        durable=str(method.endswith('durable')).lower()
        replace('store',method,f'self.apply_k(name,{value},{durable})')
    replace("source","handler",'''let own=self.0.handler.lock().unwrap_or_else(|e|e.into_inner()).clone();
        match seam_k::seam_source_native_handler(u64::from(own.is_some()),2).unwrap(){
            1=>own,_=>self.0.hosted.lock().unwrap_or_else(|e|e.into_inner()).clone()
        }''')
    replace("source","hosted_call",'''let call=self.0.hosted_call.lock().unwrap_or_else(|e|e.into_inner()).clone()?;
        let slots=self.0.clone();
        Some(std::sync::Arc::new(move |body:&[u8]|{
            let key=crate::wire::optional(body.len()+4,|dst|seam_k::seam_source_native_key(body,&mut vec![0;body.len()],dst));
            let cached=key.as_ref().and_then(|k|slots.sync.lock().unwrap_or_else(|e|e.into_inner()).as_ref().and_then(|table|table.get(k).cloned()));
            match seam_k::seam_source_native_action(key.is_some(),cached.is_some(),matches!(&cached,Some(Some(_)))).unwrap(){
                1=>call(body),
                2=>Ok(br#"{"error":"NotSupportedError"}"#.to_vec()),
                3=>Ok(cached.unwrap().unwrap()),
                _=>unreachable!()
            }
        }))''')
    replace("failure","error",'''let mut fields=[0;3];assert!(seam_k::seam_failure_new(message.as_bytes(),&mut fields).unwrap());
        Failure{code:FailureCode::ALL[fields[0] as usize-1],message:message[..fields[1] as usize].into(),reason:message[..fields[2] as usize].into()}''')
