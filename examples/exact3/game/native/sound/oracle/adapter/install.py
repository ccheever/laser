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
p.write_text(d)
p,t=module('system')
t=replace(t,'            if opening &&','            let _ = thread.join','''            match crate::k::ns_system(opening,cfg!(debug_assertions)&&self.seed==Some(Seed::Joins)).unwrap(){
                0=>return,
                2=>{self.waits.fetch_add(1,SeqCst);}
                _=>{}
            }
''')
t=t.replace('current.load(SeqCst) != generation','!crate::k::ns_started(current.load(SeqCst),generation,true).unwrap()')
t=t.replace('if let (Some((generation, Err(_))), false) = (paused, kept) {','if let Some((generation,_))=paused.filter(|(_,result)|crate::k::ns_pause_error(result.is_err(),kept).unwrap()) {')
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
s=s.replace('self.queue.is_none() && self.retry == 0 && !suspended','k::ns_open(self.queue.is_some(),self.retry,suspended).unwrap()')
s=s.replace('self.retry.saturating_sub(1)','k::ns_retry(self.retry).unwrap()')
s=s.replace('sim.tick().0 + late','k::ns_end(sim.tick().0,late!=0).unwrap()')
s=s.replace('if on {\n            self.counts','let op=k::ns_suspend(on,self.queue.is_some()).unwrap();\n        if op&1!=0 {\n            self.counts')
s=s.replace('if self.queue.is_some() {\n            self.output.pause','if op&2!=0 {\n            self.output.pause')
lib.write_text(s)
exec((oracle/"adapter/launcher.py").read_text(),globals())
