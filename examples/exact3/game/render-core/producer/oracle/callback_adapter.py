"""Eliminate stored optional function pointers and the host deadline vector."""
from pathlib import Path

def install(src):
    def change(file,old,new):
        p=src/(file+'.rs')
        s=p.read_text()
        assert s.count(old)==1,(file,old)
        p.write_text(s.replace(old,new))

    change("producer", "pub(crate) type Deadline = fn(&dyn Producer, ViewId) -> Option<exact_game_core::Tick>;", "")
    change("producer", "    pub deadline: Option<Deadline>,", "    pub calls: crate::rc_native::RcProducerCalls,")
    change("producer", "    pub pending: Option<crate::arrival::Pending>,\n", "")
    change("producer/registrar", "self.registered.deadline = Some(|producer, view| producer.until(view));",
           "assert!(crate::rc_native::rc_hook_install(&mut self.registered.calls,0).unwrap());")
    change("arrival",'''pub(crate) type Pending =
    fn(&mut dyn crate::Producer, exact_game_core::Tick, &mut crate::Records<'_>);''','')
    change("arrival","self.registered.pending = Some(sync_pending);",
           "assert!(crate::rc_native::rc_hook_install(&mut self.registered.calls,1).unwrap());")
    change("arrival","fn sync_pending(","fn sync_pending(previous: exact_game_core::Tick,")
    change("arrival","previous_tick: Some(tick),","previous_tick: Some(previous),")
    change("arrival",'''let pending = slot
                    .registered
                    .pending
                    .expect("register pending pictures before waiting");
                pending(slot.producer.as_mut(), renderer.tick, &mut records);''','''let mut prev=[0u64;1];
                assert!(crate::rc_native::rc_hook_pending(slot.registered.calls, renderer.tick.0,
                    &mut prev).unwrap(), "register pending pictures before waiting");
                sync_pending(exact_game_core::Tick(prev[0]),slot.producer.as_mut(), renderer.tick, &mut records);''')
    change("renderer","pub(crate) deadlines: Vec<(usize, crate::producer::Deadline)>,",
           "pub(crate) deadlines: crate::rc_native::RcDeadlines,")
    change("renderer","deadlines: Vec::new(),","deadlines: Default::default(),")
    change("renderer",'''if let Some(deadline) = registered.deadline {
            self.deadlines.push((self.slots.len(), deadline));
        }''','''let previous=crate::rc_native::rc_deadline_admit(&mut self.deadlines,
            registered.calls,registered.header.owner).unwrap();
        if previous!=0 {
            let prior=&mut self.slots[(previous-1) as usize].registered.calls;
            assert!(crate::rc_native::rc_deadline_link(prior,self.deadlines).unwrap());
        }''')
    change("frame/report",'''let deadline=!paused && !(force&&scheduled) && self.deadlines.iter().any(|&(producer, deadline)| {
            deadline(&*self.slots[producer].producer, view.id()).is_some_and(|end| sim.tick()<=end)
        });''','''let mut request=crate::rc_native::rc_deadline_first(self.deadlines,paused,force,scheduled).unwrap();
        let deadline=loop {
            match request {
                0=>break false,
                u64::MAX=>break true,
                id=>{
                    let slot=&self.slots[(id-1) as usize];
                    let end=slot.producer.until(view.id());
                    request=crate::rc_native::rc_deadline_resume(slot.registered.calls,sim.tick().0,
                        end.is_some(),end.map_or(0,|t|t.0)).unwrap();
                }
            }
        };''')

    import runpy
    runpy.run_path(str(Path(__file__).parent/'adapter/subscriptions.py'))['install'](src)
    runpy.run_path(str(Path(__file__).parent/'adapter/variants.py'))['install'](src)
    runpy.run_path(str(Path(__file__).parent/'adapter/uploads.py'))['install'](src)
    runpy.run_path(str(Path(__file__).parent/'adapter/loans.py'))['install'](src)
    runpy.run_path(str(Path(__file__).parent/'adapter/published.py'))['install'](src)
