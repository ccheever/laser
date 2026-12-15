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
    replace("store/socket","new",'''let mut pair=[0;2];
        assert!(seam_k::seam_store_socket_set(&[resource as u64,ticket],&mut pair).unwrap());
        Self{resource:pair[0] as usize,ticket:pair[1]}''')
    for field in ("resource","ticket"):
        replace("store/socket",field,f"Self::new(self.resource,self.ticket).{field}")
    replace("store/socket","set_socket_open",'''let rows:Vec<_>=open.iter().flat_map(|&(r,t)|[r as u64,t]).collect();
        let mut dst=vec![0;rows.len()];
        assert!(seam_k::seam_store_socket_set(&rows,&mut dst).unwrap());
        self.socket_open=dst.chunks_exact(2).map(|r|(r[0] as usize,r[1])).collect();''')
    encode='''let (mode,r,t)=match call{
            SocketCall::None=>(0,0,0),
            SocketCall::Mutation=>(1,0,0),
            SocketCall::Mapper(s)=>(2,s.resource as u64,s.ticket)
        };
        let mut state=[0;4];
        assert!(seam_k::seam_store_socket_begin(mode,r,t,&mut state).unwrap());
        '''
    decode='''match state[0]{0=>SocketCall::None,1=>SocketCall::Mutation,2=>SocketCall::Mapper(Socket::new(state[1] as usize,state[2])),_=>unreachable!()}'''
    replace("store/socket","set_socket_call",encode+'self.socket_call='+decode+';if state[3]==0{self.socket_overload=None;}')
    replace("store/socket","socket_call",'let call=self.socket_call;'+encode+decode)
    replace("store/socket","socket",'let call=self.socket_call;'+encode+'seam_k::seam_store_socket_mapper(&state).unwrap().then(||Socket::new(state[1] as usize,state[2]))')
    replace("store/socket","end_socket_call",'let call=self.socket_call;'+encode+'''state[3]=self.socket_overload.is_some() as u64;
        let override_result=seam_k::seam_store_socket_end(&mut state,0).unwrap();
        self.socket_call='''+decode+''';
        let why=self.socket_overload.take();
        match override_result{0=>result,_=>Err(DataError::Unavailable(why.unwrap()))}''')
    replace("store/socket","note_socket_overload",'''self.socket_overload=Some(crate::wire::text(why.len(),|b|seam_k::seam_store_socket_note(why.as_bytes(),b)))''')
    replace("store/socket","socket_overload",'''let s=self.socket_overload.as_deref()?;
        let n=seam_k::seam_store_socket_note(s.as_bytes(),&mut vec![0;s.len()]).unwrap();
        s.get(..n as usize)''')
    replace("store/socket","send",'''let rows:Vec<_>=store.socket_open.iter().flat_map(|&(r,t)|[r as u64,t]).collect();
        let transport:Vec<_>=store.socket_buffered.iter().flat_map(|&(r,n)|[r as u64,n]).collect();
        let mut staged:Vec<_>=store.sockets.iter().flat_map(|(r,op)|[*r as u64,2*(matches!(op,SocketOp::Close{..}) as u64),op.size() as u64]).collect();
        staged.extend([0;3]);
        let call=store.socket_call;
        '''+encode+'''let mut call=[state[0],state[1],state[2],0,store.sockets.len() as u64];
        let (kind,code,data)=match &op{SocketOp::Text(s)=>(0,0,s.as_bytes()),SocketOp::Binary(b)=>(1,0,b.as_slice()),SocketOp::Close{code,reason}=>(2,*code as u32,reason.as_bytes()),_=>(3,0,&[][..])};
        let result=seam_k::seam_store_socket_send(&rows,&transport,&mut staged,&mut call,self.resource as u64,self.ticket,kind,code,data.len() as u64).unwrap();
        if result==0{
            let mut hdr=[0;3];
            let mut dst=vec![0;data.len()];
            let p=3*(call[4] as usize-1);
            let n=seam_k::seam_store_socket_payload(&staged[p..],code,data,&mut hdr,&mut dst).unwrap();
            assert_eq!(n as usize,dst.len());
            let item=match hdr[1]{
                0=>SocketOp::Text(String::from_utf8(dst).unwrap()),
                1=>SocketOp::Binary(dst),
                2=>SocketOp::Close{code:hdr[2] as u16,reason:String::from_utf8(dst).unwrap()},
                _=>unreachable!()
            };
            store.sockets.push((hdr[0] as usize,item));
            return Ok(())
        }
        let message=crate::wire::text(128,|b|seam_k::seam_store_socket_error(result,seam_k::seam_store_socket_mapper(&call)?,b));
        if call[3]!=0{store.socket_overload=Some(message.clone())}
        Err(DataError::Unavailable(message))''')
    replace('store','is_granted','''let mut names=Vec::new();
        let mut ends=Vec::new();
        for g in &self.granted{names.extend(g.as_bytes());ends.push(crate::wire::table_size(names.len()))}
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
    for fn,locked in [('locked_message','true'),('unsupported_message','false')]:
        replace('store/presence',fn,f'crate::wire::text(160+name.len(),|dst|seam_k::seam_store_presence_message(name.as_bytes(),{locked},dst))')
    replace('store/presence','entry_name','crate::wire::text(name.len()+Store::PRESENCE.len(),|dst|seam_k::seam_store_presence_key(name.as_bytes(),dst))')
    index='''let mut names=vec![];
        let mut ends=vec![];
        for (k,_) in presence{names.extend_from_slice(k.as_bytes());ends.push(crate::wire::table_size(names.len()));}
        '''
    for fn,mode in [('presence_entry',1),('admits_entry',2)]:
        replace('store/presence',fn,index+f'seam_k::seam_store_presence_select({mode},name.as_bytes(),&names,&ends).unwrap()==1')
    replace('store/presence','presence_of','let presence=&self.presence;'+index+'''let id=seam_k::seam_store_presence_select(0,name.as_bytes(),&names,&ends).unwrap();
        presence.get(id as usize).map(|p|&p.1)''')
    replace('store/presence','call_snapshot','''let mut names=vec![];
        let mut ends=vec![];
        for k in granted{names.extend_from_slice(k.as_bytes());ends.push(crate::wire::table_size(names.len()));}
        self.snapshot().into_iter().filter(|(k,_)|seam_k::seam_store_presence_select(3,k.as_bytes(),&names,&ends).unwrap()==1).collect()''')
    replace('store/presence','occupancy','''self.presence_of(name)?;
        let said=self.values.get(&entry_name(name)).and_then(|w|Occupancy::from_word(w)).map_or(0,|o|1+o as u32);
        let id=seam_k::seam_store_presence_settle(2,said,self.values.contains_key(name)).unwrap();
        [Occupancy::Absent,Occupancy::Plain,Occupancy::Pending,Occupancy::Locked].get(id as usize-1).copied()''')
    replace('store/presence','presence_capable','seam_k::seam_store_presence_capable(self.values.get(Self::PRESENCE).map_or(&[],Vec::as_slice)).unwrap()')
    replace('store/presence','set_presence_capable','''let mut marker=[0];
        match seam_k::seam_store_presence_capability(capable,&mut marker).unwrap(){
            0=>{self.values.remove(Self::PRESENCE);}
            n=>{self.values.insert(Self::PRESENCE.into(),marker[..n as usize].to_vec());}
        }''')
    replace('store/presence','locked','''self.reads.set(self.reads.get()+1);
        seam_k::seam_store_presence_locked(self.is_granted(name),self.occupancy(name).map_or(0,|o|o as u32+1)).unwrap()''')
    replace('store/presence','take_locked_read','''let mut latch=self.locked_read.borrow_mut();
        let name=latch.as_deref().unwrap_or("");
        let copy=crate::wire::optional(name.len(),|dst|seam_k::seam_store_presence_take(latch.is_some(),name.as_bytes(),dst));
        if copy.is_some(){*latch=None;}
        copy''')
    for fn,tag in [('set_locked',1),('written_plain',2),('absent',3)]:
        change=f'''let mask=seam_k::seam_store_presence_change({tag},self.occupancy(name).map_or(0,|o|o as u32+1),self.presence_capable()).unwrap();
        let key=entry_name(name);
        '''
        if tag==1:
            change+='''if mask==u32::MAX{return Err(StoreError::NotSupported(name.into()))}
        if mask&8!=0{
            self.remember(name);
            self.remember(&key);
            self.values.remove(name);
            self.revision+=1;
        }
        '''
        change+='''if mask&7!=0{
            let marker=[Occupancy::Absent,Occupancy::Plain,Occupancy::Pending,Occupancy::Locked][(mask&7) as usize-1];
            if mask&8==0{self.remember(&key);}
            self.values.insert(key,marker.word().as_bytes().to_vec());
        }'''
        if tag==1:
            change+='''
        if mask&16!=0{self.writes.push(StoreWrite{durable:false,name:name.to_owned(),value:Some(value.into())});}
        Ok(())'''
        replace('store/presence',fn,change)
