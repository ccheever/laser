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
        let bank=format!("pane_bank_{flags}");
        let ready=(flags&1!=0) as u64;
        super::record(&bank,0,"",&[],&[0,1,ready,u32::MAX as u64],0,&[0,ready]);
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
            answer.extend_from_slice(&current);
            let (w,h)=bounds.unwrap_or_default();
            let mut params=prior.clone();
            params.extend(&s.core.observed);
            let staged=!s.core.observed.is_empty() || changed || status==7;
            super::record(&bank,199,"",&[],&[group.into(),(flags&2!=0).into(),
                bounds.is_some().into(),w.to_bits().into(),h.to_bits().into()],
                if status==5 {5}else{0},&[staged.into()]);
            if staged {
                observe(&bank,&s.core.observed);
                super::record(&bank,202,"",&[],&[changed.into()],0,&[]);
            }
            observe(&bank,&current);
            super::record(&label,184,"",&params,&[group.into(),(flags&2!=0).into(),
                bounds.is_some().into(),w.to_bits().into(),h.to_bits().into(),
                u64::from(!refuse),prior.len() as u64/2,(flags&1!=0).into()],status,&answer);
        }
        if flags==3 {
            let state=s.state.as_mut().unwrap();
            for id in [5,1,u32::MAX,2]{
                super::record(&bank,199,"",&[],&[u64::from(id),1,1,1f32.to_bits().into(),2f32.to_bits().into()],0,&[1]);
                super::record(&bank,202,"",&[],&[1],0,&[]);
                let c=Constraints::from_points(1.,2.).unwrap();
                state.split_saved_styles.modal_bounds.insert(id,(c.width,c.height));
            }
            for groups in [&[u64::MAX,4,0,1,1][..],&[0,4],&[1],&[]]{
                prune(&bank,state,groups,false);
                prune(&bank,state,groups,true);
            }
        }
    }
}

struct Projected { modal_group:Option<usize> }

fn observe(label:&str,pairs:&[u64]){
    for id in [0,1,2,5,u32::MAX as u64]{
        let pair=pairs.chunks_exact(2).find(|row| row[0]==id).map_or(0,|row|row[1]);
        super::record(label,198,"",&[],&[id],0,&[pairs.len() as u64/2,pair]);
    }
}

fn prune(label:&str,state:&mut State,groups:&[u64],accepted:bool){
    let before=state.split_saved_styles.clone();
    super::record(label,200,"",&[],&[],0,&[]);
    let projected=groups.iter().map(|&g|Projected{modal_group:Some(g as usize)}).collect::<Vec<_>>();
    include!("original_pane_prune.rs");
    super::record(label,201,"",groups,&[],0,&[]);
    observe(label,&pack(state));
    if !accepted {state.split_saved_styles=before;}
    super::record(label,202,"",&[],&[accepted.into()],0,&[]);
    observe(label,&pack(state));
}
