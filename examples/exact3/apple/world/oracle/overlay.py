"""Replace implementation bodies only in the disposable adapter workspace."""
from pathlib import Path
import re

def region(s,a,b,new):
    start=s.index(a)
    stop=s.index(b,start+len(a))
    return s[:start]+new+s[stop:]

def body(s,name,new,prefix=''):
    start=s.index('fn '+name+'(',s.index(prefix))
    br=s.index('{',start)
    indentation=re.search(r'(?m)^( *)[^\n]*$',s[s.rfind('\n',0,start)+1:start])[1]
    stop=s.index('\n'+indentation+'}',br)
    return s[:br+1]+'\n'+new+s[stop:]

def change(s,a,b,count=1):
    assert s.count(a)==count,(a,s.count(a))
    return s.replace(a,b)

def session(s):
    s=body(s,'sanitize_safe_area','    safe.map(|v| k::aw_safe(v).unwrap())')
    s=body(s,'view_facts_with_safe','''    let v = k::aw_view(pixels[0], pixels[1], scale, safe[0], safe[1], safe[2], safe[3]).unwrap();
    ViewFacts { points:[v.x,v.y], scale:v.scale, safe:[v.top,v.right,v.bottom,v.left] }''')
    s=change(s,'surface_name.trim().is_empty()', '!k::aw_open(surface_name.as_bytes()).unwrap()')
    s=body(s,'wants_gamepad','''        k::aw_wants(self.ready(), self.status.wants_gamepad.load(Ordering::SeqCst), self.ended()).unwrap()''')
    s=change(s,'button <= 16','k::aw_button(button).unwrap()')
    s=change(s,'axis <= 5\n            && value.is_finite()','k::aw_axis(axis, value).unwrap()')
    s=change(s,'json.len() <= out_cap && json.len() <= MAX_RECORD_BYTES','k::aw_fits(json.len() as u64, out_cap as u64).unwrap()')
    s=change(s,'text.len() > MAX_RECORD_BYTES','!k::aw_fits(text.len() as u64, u64::MAX).unwrap()')
    s=change(s,'PAUSE_HIDDEN, !visible','PAUSE_HIDDEN, k::aw_pause(true,visible).unwrap()')
    s=change(s,'PAUSE_INTERRUPTED, suspended','PAUSE_INTERRUPTED, k::aw_pause(false,suspended).unwrap()')
    return s

def ffi(s):
    table=re.search(r'AW_NAMES: Slice\[u8\]=b"([^"]+)"',Path('ffi.lsrk').read_text())[1]
    s=body(s,'hid_usage_to_w3c_code','''    static NAMES: &str = "TABLE";
    let span = crate::k::aw_hid(usage).unwrap();
    (span.end != 0).then(|| &NAMES[span.start as usize..span.end as usize])'''.replace('TABLE',table))
    s=change(s,'match code {','match crate::k::aw_pressure(code).unwrap() {')
    s=body(s,'layer_facts','''    let v=crate::k::aw_view(width_px,height_px,scale,0.,0.,0.,0.).unwrap();
    let pix=crate::k::aw_layer(&v).unwrap();
    (pix.width!=0).then_some(([pix.width,pix.height],ViewFacts {points:[v.x,v.y],scale:v.scale,safe:[0.;4]}))''')
    s=change(s,'let text = std::str::from_utf8(bytes).ok()?;', '''if !crate::k::aw_valid(bytes).unwrap() {return None;}
    let text = std::str::from_utf8(bytes).expect("K validated UTF-8");''')
    s=s.replace('let phase = match phase {','let phase = match crate::k::aw_phase(phase).unwrap() {',1)
    for q in ('anchors','haptics'):
        s=change(s,q+'.len().min(out_cap)',f'crate::k::aw_drain({q}.len() as u64,out_cap as u64).unwrap() as usize')
    s=region(s,'    let mut len = why.0.len().min(out_cap);','    // SAFETY:', '''    let len = crate::k::aw_prefix(why.0.as_bytes(),out_cap as u64).unwrap() as usize;
''')
    s=region(s,'    if left.is_null()','    // SAFETY: Caller guarantees `left`','''    if !crate::k::aw_planar(left as u64, right as u64, frames).unwrap() {return 0;}
    let n = frames as usize;
''')
    return s

def apply(src):
    for file,patch in [('lib',lambda s:controls(launch(session(s)))),('ffi',lambda s:guards(ffi(s))),('host',lambda s:body(host(s),'envelope',Path('oracle/adapter/envelope.inc').read_text())),('rendered',rendered),('hosted',lambda s:scene(hosted(s)))]:
        path=src/(file+'.rs')
        path.write_text(patch(path.read_text()))

def rendered(s):
    s=change(s,'view_points: [f64; 2],','viewport: crate::k::AwViewport,')
    s=change(s,'view_points: [0.0, 0.0],','viewport: Default::default(),')
    s=change(s,'self.view_points = [f64::from(facts.points[0]), f64::from(facts.points[1])];',
             'self.viewport=crate::k::aw_viewport(facts.points[0],facts.points[1]).unwrap();')
    s=change(s,'    pending_record_error: Option<Refusal>,\n    record_seq: u64,','    publication: crate::k::AwPublication,')
    s=change(s,'                pending_record_error: None,\n                record_seq: 0,','                publication: Default::default(),')
    s=region(s,'            if inner\n','            let mut rendered =', '''            let bound=inner.session().device_bindings().is_some_and(|b| b.wants_gamepad(Player(0)));
            let flags=crate::k::aw_rendered(bound,false).unwrap();
            if flags&1!=0 { sides.status.wants_gamepad.store(true, Ordering::SeqCst); }
            let audio=inner.audio_output();
            let flags=crate::k::aw_rendered(false,audio.is_some()).unwrap();
            if flags&2!=0 { *sides.audio.lock().unwrap_or_else(|e| e.into_inner())=audio; }
            if flags&4!=0 { (sides.wake)(); }
''')
    s=body(s,'refresh_surface',Path('oracle/adapter/refresh.inc').read_text())
    s=body(s,'record','''        match crate::k::aw_record(&mut self.publication,self.surface.is_some()).unwrap() {
            0=>Ok(RecordAnswer::default()),
            1=>{
                out.clear();
                out.push_str(&self.pending_record.take().unwrap());
                Ok(RecordAnswer {sequence:Some(self.publication.sequence),refused:Vec::new()})
            }
            2=>Err(aw_refusal(2,self.publication.size)),
            3=>self.inner.record(out),
            _=>unreachable!(),
        }''')
    s=change(s,'let mapped = match event {','''let (kind,index)=match &event {
                    AppleDeviceEvent::Pointer{..}=>(1,0),
                    #[cfg(exact_game_two_contacts)]
                    AppleDeviceEvent::Contact{..}=>(2,0),
                    AppleDeviceEvent::PadLeft{..}=>(3,0),
                    AppleDeviceEvent::Action{..}=>(4,0),
                    AppleDeviceEvent::PadButton{button,..}=>(5,*button),
                    AppleDeviceEvent::PadAxis{axis,..}=>(6,*axis),
                    AppleDeviceEvent::Step(_)=>(0,0),
                };
                let route=crate::k::aw_map_device(kind,index).unwrap();
                if matches!(route,7|8) { return Err(aw_refusal(route,0)); }
                if route==0 { return Ok(()); }
                assert_eq!(route,kind);
                let mapped = match event {''')
    s=change(s,'AppleDeviceEvent::Step(_) => return Ok(()),','AppleDeviceEvent::Step(_) => unreachable!(),')
    for ty,key in [('Button','button'),('Axis','axis')]:
        s=region(s,'let '+key+' = Gamepad'+ty+'::ALL',';\n',f'let {key} = &Gamepad{ty}::ALL[usize::from({key})]')
    return s+Path('oracle/adapter/anchors.inc').read_text()

def host(s):
    s=change(s,'use std::collections::VecDeque;','')
    s=change(s,'untaken: Mutex<VecDeque<Refusal>>,','untaken: Mutex<(crate::k::AwFifo,[Option<Refusal>;8])>,')
    s=region(s,'        if untaken.len()','        drop(untaken);',"""        let n=crate::k::aw_fifo(&mut untaken.0,true).unwrap();
        if n!=0 {untaken.1[n as usize-1]=Some(why.clone());}
""")
    s=body(s,'take_refusal',"""        let mut q=lock(&self.untaken);
        let n=crate::k::aw_fifo(&mut q.0,false).unwrap();
        if n==0 {None} else {q.1[n as usize-1].take()}""")
    s=body(s,'output','''        let (tag, skipped) = match &value {
            Output::RecordReady => (1,false),
            Output::Reading(Reading::Picture { outcome, .. }) =>
                (2,matches!(outcome,Presentation::PresentSkipped)),
            Output::Refused(_) => (3,false),
            _ => (0,false),
        };
        let cmd=crate::k::aw_output(tag,skipped).unwrap();
        if cmd.picture { self.pictures.fetch_add(1,Ordering::Relaxed); }
        if cmd.frame { self.frames.fetch_add(1,Ordering::Relaxed); }
        if cmd.refuse {
            let Output::Refused(why)=value else {unreachable!()};
            self.refuse(why);
        }
        if cmd.wake {wake();}''')
    s=change(s,'!pixels.contains(&0)','crate::k::aw_sized(pixels[0],pixels[1]).unwrap()')
    s=body(s,'wait','''            let start=self.now();
            loop {
                let interrupted=wake.interrupted();
                let w=crate::k::aw_wait(start,if interrupted {start} else {self.now()},self.pace.minimum,bound_ns,
                    deadline.unwrap_or_default(),deadline.is_some(),self.pace.asking,interrupted).unwrap();
                match w.action {
                    0=>std::thread::park(),
                    1=>return Ok(Wait::Wake),
                    2=>return Ok(Wait::Deadline),
                    3=>return Ok(Wait::Update {target:w.target,period:w.period,kind:TargetKind::Forecast,binding:()}),
                    4=>return Ok(Wait::Rest),
                    5=>std::thread::park_timeout(Duration::from_nanos(w.delay)),
                    _=>unreachable!(),
                }
            }''')
    from host_driver import apply_host
    return apply_host(s,body,change,region)

def hosted(s):
    s=region(s,"fn take_section<'a>",'impl Envelope {','')
    s=body(s,'write','''        let mut meta=[0;30];
        let n=crate::k::aw_metadata(sim.len() as u64,queue.len() as u64,
            absent_since.map_or(0,|t|t.0),away,origin_byte(origin),&mut meta).unwrap();
        assert_eq!(n,30);
        let mut bytes=Vec::with_capacity(30+sim.len()+queue.len());
        for part in [&meta[..9],sim,&meta[9..13],queue,&meta[13..]] {
            bytes.extend_from_slice(part);
        }
        bytes''')
    s=region(s,'        let rest = bytes\n','        let saved = Sim::identity_of(sim)', '''        let total=bytes.len() as u64;
        let mut w=crate::k::aw_head(&bytes[..bytes.len().min(9)],total).unwrap();
        if w.error==0 {
            let mid=9+w.sim as usize;
            w=crate::k::aw_tail(total,w.sim,&bytes[mid..mid+4],&bytes[bytes.len()-17..]).unwrap();
        }
        match w.error {
            0=>(),
            1=>return Err(refuse("is not this host's".into())),
            2=>return Err(damaged()),
            3=>return Err(refuse(format!("has version {}; this build reads {ENVELOPE_VERSION}",bytes[4]))),
            _=>unreachable!(),
        }
        let sim=&bytes[9..9+w.sim as usize];
        let offset=13+w.sim as usize;
        let queue=&bytes[offset..offset+w.queue as usize];
        let mark=w.mark;
        let origin=[Origin::Device,Origin::Wake,Origin::Tool,Origin::App][w.origin as usize];
''')
    s=change(s,'away: u64::from_le_bytes(*away)','away: w.away')
    s=body(s,'with_origin','''    let mut b=vec![0;record.len()+20];
    let n=crate::k::aw_origin(record.as_bytes(),origin_byte(origin),&mut b).unwrap();
    b.truncate(n as usize);
    String::from_utf8(b).unwrap()''')
    s=region(s,'            let trimmed = json.trim();','                self.last_record = Some(json);',"""            if crate::k::aw_fits(json.len() as u64,u64::MAX).unwrap() && crate::k::aw_object(json.as_bytes()).unwrap() {
""")
    s=change(s,'if changed || self.origin != self.published_origin {','if crate::k::aw_republish(changed,self.last_record.is_some(),origin_byte(self.origin),origin_byte(self.published_origin)).unwrap() {')
    s=change(s,'record.len() <= MAX_RECORD_BYTES','crate::k::aw_fits(record.len() as u64,u64::MAX).unwrap()')
    s=body(s,'owes_tick','''        crate::k::aw_owes(!self.queue.is_empty(),self.sim.input_waits(),self.pending_steps,self.away).unwrap()''')
    s=body(s,'ticks_due','''        #[cfg(test)]
        let single=self.seed==tests::Seed::OneTick;
        #[cfg(not(test))]
        let single=false;
        let t=crate::k::aw_ticks(self.initial_done,self.last_tick.is_some(),self.owes_tick(),
            self.pending_steps,self.last_tick.map_or(0,|t|t.0),target.0,self.sim_hz.get(),single).unwrap();
        self.last_tick=t.sampled.then_some(HostTime(t.mark));
        self.pending_steps=t.remain;
        (t.count as u8,HostTime(t.began))''')
    s=body(s,'pointer','''        Pointer {
            position:at.map(|x| crate::k::aw_position(x).unwrap() as i32),
            view_size:self.view_points.map(|x| crate::k::aw_extent(x).unwrap()),
            view:0,phase,ray:None
        }''')
    s=change(s,'extra_steps.saturating_add(n.saturating_sub(1))','crate::k::aw_extra(extra_steps,*n).unwrap()')
    s=body(s,'mark_absence','''        #[cfg(test)]
        let forget=self.seed==tests::Seed::ForgetAbsence;
        #[cfg(not(test))]
        let forget=false;
        let old=crate::k::AwAbsence {visible:self.visible, active:self.active,
            marked:self.absent_since.is_some(), since:self.absent_since.map_or(0, |w|w.0), away:self.away,reset:false};
        let told=self.visible && self.active && self.surface.absence_topic().is_some();
        let next=crate::k::aw_absence(&old,0,at.0,told,forget).unwrap();
        self.away=next.away;
        self.absent_since=next.marked.then_some(WallTime(next.since));
        if next.reset {self.last_tick=None;}''')
    s=region(s,'                cue.intensity = if','                queue.push(cue);','''                cue.intensity=crate::k::aw_level(cue.intensity).unwrap();
                cue.sharpness=crate::k::aw_level(cue.sharpness).unwrap();
''')
    s=region(s,'        if next_anchors.len() > MAX_ANCHORS','        if next_anchors != self.last_anchors','''        next_anchors.truncate(crate::k::aw_anchors(next_anchors.len() as u64).unwrap() as usize);
''')
    s=change(s,'queue.len() >= MAX_PENDING_HAPTICS','crate::k::aw_cues(queue.len() as u64,1).unwrap()==0')
    s=body(s,'pressure','''        self.max_hz=NonZeroU32::new(crate::k::aw_hz(memory as u32,thermal as u32).unwrap()).unwrap();''')
    return s

def scene(s):
    s=change(s,"self.held.retain(|held| held != name);","self.held.retain(|held| crate::k::aw_keep_key(held.as_bytes(),name.as_bytes()).unwrap());")
    s=change(s,"match kept.map(|bytes| Envelope::read::<G>(bytes, identity, any_identity)) {","""let result=kept.map(|bytes| Envelope::read::<G>(bytes, identity, any_identity));
        match crate::k::aw_restore(result.is_some(),matches!(result,Some(Ok(_)))).unwrap() {""")
    s=change(s,"None => Ok(Made::Ready {","0 => Ok(Made::Ready {")
    s=change(s,"Some(Ok(saved)) => {","""1 => {
                let Some(Ok(saved))=result else {unreachable!()};""")
    s=change(s,"Some(Err(why)) => Ok(Made::SetAside {","""2 => Ok(Made::SetAside {""")
    s=change(s,"""                why,
            }),
        }
    }

    fn assemble""","""                why: result.unwrap().err().unwrap(),
            }),
            _=>unreachable!(),
        }
    }

    fn assemble""")
    s=region(s,'    generation: u32,\n    pixels:','    /// The surface','''    scene: crate::k::AwScene,
    view_points: [f64; 2],
''')
    s=region(s,'            generation: 1,\n','            last_record:','''            scene: crate::k::aw_scene().unwrap(),
            view_points: [390.0,844.0],
''')
    for field in ['active','visible','initial_done','dirty']:
        s=re.sub(r'(?m)^ +'+field+r': (?:bool|true|false),\n','',s,count=2)
    s=body(s,'shaders','''        self.format=format;
        crate::k::aw_state(&mut self.scene,11,0,0,generation).unwrap();
        Ok(())''')
    s=body(s,'view','''        let pixels=facts.pixels()?;
        self.view_points=facts.points.map(f64::from);
        crate::k::aw_state(&mut self.scene,10,pixels[0],pixels[1],0).unwrap();
        Ok(pixels)''')
    s=body(s,'admit','''        match input {
            Input::Device{at,event} if crate::k::aw_admit(&self.scene,true).unwrap()=>self.queue.admit_released(at,event),
            other=>self.queue.admit(other),
        }''')
    s=body(s,'state','''        let (tag,x,y)=match event {
            Event::Hide=>(1,0,0), Event::Show=>(2,0,0),
            Event::Interrupt=>(3,0,0), Event::Restore=>(4,0,0),
            Event::Lose=>(5,0,0), Event::Recover=>(6,0,0),
            Event::Detach=>(7,0,0),
            Event::Attach(size,_)=>(8,size.width,size.height),
            Event::Resize(size,_)=>(9,size.width,size.height),
            Event::Rest | Event::Wake | Event::Capture=>(0,0,0),
        };
        let effects=crate::k::aw_state(&mut self.scene,tag,x,y,0).unwrap();
        if effects&1!=0 {self.queue.release_devices(|_|true);self.release_held();}
        if effects&2!=0 {self.mark_absence(at);}
        Ok(())''')
    s=region(s,'        let drew = !self.initial_done','        let next = if self.owes_tick()', '''        let plan=crate::k::aw_draw(&mut self.scene,u32::from(k)).unwrap();
        let picture=if plan.render {self.encode_render_pass(out,plan)} else {None};
        if plan.publish {self.publish_side_channels();}
''')
    s=region(s,'    fn encode_render_pass(', '            out.commands.push(Command::CreateTexture(','''    fn encode_render_pass(&self,out:&mut Frame,plan:crate::k::AwDraw)->Option<Handle<Texture>> {
        let scene=self.scene;
        if plan.retire!=0 {
            for kind in [Kind::TextureView,Kind::Texture] {
                out.commands.push(Command::Destroy(kind,Handle::new(plan.retire,scene.generation)));
            }
        }
        let tex=Handle::new(scene.serial,scene.generation);
        let view=Handle::new(scene.serial,scene.generation);
        if plan.create {
''')
    s=region(s,'            self.tex = Some((tex, view));','        let clear =', '        }\n')
    s=change(s,'self.pixels[0]','scene.width')
    s=change(s,'self.pixels[1]','scene.height')
    s=change(s,'self.dirty = true;','crate::k::aw_state(&mut self.scene,12,0,0,0).unwrap();')
    for field in ['active','visible','dirty','initial_done']:
        s=s.replace('self.'+field,'self.scene.'+('initial' if field=='initial_done' else field))
    s=change(s,'std::mem::take(&mut self.away) / 1_000_000','crate::k::aw_absent_ms(std::mem::take(&mut self.away)).unwrap()')
    s=change(s,'!self.focused && !matches!(event, AppleDeviceEvent::Step(_))','!crate::k::aw_accept_input(self.focused,matches!(event, AppleDeviceEvent::Step(_)),false,false).unwrap()')
    s=change(s,'if *released && pressing {','if !crate::k::aw_accept_input(true,false,*released,pressing).unwrap() {')
    s=change(s,'if *released && *down {','if !crate::k::aw_accept_input(true,false,*released,*down).unwrap() {')
    s=region(s,'                        if !pressing {','                        let pointer =','''                        self.contact=crate::k::aw_contact_stays(*phase==PointerPhase::Down,pressing,self.contact.is_some()).unwrap().then_some(*at);
''')
    s=region(s,'                    let (origin, body) = Origin::read(text);','                    let message = Inbound', '''                    let projection=crate::k::aw_post(text.as_bytes(),origin_byte(self.origin) as u32).unwrap();
                    self.origin=[Origin::Device,Origin::Wake,Origin::Tool,Origin::App][projection.rank as usize];
                    let body=&text[projection.body as usize..];
''')
    s=change(s,'self.record_seq.saturating_add(1)','crate::k::aw_advance(self.record_seq).unwrap()')
    from fixture_driver import install
    return install(s,body,change,region)

def launch(s):
    s=change(s,'fn run<D, H, M>(',Path('oracle/adapter/effects.inc').read_text()+'fn run<D, H, M>(')
    s=change(s,'host::CAPABILITIES,','aw_caps(false),')
    s=change(s,'host::OPTIONAL_CAPABILITIES,','aw_caps(true),')
    s=change(s,"""                            let text = why.0.clone();
                            shared.refuse(why);
                            shared.report_terminal_fault(&text);""","""                            aw_terminal(&shared,why);""",2)
    s=change(s,"""                            shared.refuse(Refusal(why.clone()));
                            shared.report_terminal_fault(&why);""","""                            aw_terminal(&shared,Refusal(why));""")
    s=change(s,"""                ending.0.refuse(Refusal(msg.clone()));
                ending.0.report_terminal_fault(&msg);""","""                aw_terminal(&ending.0,Refusal(msg));""")
    s=region(s,'        let edge = match phase {','        self.handle()',"""        let phase_code=match phase {
            PointerPhase::Down=>0, PointerPhase::Move=>1, PointerPhase::Up=>2, PointerPhase::Cancel=>3,
        };
        let edge=match k::aw_edge(phase_code).unwrap() {
            1=>ContactEdge::Begin, 2=>ContactEdge::Sample, 3=>ContactEdge::End, _=>unreachable!()
        };
""")
    s=region(s,'    match Mount::open(', '\n}\n\nfn bind_caps',Path('oracle/adapter/run.inc').read_text())
    s=change(s,'if ticks == 0 {','if !k::aw_step_needed(ticks).unwrap() {')
    s=region(s,'            ending.0.ended.store(marks','\n        };','''            let mut effects=[0;3];
            let n=k::aw_run(5,false,&mut effects).unwrap();
            for &op in &effects[..n as usize] {
                match op {
                    6=>ending.0.ended.store(marks,Ordering::SeqCst),
                    4=>(ending.1)(),
                    _=>unreachable!(),
                }
            }''')
    s=body(s,'shutdown','''        let mut actions=[0;3];
        let n=k::aw_run(7,false,&mut actions).unwrap();
        for &op in &actions[..n as usize] {
            match op {
                10=>self.unmount(),
                8=>if let Some(handle)=self.thread.take(){let _=handle.join();},
                _=>unreachable!(),
            }
        }''')
    s=body(s,'close_detached','''        let mut actions=[0;3];
        let n=k::aw_run(6,false,&mut actions).unwrap();
        let mut then=Some(then);
        for &op in &actions[..n as usize] {
            match op {
                10=>self.unmount(),
                7=>{
                    let mut thread=self.thread.take();
                    let mut callback=then.take();
                    let _=thread::Builder::new().name("exact-world-close".into()).spawn(move || {
                        let mut effects=[0;3];
                        let count=k::aw_run(8,false,&mut effects).unwrap();
                        for &action in &effects[..count as usize] {
                            match action {
                                8=>if let Some(t)=thread.take(){let _=t.join();},
                                9=>callback.take().unwrap()(),
                                _=>unreachable!(),
                            }
                        }
                    });
                }
                _=>unreachable!(),
            }
        }''')
    return s

def guards(s):
    s=change(s,'row.surface == surface_name','crate::k::aw_mount_match(surface_name.as_bytes(),row.surface.as_bytes()).unwrap()')
    s=change(s,'out_buf.is_null() || out_cap == 0','!crate::k::aw_take(!out_buf.is_null(),out_cap as u64).unwrap()',4)
    s=body(s,'exact_world_gamepad_ready',"""    let session=unsafe {handle.as_ref()}.and_then(ExactWorldHandle::live_session);
    let ready=session.is_some_and(|s|s.ready());
    if !crate::k::aw_ready(session.is_some(),!enabled.is_null(),ready).unwrap() {return false;}
    *unsafe {enabled.as_mut()}.unwrap()=session.unwrap().wants_gamepad();
    true""")
    s=change(s,'    use exact_game_core::ContactSlot;','''    if !crate::k::aw_contact(slot,phase,x,y,timestamp_s).unwrap() {return false;}
    use exact_game_core::ContactSlot;''')
    s=change(s,'x.is_finite()\n        && y.is_finite()\n        && timestamp_s.is_finite()\n        && session.contact','session.contact')
    s=change(s,'    if !metal_layer.is_null() {','    if crate::k::aw_window(!metal_layer.is_null(),cfg!(target_vendor="apple"),true).unwrap()!=0 {',2)
    s=change(s,'let Some(main) = objc2::MainThreadMarker::new() else {',"""let marker=objc2::MainThreadMarker::new();
        if crate::k::aw_window(true,true,marker.is_some()).unwrap()==2 {""",2)
    s=change(s,'        // SAFETY: `WorldView.swift` passes','        let main=marker.unwrap();\n        // SAFETY: `WorldView.swift` passes')
    s=change(s,'        if layer.set_pixel_size(pixels, main).is_err() {','        let main=marker.unwrap();\n        if layer.set_pixel_size(pixels, main).is_err() {')
    from ffi_driver import install
    return install(s,change,region)

def controls(s):
    s=body(s,'open',Path('oracle/adapter/kept.inc').read_text(),'impl Kept {')
    s=change(s,'!k::aw_open(surface_name.as_bytes()).unwrap()','!aw_name(&surface_name)')
    s=change(s,'"world surface name must not be empty".into()','aw_session_message(1,0)')
    s=region(s,'                    "this build has no headless host;', '\n                );','                    aw_session_message(2,0),')
    s=region(s,'                let why = payload','                aw_terminal(&ending.0', '                let msg=aw_panicked(payload);\n')
    s=change(s,'format!("exact-world-{surface_name}")','aw_session_message(6,0)+&surface_name')
    s=change(s,'format!("failed to spawn world thread: {e}")','aw_session_message(7,0)+&e.to_string()')
    s=change(s,'"exact-world-close".into()','aw_session_message(8,0)')
    s=region(s,'            return Err(format!(\n                "postMessage exceeds','\n        }','            return Err(aw_session_message(9,text.len() as u64));')
    s=change(s,'if suspended {\n            h.stop','if k::aw_suspend(suspended).unwrap()==1 {\n            h.stop')
    s=change(s,'view_state: Mutex<([u32; 2], f32, [f32; 4])>', 'view_state: Mutex<k::AwView>')
    s=change(s,'stashed_record: Mutex<Option<String>>','stashed_record: Mutex<(k::AwInbox,Option<String>)>')
    s=change(s,'stashed_record: Mutex::new(None)','stashed_record: Mutex::default()')
    s=change(s,'let initial_view_state = (initial_pixels, facts.scale, sanitize_safe_area(facts.safe));',"""let mut initial_view_state=k::AwView::default();
        assert!(k::aw_observe_view(&mut initial_view_state,&aw_facts(facts)).unwrap());""")
    s=body(s,'resize',"""        let facts={
            let mut view=self.view_state.lock().unwrap_or_else(|e|e.into_inner());
            aw_rust(k::aw_resize(&mut view,pixels[0],pixels[1],scale).unwrap())
        };
        self.handle().size(self.window_id,facts).is_ok()""")
    s=body(s,'resize_facts',"""        {
            let mut view=self.view_state.lock().unwrap_or_else(|e|e.into_inner());
            k::aw_observe_view(&mut view,&aw_facts(facts)).unwrap();
        }
        self.handle().size(self.window_id,facts).is_ok()""")
    s=body(s,'set_safe_area',"""        let facts={
            let mut view=self.view_state.lock().unwrap_or_else(|e|e.into_inner());
            aw_rust(k::aw_insets(&mut view,safe[0],safe[1],safe[2],safe[3]).unwrap())
        };
        self.handle().size(self.window_id,facts).is_ok()""")
    s=body(s,'safe_area',"""        let v=self.view_state.lock().unwrap_or_else(|e|e.into_inner());
        [v.top,v.right,v.bottom,v.left]""")
    s=body(s,'take_record','        self.aw_take(None)')
    s=body(s,'take_record_fit','        self.aw_take(Some(out_cap))')
    return s+'\n'+Path('oracle/adapter/controls.inc').read_text()
