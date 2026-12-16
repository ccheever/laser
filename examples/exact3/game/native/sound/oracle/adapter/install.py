def replace(t,start,end,new):
    a=t.index(start)
    return t[:a]+new+t[t.index(end,a):]

def module(name):
    p=lib.parent/(name+'.rs')
    return p,p.read_text()

p,r=module('ring')
r=r.replace('n.max(1)','crate::k::ns_capacity(n.try_into().unwrap()).unwrap() as usize')
r=r.replace('at % self.slots.len()','crate::k::ns_slot(at as u64,self.slots.len() as u32).unwrap() as usize')
r=replace(r,'        if sent -','        if reserves {','''        let action=crate::k::ns_send(sent as u64,ring.taken.load(Ordering::Acquire) as u64,ring.slots.len() as u32,
            ring.is(Seed::Waits),ring.is(Seed::FreesClosing),Arc::strong_count(&self.0)==1).unwrap();
        if action==0 {return Err(value)}
        if action==3 {return Ok(())}
        let (reserves,mut during)=(action==2,Some(during));
''')
r=r.replace('if taken == ring.sent.load(Ordering::Acquire)','if !crate::k::ns_recv(taken as u64,ring.sent.load(Ordering::Acquire) as u64).unwrap()')
r=r.replace('ring.spins.fetch_add(1, Ordering::Relaxed) < SPINS','crate::k::ns_spin(ring.spins.fetch_add(1, Ordering::Relaxed)).unwrap()')
p.write_text(r)
p,h=module('handoff')
h=replace(h,'    let mut r = Reader','\n}', '    crate::k::ns_commands(bytes).unwrap()')
h=h.replace('self.suspended.load(Relaxed) && !self.is(Seed::Unsuspended)','crate::k::ns_action(self.suspended.load(Relaxed),self.is(Seed::Unsuspended)).unwrap()')
h=h.replace('out.fill(0.0);','assert!(crate::k::ns_mix(&[],out,self.channels as u32,1,false,false,true).unwrap());')
h=replace(h,'        let lead =','        self.volume.apply','''        let k=crate::k::ns_stride(self.player.counter(Count::Arrived),self.player.counter(Count::Next),self.is(Seed::Backlog)).unwrap() as usize;
''')
h=replace(h,'        let (left, right)','        let refused =','''        assert!(crate::k::ns_mix(&self.player.output,out,self.channels as u32,k as u32,self.is(Seed::Silent),self.is(Seed::Swapped),false).unwrap());
''')
h=h.replace('self.taken.saturating_sub(held)','crate::k::ns_done(self.taken,held).unwrap()')
h=h.replace('EVENTS + event as usize','crate::k::ns_count(2,event as u32).unwrap() as usize')
h=h.replace('self.get(LARGEST)','self.get(crate::k::ns_count(3,0).unwrap() as usize)').replace('self.get(count as usize)','self.get(crate::k::ns_count(0,count as u32).unwrap() as usize)').replace('self.get(CALLBACKS + i)','self.get(crate::k::ns_count(1,i).unwrap() as usize)')
p.write_text(h)
p,d=module('device')
d=d.replace('if generation == tape.generation','if crate::k::ns_accept(tape.generation,generation).unwrap()')
d=replace(d,'        let Tape {','        let channels =','''        let op=crate::k::ns_call(tape.format.is_some(),tape.paused,tape.callback.is_some(),tape.closing.is_some()).unwrap();
        if op==0{return false}
        let Tape {format,callback,closing,asked,keep,kept,buffer,..}=&mut *tape;
        let format=format.unwrap();
        let callback=if op==1{callback.as_mut()}else{closing.as_mut()}.unwrap();
''')
d=replace(d,'            let n = (rendered','\n        }','''            let n=crate::k::ns_keep(before as u64,rendered(callback) as u64,frames as u64,channels as u32).unwrap();
            kept.extend_from_slice(&buffer[..n as usize]);''')
d=replace(d,'        if tape.pausable','        if let Some(callback)', '''        let op=crate::k::ns_record(tape.pausable,on,tape.callback.is_some()).unwrap();
        if op==0{return}
        if op!=3{return tape.paused=op==1}
''')
d=d.replace('use std::collections::VecDeque;',(oracle/'adapter/fifo.rs').read_text())
d=d.replace('opening: VecDeque<(u64, Format, Make)>','opening: Pending<Make>').replace('told: VecDeque<(u64, Told)>','told: Pending<String>')
d=d.replace('tape.opening.push_back((generation, format, make));','tape.opening.push(generation,1,format,Some(make));')
d=d.replace('while let Some((generation, format, make)) = tape.opening.pop_front() {','while let Some((generation,_,format,make))=tape.opening.pop(){let make=make.unwrap();')
d=d.replace('self.told.push_back((generation, told));','''let empty=Format{rate:0,channels:0};
        match told{
            Told::Lost=>self.told.push(generation,1,empty,None),
            Told::Opened(Ok(f))=>self.told.push(generation,2,f,None),
            Told::Opened(Err(e))=>self.told.push(generation,3,empty,Some(e))
        }''')
d=d.replace('self.tape().told.pop_front()', '''let (generation,tag,f,error)=self.tape().told.pop()?;
        Some((generation,match tag{
            1=>Told::Lost,
            2=>Told::Opened(Ok(f)),
            3=>Told::Opened(Err(error.unwrap())),
            _=>unreachable!()
        }))''')
p.write_text(d)
p,t=module('system')
t=replace(t,'            if opening &&','            let _ = thread.join','''            match crate::k::ns_system(opening,cfg!(debug_assertions)&&self.seed==Some(Seed::Joins)).unwrap(){
                0=>return,
                2=>{self.waits.fetch_add(1,SeqCst);}
                _=>{}
            }
''')
t=replace(t,'    let mut stream = None;','\n}\n\n/// The operating system', (oracle/'adapter/serve.rs').read_text())
t=t.replace('!matches!(e.kind(), ErrorKind::Xrun | ErrorKind::RealtimeDenied)','crate::k::ns_platform(matches!(e.kind(),ErrorKind::Xrun),matches!(e.kind(),ErrorKind::RealtimeDenied)).unwrap()')
p.write_text(t)
s=lib.read_text()
s=replace(s,'            if generation != self.generation','\n        }\n        note','''            let kind=match &told{Told::Lost=>1,Told::Opened(Ok(_))=>2,Told::Opened(Err(_))=>3};
            let op=k::ns_told(self.generation,generation,self.is(Seed::Untagged),self.queue.is_some(),
                self.queue.as_ref().and_then(|q|q.rate).is_some(),kind,self.reported,self.is(Seed::PanicOnLoss)).unwrap();
            match (op,told){
                (0,_)=>continue,
                (1,_)=>{self.close();self.retry=0;self.counts.count(Event::Reopened);}
                (2,Told::Opened(Ok(f)))=>{
                    self.queue.as_mut().unwrap().rate=Some(f.rate);
                    self.sound.open(f.rate);
                }
                (3|4,Told::Opened(Err(why)))=>{
                    self.counts.count(Event::Refused);
                    self.reported=true;
                    note=(op==3).then_some(why);
                    self.queue=None;
                    self.retry=RETRY;
                }
                (5,_)=>panic!("the output was lost"),
                _=>unreachable!()
            }''')
s=s.replace('let held = queue.commands.saturating_sub(queue.link.done.load(Relaxed));','let done=queue.link.done.load(Relaxed);').replace('match held + n <= ROOM','match k::ns_hand(queue.commands,done,n).unwrap()')
s=s.replace('if on {\n            self.counts','let op=k::ns_suspend(on,self.queue.is_some()).unwrap();\n        if op&1!=0 {\n            self.counts')
s=s.replace('if self.queue.is_some() {\n            self.output.pause','if op&2!=0 {\n            self.output.pause')
lib.write_text(s)
exec((oracle/"adapter/launcher.py").read_text(),globals())
s=lib.read_text()
s=replace(s,'    rate: Option<u32>,','\n}', '')
s=s.replace('    generation: u64,','    state:[u64;7],').replace('            generation: 0,','            state:[0;7],')
s=s.replace('    retry: u64,\n    reported: bool,','').replace('            retry: 0,\n            reported: false,','')
s=s.replace('        self.generation += 1;','').replace('            self.generation,','            self.state[0],')
s=replace(s,'        let (rate, commands, silenced)','\n    }','        self.queue=Some(Queue{handed,back,link});')
s=replace(s,'            let op=k::ns_told','            match (op,told)', '''            let rate=match &told{Told::Opened(Ok(f))=>f.rate,_=>0};
            let untagged=self.is(Seed::Untagged);
            let panic_loss=self.is(Seed::PanicOnLoss);
            let op=k::ns_complete(&mut self.state,generation,kind,rate,untagged,panic_loss).unwrap();
''')
s=s.replace('self.retry=0;','').replace('self.reported=true;','').replace('self.retry=RETRY;','').replace('self.queue.as_mut().unwrap().rate=Some(f.rate);','')
s=replace(s,'        let Some(queue @ Queue','        while queue.back','''        if self.state[3]!=2 {return}
        let queue=self.queue.as_mut().unwrap();
''')
s=s.replace('k::ns_hand(queue.commands,done,n)','k::ns_offer(&self.state,done,n)')
s=replace(s,'        if sent {','\n    }','''        match k::ns_sent(&mut self.state,n,sent,gap).unwrap(){
            1=>{self.counts.handed(n);self.play_out();}
            2=>{self.counts.count(Event::Full);self.sound.open(self.state[4] as u32);}
            3=>self.counts.count(Event::Full),
            _=>unreachable!()
        }''')
s=s.replace('let why = queue.link.refused.get().filter(|_| !queue.silenced)?;','let why=queue.link.refused.get()?;').replace('queue.silenced = true;','if !k::ns_silenced(&mut self.state).unwrap(){return None}')
s=s.replace('let rate = self.queue.as_ref()?.rate?;','if self.state[3]!=2{return None}let rate=self.state[4] as u32;')
s=s.replace('Some(format!("sound {digest:016x} {frames} frames at {rate} Hz"))','''let mut b=[0;80];
        let n=k::ns_finish(digest,frames,rate,&mut b).unwrap();
        Some(String::from_utf8(b[..n as usize].to_vec()).unwrap())''')
lib.write_text(s)
s=replace(s,'        self.hz = sim.world().hz();','\n    }',(oracle/'adapter/take.rs').read_text())
s=replace(s,'    "the window found no sound output','\n}', '''    notice(true,"")
}

fn notice(absent:bool,reason:&str)->String{
    let mut dst=vec![0;reason.len()+128];
    let len=k::ns_notice(absent,reason.as_bytes(),&mut dst).unwrap();
    dst.truncate(len as usize);
    String::from_utf8(dst).unwrap()''')
s=s.replace('Some(format!("the window\'s sound fell silent: {why}"))','Some(notice(false,&why.to_string()))')
lib.write_text(s)
p,t=module('system')
t=replace(t,'const FIX:', '\n\nimpl<P:',(oracle/'adapter/platform.rs').read_text())
for stage,expr in enumerate(re.findall(r'format!\("[^"]*?\{FIX\}"\)',t),1):
    detail={1:'""',3:'&other.to_string()'}.get(stage,'&e.to_string()')
    t=t.replace(expr,f'platform_message({stage},{detail})')
assert stage==5
t=t.replace('match config.sample_format() {','''{
            let other=config.sample_format();
            match crate::k::ns_builder(matches!(other,SampleFormat::F32),matches!(other,SampleFormat::I16)).unwrap(){''')
t=t.replace('SampleFormat::F32 => build','1 => build').replace('SampleFormat::I16 => build','2 => build')
t=t.replace('other => return Err(platform_message(3,&other.to_string())),','_ => return Err(platform_message(3,&other.to_string())),\n            }')
p.write_text(t)
