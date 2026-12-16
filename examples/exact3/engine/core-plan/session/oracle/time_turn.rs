use exact_core::CoreVerdict;
use exact_core_plan::live_time::TimeContext;

#[derive(Clone)]
struct Times { context: TimeContext, generation: u64 }
struct State { live_times: Option<Box<Times>> }
struct Mounted { names: u64 }
struct Session { state: Option<State>, mounted: Mounted, now_ms: f64, core: Core }
struct Core { refuse: bool, edited: bool, observations: Vec<u64> }
#[derive(Debug)]
enum ActionError { Core(CoreVerdict) }

impl Core {
    fn turn<T>(&mut self, stage: impl FnOnce(&mut Core) -> Result<T,CoreVerdict>)
        -> Result<T,CoreVerdict> {
        let trial = stage(self)?;
        if self.refuse { Err(CoreVerdict::ResourceExhausted) } else { Ok(trial) }
    }
}

impl Times {
    fn stage(&self, core: &mut Core, names: &mut u64, now: f64, context: &TimeContext)
        -> Result<(Times,bool),CoreVerdict> {
        core.observations.extend([now.to_bits(),context.epoch_at_zero.to_bits(),*names,self.generation]);
        *names += 2;
        Ok((Times { context: context.clone(), generation:self.generation+1 },core.edited))
    }
}

mod original { use super::*; include!("original_time.rs"); }

pub fn cases() {
    for mode in 0..3 {
        let initial=Times { context:TimeContext::default(), generation:9 };
        let mut s=Session {
            state:(mode!=0).then(||State{live_times:(mode==2).then(||Box::new(initial))}),
            mounted:Mounted{names:3}, now_ms:0.,
            core:Core{refuse:false,edited:false,observations:vec![]},
        };
        let label=format!("time_turn_{mode}");
        for step in 0..48 {
            let epoch = [0.,-0.,1000.,1000.,2000.,f64::NAN][step/8];
            let tick = step & 1 != 0;
            s.now_ms=step as f64 * 8.25;
            s.core.refuse=step & 2 == 0;
            s.core.edited=step & 4 != 0;
            s.core.observations.clear();
            let current=|s:&Session| s.state.as_ref().and_then(|v|v.live_times.as_ref())
                .map_or([0,0],|t|[t.context.epoch_at_zero.to_bits(),t.generation]);
            let [old, generation]=current(&s);
            let input=[mode,tick.into(),old,epoch.to_bits(),s.now_ms.to_bits(),s.mounted.names,
                generation,s.core.refuse.into(),s.core.edited.into()];
            let result=if tick {
                s.tick_live_times().map(|ids| { assert!(ids.is_empty()); false })
            } else {
                s.set_time_context(TimeContext{epoch_at_zero:epoch,..Default::default()})
            };
            let (status,changed)=match result {
                Ok(changed)=>(0,changed),
                Err(ActionError::Core(CoreVerdict::ResourceExhausted))=>(7,false),
                other=>panic!("time {other:?}"),
            };
            let [after,version]=current(&s);
            let mut answer=vec![changed.into(),s.mounted.names,after,version,
                                (s.core.observations.len()/4) as u64];
            answer.extend_from_slice(&s.core.observations);
            super::record(&label,185,"",&[],&input,status,&answer);
        }
    }
}
