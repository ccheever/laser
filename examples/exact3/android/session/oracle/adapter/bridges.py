from pathlib import Path
def bridges(read,save,chunk,code):
    s=read('lib.rs').replace('bytes: Box<[u8]>','bytes: std::sync::Mutex<Baked>').replace('bytes: bytes.into()','bytes: Baked::new(bytes)?')
    save('lib.rs',s+code('owner.rs')+Path('oracle/zeros.rs').read_text())
    s=read('ibex_carrier.rs').replace('&self.bytes,','&self.baked(),').replace('app.bytes.to_vec()','app.baked()')
    save('ibex_carrier.rs',s)
    s=read('boot.rs').replace('links.data.is_some() || links.fetches.is_some()','!crate::ffi::and_boot(links.data.is_some(),links.fetches.is_some()).unwrap()')
    s=chunk(s,'        let unwrapped =','    }\n}\n\n// Forward','''        let mut m=[0;3];
        assert!(crate::ffi::and_measure_words(text.as_bytes(),size.to_bits(),width.to_bits(),crate::zero_rules().0,&mut m).unwrap());
        let [width,height,baseline]=m.map(f32::from_bits);
        Metrics{width,height,baseline}
''')
    s=chunk(s,'        match &mut self.0 {','    }\n    fn url(&self)','''        let ready=self.0.is_ok();
        let pending=matches!(&self.0,Err(Some(_)));
        match crate::ffi::and_publish(ready,pending).unwrap() {
            2=> self.0.as_mut().ok().unwrap().take_revision(),
            1=> Err(self.0.as_mut().err().unwrap().take().unwrap()),
            _=> Ok(None),
        }
''')
    s=chunk(s,'        self.0.as_mut().map_or(Verdict::Ended','    }\n    forward!',"""        let mut done=0;
        let mut result=None;
        loop {
            done=crate::ffi::and_run(self.0.is_ok(),done).unwrap();
            match done {
                0=>return Verdict::Ended,
                1=>result=Some(self.0.as_mut().ok().unwrap().run()),
                2=>{
                    let e=self.0.as_mut().ok().unwrap();
                    e.forget_turns(e.next_turn_index());
                }
                _=>return result.unwrap(),
            }
        }
""")
    save('boot.rs',s)
    s=read('gestures.rs')
    s=chunk(s,'        if scaled_touch_slop.is_finite()', '        let mut runtime', '        feel.slop=crate::ffi::and_slop(scaled_touch_slop).unwrap();\n')
    for t in ['time_s','now_s']:s=s.replace(t+'.max(self.engine.now())','crate::ffi::and_observe('+t+',self.engine.now(),crate::zero_rules().1).unwrap()')
    s=chunk(s,'        let mut bits =','    }\n\n    /// Steps','''        crate::ffi::and_scroll(d.allow_simultaneous,d.require_scroll_failure,d.block_scroll_intercept).unwrap()
''')
    s=chunk(s,'        let tr =','    }\n\n    /// Returns `(min_detent','''        let tr=self.engine.value(node,Property::Translate);
        let values=[tr.map(|v|v.x),tr.map(|v|v.y),
            self.engine.value(node,Property::Scale).map(|v|v.x),
            self.engine.value(node,Property::Rotate).map(|v|v.x),
            self.engine.value(node,Property::Opacity).map(|v|v.x),
            self.engine.value(node,Property::Height).map(|v|v.x)];
        let mask=values.iter().enumerate().fold(0,|m,(i,v)|m|((v.is_some() as u32)<<i));
        let mut dst=[0;6];
        let active=crate::ffi::and_sample(&values.map(|x|x.unwrap_or_default().to_bits()),mask,
            self.runtime.height_program_nodes().contains(&node),self.engine.settle_time().is_some(),
            Property::ALL.iter().any(|p|self.engine.is_held(node,*p)),&mut dst).unwrap();
        (dst.map(f64::from_bits),active)
''')
    s=chunk(s,'        if property == Property::Height','        self.observe(node, property, value, now_s)','''        if !crate::ffi::and_idle(property==Property::Height,self.runtime.height_program_nodes().contains(&node),
            self.engine.is_held(node,property),self.engine.target(node,property)==Some(value)).unwrap(){return false}
''')
    s=chunk(s,'    match kind {','\n}\n\n#[cfg(test)]','    crate::ffi::and_haptic(kind as u32).unwrap()')
    for name,ty,val in [('commits','GestureCommit','commit'),('haptics','HapticCue','cue')]:
        q='pending_'+name
        s=s.replace(q+': Vec<'+ty+'>',q+': Queue<'+ty+'>').replace(q+': Vec::new()',q+': Queue::new()')
        s=s.replace('self.'+q+'.retain(|'+val+'| '+val+'.node != node)','self.'+q+'.detach(node)')
        s=s.replace('core::mem::take(&mut self.'+q+')','self.'+q+'.take()').replace('self.'+q+'.push('+('*cue' if val=='cue' else 'commit.clone()')+')','self.'+q+'.push('+val+')')
    s=chunk(s,'        for (prop, val) in [','        let spring =',"""        let props=[Property::Translate,Property::Scale,Property::Rotate,Property::Opacity];
        let mask=props.iter().enumerate().fold(0,|m,(i,&p)|m|((self.engine.value(node,p).is_some() as u32)<<i));
        let mut slot=crate::ffi::and_seed(0,mask).unwrap();
        while slot<4 {
            let value=crate::ffi::and_seed_value(slot).unwrap();
            let _=self.observe(node,props[slot as usize],Value::new(value,0.0),now);
            slot=crate::ffi::and_seed(slot+1,mask).unwrap();
        }
""")
    save('gestures.rs',s+'\n'+code('pending.rs'))
    s=read('jni.rs')
    s=chunk(s,'    commits\n        .checked_mul','\n}\n\n/// Export the Android', '''    let n=crate::ffi::and_commits(commits as u64).unwrap();
    if n<0 { Err("gesture commit array exceeds Java array bounds".into()) } else {Ok(n)}''')
    s=s.replace('sessions: Vec<*mut Shell<Presentation>>','sessions: registry::host::Session')
    s=s.replace('sessions: Vec::new()', 'sessions: registry()')
    s=s.replace('pub drain: Option<Drain>', 'drain: registry::host::Session').replace('drain: None','drain: registry()')
    s=s.replace('self.sessions.push(shell);','''if !self.sessions.issue(0,shell as u64).unwrap() {
            drop(unsafe {Box::from_raw(shell)});
            panic!("session allocation failed");
        }''')
    s=s.replace('for shell in self.sessions.drain(..) {','''loop {
            let address=self.sessions.release_next(0).unwrap();
            if address==0 {break}
            let shell=address as *mut Shell<Presentation>;''')
    s=chunk(s,'pub fn control_buffer(', '    let direct = env',code('registry.rs'))
    s=s.replace('unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), address, bytes.len()) };',
                '''let dst=unsafe {std::slice::from_raw_parts_mut(address,usize::try_from(length).unwrap())};
    assert!(owner.write(0,dst).unwrap());''')
    s=s.replace('runnable.is_null() || palette.len(env)? != 24','!$crate::ffi::and_create(!runnable.is_null(),if runnable.is_null(){0}else{palette.len(env)? as u64}).unwrap()')
    s=s.replace('match scroller_axes {','match $crate::ffi::and_axes(scroller_axes).unwrap() {').replace('match phase {','match $crate::ffi::and_phase(phase).unwrap() {')
    s=chunk(s,'    let mut code: jint = 0;', '\n}\n\nimpl Application', '''    let mut code=0;
    for ev in events {
        let tag=match ev {
            GestureProgramEvent::Lifecycle{kind:GestureEventKind::Began,..}=>1,
            GestureProgramEvent::Lifecycle{kind:GestureEventKind::Changed,..}|GestureProgramEvent::Present{..}=>2,
            GestureProgramEvent::Lifecycle{kind:GestureEventKind::Ended,..}=>3,
            GestureProgramEvent::Lifecycle{kind:GestureEventKind::Cancelled,..}=>4,
            _=>0
        };
        code=crate::ffi::and_lifecycle(code,tag).unwrap();
    }
    code as jint''')
    s=chunk(s,'                if state.drain.is_none()', '            });',"                state.drain_buffer(env)\n")
    s=s.replace('out6.len(env)?.min(vals.len())','$crate::ffi::and_output(out6.len(env)? as u64,false).unwrap() as usize')
    s=s.replace('out2.len(env)? >= 2','$crate::ffi::and_output(out2.len(env)? as u64,true).unwrap()==2')
    s=s.replace('if input.len(env)? > 5','if !$crate::ffi::and_jni_input(input.len(env)? as u64).unwrap()')
    s=s.replace('match prop_code {','match $crate::ffi::and_property(prop_code).unwrap() {')
    s=chunk(s,'            for (i, c) in commits.into_iter().enumerate()', '            Ok(arr.into_raw())',code('commit.rs'))
    save('jni.rs',s+'''
#[cfg(feature="gestures")]
pub fn commit_decimal(value:u64)->String{
    let mut digits=[0;20];
    let n=crate::ffi::and_decimal(value,&mut digits).unwrap();
    String::from_utf8(digits[..n as usize].to_vec()).unwrap()
}
''')
    s=read('jni/delivery_entries.rs').replace('sessions: Vec::new()', 'sessions: super::registry()')
    s=s.replace('u64::try_from(val).map_err(|_|','crate::ffi::and_signed(val,false).unwrap().then_some(val as u64).ok_or_else(||')
    s=s.replace('u64::try_from(val)\n        .ok()\n        .filter(|&secs| secs > 0)','crate::ffi::and_signed(val,true).unwrap().then_some(val as u64)')
    s=s.replace('exact_delivery::host::HostSession::active_release_json(next).into_bytes()',"""{
        let (staged,seq,digest)=match next {
            exact_delivery::ActiveRelease::Embedded=>(false,0,[0;32]),
            exact_delivery::ActiveRelease::Staged(id)=>(true,id.sequence,id.manifest_sha256),
        };
        let mut bytes=vec![0;192];
        let n=crate::ffi::and_release(staged,seq,&digest,&mut bytes).unwrap() as usize;
        assert!(n<=bytes.len());
        bytes.truncate(n);
        bytes
    }""")
    save('jni/delivery_entries.rs',s)
    s=read('handles.rs')
    s=s.replace('tag.kind == kind && tag.owner == thread::current().id()', 'crate::ffi::and_handle(true,tag.kind as u32,kind as u32,false,tag.owner==thread::current().id()).unwrap()')
    s=s.replace('tag.kind == kind =>','crate::ffi::and_handle(true,tag.kind as u32,kind as u32,true,false).unwrap() =>')
    s=chunk(s,'        RefMut::filter_map','\n}\n\n/// A handle', '''        let slot=self.borrow(false)?;
        Ok(RefMut::map(slot,|s|s.as_deref_mut().unwrap()))
    }
    pub fn close(&self) -> Result<(),String> {
        let state=self.borrow(true)?.take();
        drop(state);
        Ok(())
    }
    fn borrow(&self,close:bool)->Result<RefMut<'_,Option<Box<T>>>,String>{
        let slot=self.slot.try_borrow_mut();
        match crate::ffi::and_borrow(slot.is_ok(),slot.as_ref().is_ok_and(|s|s.is_some()),close).unwrap(){
            1=>Err("finish the active call before reusing its handle".into()),
            2=>Err("create a new handle; this handle is closed".into()),
            _=>Ok(slot.unwrap())
        }
    }''')
    s=chunk(s,'        self.slot\n            .read()', '\n    }\n\n    /// Runs', '''        let slot=self.slot.read().unwrap_or_else(std::sync::PoisonError::into_inner);
        match crate::ffi::and_borrow(true,slot.is_some(),false).unwrap(){
            0=>Ok(slot.as_ref().unwrap().clone()),
            _=>Err("create a new handle; this handle is closed".into())
        }''')
    s=s.replace('slot.as_deref().map(call)','(crate::ffi::and_borrow(true,slot.is_some(),false).unwrap()==0).then(||call(slot.as_deref().unwrap()))')
    s=chunk(s,'        let state = self\n            .slot','\n    }\n}', '''        let mut slot=self.slot.write().unwrap_or_else(std::sync::PoisonError::into_inner);
        if crate::ffi::and_borrow(true,slot.is_some(),true).unwrap()!=3 {
            return Err("create a new handle; this handle is closed".into())
        }
        let state=slot.take();
        drop(slot);
        drop(state);
        Ok(())''')
    save('handles.rs',s)
    s=read('delivery.rs').replace('decode_hex, ActiveRelease','ActiveRelease')
    s=chunk(s,'                let mut session = match init()', '            })\n            .map_err',"""                let mut session=init();
                let mut received=None;
                let mut ok=session.is_ok();
                let mut done=0;
                loop {
                    done=crate::ffi::and_worker(done,ok).unwrap();
                    match done {
                        1=>drop(ready_tx.send(Ok(session.as_ref().ok().unwrap().crash_marker_slot()))),
                        2=>{drop(ready_tx.send(Err(session.err().unwrap())));return;}
                        3=>{received=rx.recv().ok();ok=received.is_some();}
                        4=>ok=serve(session.as_mut().ok().unwrap(),received.take().unwrap()),
                        _=>return,
                    }
                }
""")
    s=chunk(s,'        self.tx\n            .send(build(tx))','\n    }\n\n    pub fn worker_thread_id','''        let sent=self.tx.send(build(tx));
        if crate::ffi::and_completion(1,sent.is_ok()).unwrap()==3 {
            return Err("Android delivery worker is closed".into())
        }
        let reply=rx.recv();
        if crate::ffi::and_completion(2,reply.is_ok()).unwrap()==4 {
            return Err("Android delivery worker dropped reply".into())
        }
        Ok(reply.unwrap())''')
    s=chunk(s,'            let opened = names','            drop(reply.send(opened))','''            let mut values=Vec::new();
            let mut failure=None;
            let opened=loop {
                let step=crate::ffi::and_assets(names.len().try_into().unwrap(),values.len().try_into().unwrap(),failure.is_some()).unwrap();
                match step>>32 {
                    1=>break Ok(values),
                    2=>break Err(failure.take().unwrap()),
                    _=>match session.open_asset(&names[step as usize]){
                        Ok(bytes)=>values.push(bytes),
                        Err(e)=>failure=Some(text(e)),
                    }
                }
            };
''')
    s=s.replace('let ibc_bytes = assets.pop().ok_or("missing ibc asset")?;\n        let plan_bytes = assets.pop().ok_or("missing plan asset")?;', '''match crate::ffi::and_pair(assets.len().try_into().unwrap()).unwrap() {
            1=>return Err("missing ibc asset".into()),
            2=>return Err("missing plan asset".into()),
            _=>{}
        }
        let ibc_bytes=assets.pop().unwrap();
        let plan_bytes=assets.pop().unwrap();''')
    for both in [True,False]:
        blob='&digest_hex.as_bytes()[..digest_hex.len().min(65)]' if both else '&[]'
        s=chunk(s,'        let manifest_sha256 = decode_hex','        let id = ReleaseId',f'''        let mut manifest_sha256=[0;32];
        let mut digest=[0;32];
        match crate::ffi::and_digest(&manifest_sha256_hex.as_bytes()[..manifest_sha256_hex.len().min(65)],{blob},{str(both).lower()},&mut manifest_sha256,&mut digest).unwrap() {{
            1=>return Err("invalid manifest_sha256 hex".into()),
            2=>return Err("invalid blob digest hex".into()),
            _=>{{}}
        }}
''')
    s=chunk(s,'    std::time::SystemTime::now()','\n}\n\n/// Runs one command','''    let now=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    let seconds=now.as_ref().map_or(0,|v|v.as_secs());
    crate::ffi::and_clock(now.is_ok(),seconds).unwrap().then_some(seconds)''')
    s=chunk(s,'        let _ = self.tx.send(Command::Shutdown);','    }\n}\n\n/// The device',"""        let mut done=0;
        loop {
            done=crate::ffi::and_shutdown(done,self.worker.is_some()).unwrap();
            match done {
                1=>drop(self.tx.send(Command::Shutdown)),
                2=>drop(self.worker.take().unwrap().join()),
                _=>break,
            }
        }
""")
    for variant,ty in [('OpenAsset','String'),('OpenAssets','Vec<String>'),('ReportUnhealthy','String'),
                       ('StageMetadata','Vec<u8>'),('ApplyUpdate','Vec<u8>')]:
        s=s.replace(variant+'('+ty+',',variant+'(Packet,')
    for var in ['config_json','bootstrap_json','embedded_assets_json','metadata_json','bundle_json']:
        s=s.replace(var+'.to_vec()','Packet::single('+var+')')
    for var in ['name','reason']:
        s=s.replace(var+'.to_string()','Packet::single('+var+'.as_bytes())')
    s=s.replace('names.iter().map(|&n| n.to_string()).collect()', 'Packet::pack(names.iter().map(|s|s.as_bytes()))')
    s=s.replace('Command::OpenAssets(names, reply) =>','Command::OpenAssets(mut names, reply) =>')
    s=s.replace('let step=crate::ffi::and_assets(names.len().try_into().unwrap(),values.len().try_into().unwrap(),failure.is_some()).unwrap();',
                """let field=if failure.is_none(){names.next()}else{None};
                let step=crate::ffi::and_assets(field.is_some() as u32,0,failure.is_some()).unwrap();""")
    s=s.replace('&names[step as usize]','std::str::from_utf8(&field.unwrap()).unwrap()')
    for var in ['config_bytes','bs','ea','bytes']:
        s=s.replace('&'+var+',','&'+var+'.bytes(),')
    s=s.replace('session.open_asset(&name)','session.open_asset(&name.text())')
    s=s.replace('session.report_unhealthy(&reason,','session.report_unhealthy(&reason.text(),')
    save('delivery.rs',s+'\n'+code('packet.rs'))
    for name in ['lib.rs','session.rs','handles.rs','boot.rs','delivery.rs','ibex_carrier.rs']:
        s=read(name)
        s=s.replace('format!("load the app\'s baked plan: {error}")','format!("{}{error}",crate::message(25))')
        s=s.replace('"exact-android-ibex",','&crate::message(23),').replace('"exact-android-ibex")','&crate::message(23))')
        s=s.replace('"exact-android-delivery".into()', 'crate::message(22)').replace('join("exact-delivery")','join(crate::message(24))')
        s=s.replace('ok_or("press a node in the applied revision")','ok_or_else(||crate::message(5))')
        errors=[
            'use the session on its creating thread','acknowledge the recovery whole before pressing a node',
            'send Press with four node bytes or Back without payload','send input kind 0 (Press) or 1 (Back)',
            'press a node in the applied revision','create a new session; this session is closed',
            'supply positive finite viewport, density and font scale','this Android session cannot deliver capability replies',
            'acknowledge the live revision before taking another','use the live revision handle returned by this session\'s drain',
            'acknowledge the live revision and generation returned by drain','use a handle of the requested kind on its creating thread',
            'use a handle of the requested kind','create a new handle; this handle is closed','finish the active call before reusing its handle',
            'invalid manifest_sha256 hex','invalid blob digest hex','missing ibc asset','missing plan asset',
            'Android delivery worker is closed','Android delivery worker dropped reply']
        for i,msg in enumerate(errors,1):
            s=s.replace('"'+msg+'".into()',f'crate::message({i})')
        save(name,s)
