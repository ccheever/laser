use exact_core::{CoreFault,CoreVerdict,RefusalCause};
use exact_core_eval::routes::{HingeRect, ViewportGeometry as Geometry};

struct Plan {route_splits:Vec<()>}
struct State {split_geometry:Option<Geometry>,split_saved_styles:u32}
struct Core {refuse:bool, observed:Option<Geometry>}
struct Session {plan:Plan,state:Option<State>,core:Core}
impl Core {
    fn turn(&mut self, f:impl FnOnce(&mut Option<Geometry>)->Result<(),CoreFault>)->Result<(),CoreVerdict> {
        f(&mut self.observed).map_err(|e|CoreVerdict::Refused(RefusalCause::Fault(e)))?;
        if self.refuse {Err(CoreVerdict::ResourceExhausted)} else {Ok(())}
    }
}
mod splits {
    use super::*;
    pub(super) fn apply_column_styles(_: &Plan,s:&mut State,_:Option<()>,seen:&mut Option<Geometry>,
                                     geom:Geometry)->Result<(),CoreFault> {
        assert_eq!(s.split_geometry,Some(geom));
        *seen=s.split_geometry;
        s.split_saved_styles+=1;
        Ok(())
    }
}
include!("original_split_store.rs");
fn pair(g:Option<Geometry>)->[u64;2]{
    g.map_or([0,0],|g| [1<<63 | u64::from(g.dual_screen)<<32 |
        u64::from(g.hinge.is_some())<<33 | u64::from(g.width_px),
        g.hinge.map_or(0,|h|u64::from(h.x_px)|(u64::from(h.width_px)<<32))])
}

pub fn cases(){
    let plain=Geometry::new(1000,false);
    let crease=Geometry::with_separating_hinge(1000,true,true,400,0);
    let hinge=Geometry::with_hinge(1000,true,400,10);
    let extreme=Geometry{width_px:0,dual_screen:false,
        hinge:Some(HingeRect{x_px:u32::MAX,width_px:u32::MAX})};
    for flags in 0..8 {
        let label=format!("split_store_{flags}");
        let record=|op,input:&[u64],output:&[u64]|super::record(&label,op,"",&[],input,0,output);
        let mounted=flags&1!=0;
        let routes=flags&2!=0;
        let initial=(flags&4!=0).then_some(crease);
        let mut s=Session{plan:Plan{route_splits:vec![();usize::from(routes)]},
            state:mounted.then_some(State{split_geometry:initial,split_saved_styles:0}),
            core:Core{refuse:false,observed:None}};
        record(0,&[0,1,mounted.into(),u32::MAX.into()],&[0,mounted.into()]);
        if mounted {record(210,&pair(initial),&[]);}
        let current=|s:&Session| pair(s.state.as_ref().and_then(|v|v.split_geometry));
        record(211,&[],&current(&s));
        for next in [crease,plain,Geometry::new(1000,true),hinge,crease,extreme,
                     Geometry::default(),Geometry::new(u32::MAX,true),plain] {
            for refuse in [true,false,false] {
                s.core.refuse=refuse;
                s.core.observed=None;
                let before=s.state.as_ref().map(|state|state.split_saved_styles);
                let result=s.set_split_geometry(next);
                let [a,b]=pair(Some(next));
                let called=s.core.observed.is_some();
                record(212,&[a,b,routes.into()],&[called.into()]);
                if called {
                    record(211,&[],&pair(s.core.observed));
                    record(214,&[result.is_ok().into()],&[]);
                }
                if result.is_err(){assert_eq!(s.state.as_ref().map(|state|state.split_saved_styles),before);}
                record(211,&[],&current(&s));
            }
        }
    }
}
