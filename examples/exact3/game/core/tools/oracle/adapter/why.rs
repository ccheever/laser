impl Awake {
    pub fn is_empty(&self) -> bool {
        ffi::gc_awake_is_empty(self.marked.len() as _,self.input.len() as _,
            self.messages.unconfirmed as _,self.messages.untaken as _,
            self.cues.unconfirmed as _,self.cues.untaken as _,
            self.tracks.len() as _,self.arguments as _).unwrap()
    }
}
use crate::tools_k::ffi;
impl Sim {
    pub fn why_awake(&self) -> Awake {
        self.whole();
        let world=&self.world;
        let work=world.store.work();
        let mut flags=[0];
        let since=ffi::gc_tools_since(self.tools.began.0,self.presented().0,
            work.fault(Fault::AwakeBeforePresent),work.fault(Fault::AwakeWalksWorld),&mut flags).unwrap();
        if flags[0]!=0 { self.hash_uncached(); }
        let marked=crate::engine::marks(world,&world.key).activity(crate::Revision(since));
        let (ticks,kinds):(Vec<_>,Vec<_>)=self.input.pending.queued().map(|e|
            (e.at.0,u8::from(matches!(e.kind,InputKind::Arguments(_))))).unzip();
        let confirmed=self.confirmed_through().map_or(0,|t|t.0+1);
        let mail=world.outbox.borrow();
        let messages: Vec<_>=mail.messages.iter().map(|m|m.tick.0).collect();
        let cues: Vec<_>=mail.cues.iter().map(|c|c.key.tick.0).collect();
        let tracks:Vec<_>=self.running().collect();
        let mut at=vec![0;ticks.len()];
        let mut counts=vec![0;ticks.len()];
        let a=ffi::gc_sim_why_awake(marked.len().try_into().unwrap(),tracks.len().try_into().unwrap(),
            self.queued.len().try_into().unwrap(),&ticks,&kinds,&messages,&cues,confirmed,&mut at,&mut counts).unwrap();
        assert_eq!(a.status,0);
        Awake {
            marked:marked.into_iter().take(a.marked as _).collect(),
            input:at.into_iter().zip(counts).take(a.input as _).map(|(t,n)|(Tick(t),n as _)).collect(),
            messages:Waiting{unconfirmed:a.messages_new as _,untaken:a.messages_ready as _},
            cues:Waiting{unconfirmed:a.cues_new as _,untaken:a.cues_ready as _},
            tracks:tracks.into_iter().take(a.tracks as _).map(|(owner,look,ends)|Running{
                owner:owner.clone(),look:world.schema.name(look).unwrap_or("a look in no list"),ends}).collect(),
            arguments:a.arguments as _,
        }
    }
}
