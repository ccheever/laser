from .install import body,replace

def session(src):
    p=src/'lib.rs'
    s=p.read_text()
    s=replace(s,'waiting: VecDeque::new(),','waiting: Vec::new(),')
    s=replace(s,'    current: SubmissionId,','    state:[u64;11],\n    ids:Vec<k::WgQueued>,')
    s=replace(s,'    waiting: VecDeque<(SubmissionId, Frame)>,','    waiting: Vec<Option<Frame>>,')
    s=replace(s,'    lost: bool,\n    simulated: bool,\n    presented: Option<Handle<Texture>>,','')
    s=replace(s,'            lost: false,\n            simulated: false,\n            presented: None,','')
    s=replace(s,'current: SubmissionId(0),','state:{let mut words=[0;11];k::wg_open(&mut words,1,requested.0).unwrap();words},ids:vec![],')
    s=body(s,'callbacks(','''
        let generation=self.table.generation;
        let tx=self.tx.clone();
        let signal=self.loss_signal.clone();
        let complete=move |loss:bool,detail:&str| {
            let request=k::wg_callback(generation,loss).unwrap();
            let generation=(request>>32) as u32;
            if request&1!=0 {signal.store(true,std::sync::atomic::Ordering::Relaxed);}
            let body=match request as u32 & !1 {
                2=>ReplyBody::DeviceLost{generation},
                4=>ReplyBody::Fault{command_index:None,reason:platform_reason(11,0,detail)},
                _=>unreachable!()
            };
            tx.send(Reply{submission:SubmissionId(0),generation,body});
        };
        let lost=complete.clone();
        self.raw.set_device_lost_callback(move |_,_|lost(true,""));
        self.raw.on_uncaptured_error(Arc::new(move |error|complete(false,&error.to_string())));''')
    s=body(s,'presented(','''self.state[4].checked_sub(1).map(|index|Handle::new(index as _,self.state[5] as _))''')
    s=body(s,'generation(','''self.state[0] as u32''')
    s=body(s,'capabilities(','''Capabilities(self.state[1] as u32)''')
    s=body(s,'pending(','''k::wg_pending(!self.replies.is_empty(), self.state[6]!=0,self.state[7]!=0,!self.errors.is_empty(),
        self.uploads.pending(), self.readbacks.load(std::sync::atomic::Ordering::Acquire)!=0,
        self.unread.load(std::sync::atomic::Ordering::Acquire)!=0).unwrap()''')
    s=body(s,'adapter_identity(','''use wgpu::Backend as B;
        let b=self.adapter.backend;
        AdapterIdentity{backend:k::wg_backend(b==B::Vulkan,b==B::Metal,b==B::Dx12,b==B::BrowserWebGpu).unwrap() as _,vendor:self.adapter.vendor,device:self.adapter.device}''')
    s=replace(s,'if !self.lost {\n            self.lost = true;\n            self.simulated = true;', 'if k::wg_loss(&mut self.state,false).unwrap(){')
    s=replace(s,'if !self.lost || !self.simulated {','if k::wg_recover(self.state[2] as _,self.generation(),false,false,false,0).unwrap()==6 {')
    s=replace(s,'if !self.lost {','if k::wg_recover(self.state[2] as _,self.generation(),true,cfg!(target_arch="wasm32"),false,0).unwrap()==7 {')
    for physical in ['true','false']:
        a=s.index('let generation = self\n            .generation()')
        b=s.index(';\n',a)+1
        s=s[:a]+f'''let generation=k::wg_generation(self.generation(),self.state[2] as _,{physical}).unwrap();
        if generation==0 {{return Err("generation exhausted; fix: create a session".into());}}'''+s[b:]
    a=s.index('        #[cfg(debug_assertions)]\n        if std::mem::take(&mut self.fail_recovery)')
    b=s.index('        next.surfaces = ',a)
    s=s[:a]+'''        #[cfg(debug_assertions)]
        let forced=std::mem::take(&mut self.fail_recovery);
        #[cfg(not(debug_assertions))]
        let forced=false;
        let step=|done|k::wg_recover(self.state[2] as u32,self.generation(),true,cfg!(target_arch="wasm32"),forced,done).unwrap();
        let request=step(1);
        match request {
            9=>return Err("forced recovery failure; fix: retry recovery on this session".into()),
            #[cfg(target_arch="wasm32")]
            4=>for (target,size) in self.surfaces.values(){next.configure(target,*size).await?;},
            #[cfg(not(target_arch="wasm32"))]
            3=>self.hand_windows(&mut next)?,
            _=>unreachable!()
        }
        assert_eq!(k::wg_recover(self.state[2] as u32,self.generation(),true,cfg!(target_arch="wasm32"),false,2).unwrap(),5);
'''+s[b:]
    a=s.index('        if cfg!(target_arch = "wasm32")',s.index('    fn submit('))
    b=s.index('            self.current = submission;',a)
    s=s[:a]+'''        if k::wg_pre_poll(cfg!(target_arch="wasm32"),self.loss_signal.load(std::sync::atomic::Ordering::Relaxed)).unwrap(){
'''+s[b:]
    s=replace(s,'next.table.generation = generation;', '''next.table.generation=generation;
        k::wg_open(&mut next.state,generation,next.table.capabilities.0).unwrap();''')
    s=replace(s,'self.lost = false;\n        self.simulated = false;', '''let current=self.state[3];
        k::wg_open(&mut self.state,generation,self.table.capabilities.0).unwrap();
        self.state[3]=current;''')
    s=replace(s,'self.presented = None;','')
    s=replace(s,'''if reply.generation != self.generation() || self.lost {
                continue;
            }
            if matches!(reply.body, ReplyBody::DeviceLost { .. }) {
                self.lost = true;''','''let action=k::wg_receive(self.generation(),reply.generation,self.state[2] as _,matches!(reply.body,ReplyBody::DeviceLost{..})).unwrap();
            if action==0 {continue;}
            if action==2 {
                k::wg_loss(&mut self.state,true).unwrap();''')
    s=replace(s,'self.current = submission;', 'k::wg_start(&mut self.state,&mut self.ids,submission.0,true).unwrap();')
    s=replace(s,'self.current','SubmissionId(self.state[3])')
    s=replace(s,'let extra = Capabilities::BASE_INSTANCE | Capabilities::SAMPLE_COUNT_TWO;','')
    s=replace(s,'requested.0 & !extra.0','k::wg_regular(requested.0).unwrap()')
    a=s.index('        if !adapter\n')
    b=s.index('            return Err(',a)
    s=s[:a]+'''        if k::wg_comparison(requested.0,
            adapter.features().contains(wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES),
            rgba.flags.contains(wgpu::TextureFormatFeatureFlags::MULTISAMPLE_RESOLVE),
            rgba.flags.sample_count_supported(2),depth.flags.sample_count_supported(2)).unwrap()==2 {
'''+s[b:]
    p.write_text(s)
    p=src/'submit.rs'
    s=p.read_text()
    a=s.index('        if self.staged.is_some() {')
    b=s.index('            self.reply(',a)
    s=s[:a]+'''        let action=loop {
            match k::wg_start(&mut self.state,&mut self.ids,submission.0,false).unwrap(){
                3=>{
                    let n=k::wg_compact(&mut self.state,&mut self.ids).unwrap() as usize;
                    if n==self.ids.len(){self.ids.push(Default::default());self.waiting.push(None)}
                }
                1=>{self.waiting[self.state[10] as usize]=Some(frame.clone());return}
                action=>break action
            }
        };
        if action==2 {
'''+s[b:]
    s=replace(s,'self.staged = Some(Staged {','k::wg_stage(&mut self.state,true).unwrap();self.staged = Some(Staged {')
    s=replace(s,'self.current = pending.submission;','k::wg_stage(&mut self.state,false).unwrap();debug_assert_eq!(pending.submission,SubmissionId(self.state[3]));')
    a=s.index('        while self.staged.is_none() {')
    b=s.index('            self.start(',a)
    s=s[:a]+'''        loop {
            #[cfg(debug_assertions)]
            if self.reverse_queue && self.state[6]==0 {
                k::wg_reverse(&mut self.ids,self.state[8] as u32,self.state[7] as u32).unwrap();
                self.reverse_queue=false;
            }
            if k::wg_next(&mut self.state,&self.ids,false).unwrap()==u32::MAX {break;}
            let frame=self.waiting[self.state[10] as usize].take().unwrap();
            let id=SubmissionId(self.state[3]);
'''+s[b:]
    s=body(s,'cancel_pending(','''
        self.errors.clear();
        self.uploads=UploadBelt::new();
        loop {
            match k::wg_cancel(&mut self.state,&self.ids).unwrap(){
                0=>break,
                1=>{self.staged.take().unwrap();}
                2=>{self.waiting[self.state[10] as usize].take().unwrap();}
                _=>unreachable!()
            }
            self.reply(ReplyBody::Refused(Refusal{command_index:0,reason:"device lost before commit; fix: recover and resubmit".into()}));
        }''')
    s=replace(s,'self.current','SubmissionId(self.state[3])')
    p.write_text(s)
    for name in ['window','execute']:
        p=src/(name+'.rs')
        s=replace(p.read_text(),'self.current','SubmissionId(self.state[3])')
        s=s.replace('self.lost ||','self.state[2]!=0 ||')
        s=s.replace('self.presented = Some(*texture);','crate::k::wg_picture(&mut self.state,texture.index,texture.generation).unwrap();')
        p.write_text(s)
