use exact_core::layout_seam::Constraints;
use exact_core::{CoreFault, CoreVerdict, RefusalCause};

#[derive(Default,Clone)]
struct Styles { modal_bounds: std::collections::BTreeMap<u32,(i32,i32)> }
#[derive(Default)]
struct State { split_saved_styles: Styles, split_geometry: Option<()> }
struct Plan { router: Option<()> }
struct Core { refuse:bool, observed:Vec<u64> }
struct Session { state:Option<State>, core:Core, plan:Plan }
impl Core {
    fn turn(&mut self, apply:impl FnOnce(&mut Vec<u64>)->Result<(),CoreFault>) -> Result<(),CoreVerdict> {
        apply(&mut self.observed).map_err(|e|CoreVerdict::Refused(RefusalCause::Fault(e)))?;
        if self.refuse {Err(CoreVerdict::ResourceExhausted)} else {Ok(())}
    }
}
fn pack(state:&State) -> Vec<u64> {
    state.split_saved_styles.modal_bounds.iter().flat_map(|(&k,&(w,h))|
        [k as u64, ((w as u64)<<32)|h as u64]).collect()
}
mod splits {
    use super::*;
    pub(super) fn apply_column_styles(_: &Plan,s:&State,_: Option<()>, seen:&mut Vec<u64>,_:())
        ->Result<(),CoreFault> {
        *seen=pack(s);
        Ok(())
    }
}
mod original { use super::*; include!("original_bounds.rs"); }

pub fn cases() {
    for flags in 0..4 {
        let mut s=Session{state:(flags&1!=0).then(State::default),
            core:Core{refuse:false,observed:vec![]},plan:Plan{router:(flags&2!=0).then_some(())}};
        let label=format!("bound_map_{flags}");
        for &(group, bounds, refuse) in &[
            (0,Some((f32::NAN,-1.)),false), (1,Some((-1.,1.)),true),
            (1,Some((0.,2.)),false), (1,Some((f32::INFINITY,3.)),false),
            (u32::MAX,Some((1.,1.)),false), (1,Some((1.,0.0078125)),false),
            (5,Some((11.,12.)),true), (5,Some((11.,12.)),false),
            (1,Some((1.,0.015625)),true), (5,Some((11.001,12.)),false),
            (1,Some((9.,7.)),true), (1,Some((9.,7.)),false),
            (5,None,true), (5,None,false), (5,None,false), (5,Some((1.,2.)),false),
            (u32::MAX,None,false), (1,None,false), (5,None,false), (1,None,true),
        ] {
            let prior=s.state.as_ref().map(pack).unwrap_or_default();
            s.core.refuse=refuse;
            s.core.observed.clear();
            let (status,changed)=match s.set_modal_container_bounds(group,bounds) {
                Ok(changed)=>(0,changed),
                Err(CoreVerdict::Refused(RefusalCause::Fault(CoreFault::InvalidPlan)))=>(5,false),
                Err(CoreVerdict::ResourceExhausted)=>(7,false),
                other=>panic!("bounds {other:?}"),
            };
            let current=s.state.as_ref().map(pack).unwrap_or_default();
            if !changed {assert_eq!(prior,current);}
            let mut answer=vec![changed.into(),current.len() as u64/2];
            answer.extend(current);
            let (w,h)=bounds.unwrap_or_default();
            let mut params=prior.clone();
            params.extend(&s.core.observed);
            super::record(&label,184,"",&params,&[group.into(),(flags&2!=0).into(),
                bounds.is_some().into(),w.to_bits().into(),h.to_bits().into(),
                u64::from(!refuse),prior.len() as u64/2,(flags&1!=0).into()],status,&answer);
        }
    }
}
