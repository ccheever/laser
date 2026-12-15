use crate::gc::gc_looks_restart_step as step;

fn event_status(op:u32, status:u32) {
    match (op,status) {
        (_,0) => (),
        (1,3) => panic!("two presentations and one pending summary"),
        (2,3) => panic!("a restore cleared the looks"),
        _ => panic!("invalid restart operation"),
    }
}

fn answer(tag: u32, tick: u64) -> Option<Restart> {
    match tag {
        0 => None,
        1 => Some(Restart::Restore(Tick(tick))),
        2 => Some(Restart::AnotherHistory),
        _ => panic!("invalid restart operation"),
    }
}

#[derive(Default,Clone)]
pub(crate) struct Observer(Option<Box<Restarts>>);

impl Observer {
    pub fn event(&mut self, event: Event) {
        let (op, arg) = match event {
            Event::Begin(n) => (0, n),
            Event::Clear(n) => (1, n),
            Event::Restored(t) => (2, t.0),
        };
        let mut unused = [0;16];
        let s = self.0.as_mut().map_or(&mut unused, |o| &mut o.words);
        event_status(op,step(s,op,arg,0,false,false).unwrap());
    }
    pub fn since(&mut self, since: Option<u64>, serial: u64) -> Option<Restart> {
        let s = &mut self.0.get_or_insert_with(Default::default).words;
        let tag = step(s,3,since.unwrap_or(0),serial,since.is_some(),false).unwrap();
        answer(tag,s[15])
    }
}

#[derive(Clone, Default)]
pub(crate) struct Restarts {
    words: [u64;16],
    #[cfg(all(test,debug_assertions))]
    separate: bool,
    #[cfg(all(test,debug_assertions))]
    events: [Option<(u64,Restart)>;3],
}

#[cfg(all(test,debug_assertions))]
impl Restarts {
    fn send(&mut self, op:u32, arg:u64) {
        step(&mut self.words,3,0,0,false,false).unwrap();
        event_status(op,step(&mut self.words,op,arg,0,false,self.separate).unwrap());
        for (slot, row) in self.events.iter_mut().zip(self.words[6..15].chunks_exact(3)) {
            *slot = answer(u32::try_from(row[1]).unwrap(),row[2]).map(|v| (row[0],v));
        }
    }
    fn begin(&mut self, n:u64) { self.send(0,n) }
    fn clear(&mut self, n:u64) { self.send(1,n) }
    fn restored(&mut self, t:Tick) { self.send(2,t.0) }
    fn since(&self, n:Option<u64>) -> Option<Restart> {
        let mut s=self.words;
        let tag=step(&mut s,3,n.unwrap_or(0),0,n.is_some(),false).unwrap();
        answer(tag,s[15])
    }
}
