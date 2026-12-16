use exact_core::layout_seam::{Constraints, LayoutEnv, SessionInputs};
use exact_core::style_ir::BodyFont;
use exact_core_data::viewport::Sample;
use exact_core_eval::routes::{HingeRect, ViewportGeometry as Geometry};
use exact_core::SlotId;

struct Fault;
enum ActionError { Core(Fault) }
struct Turn { ops: u64, remaining: u32 }
impl Turn {
    fn push(&mut self, op: u64) -> Result<(), Fault> {
        self.ops = self.ops * 16 + op;
        if self.remaining == 0 { return Err(Fault); }
        self.remaining -= 1;
        Ok(())
    }
    fn set_layout_env(&mut self, _: LayoutEnv) -> Result<(), Fault> { self.push(3) }
    fn set_font_viewport(&mut self, _: [f32;2]) -> Result<(), Fault> { self.push(2) }
    fn set_body_font(&mut self, _: &[SlotId], _: BodyFont) -> Result<(), Fault> { self.push(4) }
    fn constrain_root(&mut self, id: SlotId, _: Constraints) -> Result<(), Fault> { self.push(5+u64::from(id.slot)) }
}
struct Core { path: u64, turn: Turn }
impl Core {
    fn turn(&mut self, edit: impl FnOnce(&mut Turn) -> Result<(),Fault>) -> Result<(),Fault> {
        self.path=1;
        edit(&mut self.turn)
    }
}
struct Data(Sample);
impl Data {
    fn viewport_sample_mut(&mut self) -> Option<&mut Sample> { Some(&mut self.0) }
    fn sampled_rows(&self) -> &[usize] { &[1] }
}
struct State { data: Option<Data>, split_geometry: Option<Geometry>, split_saved_styles: u64 }
trait Font {
    fn effective(&mut self, host:BodyFont) -> Result<BodyFont,ActionError> { Ok(host) }
    fn resized(&mut self, _:BodyFont, result:Result<(),ActionError>) -> Result<(),ActionError> { result }
}
impl Font for Option<State> {}
struct Plan { router: Option<()> }
struct Session<const DATA:bool> { plan:Plan, state:Option<State>, core:Core }
impl<const DATA:bool> Session<DATA> {
    fn settle(&mut self, _: &(), writes:impl FnOnce(&Plan,&State)->Result<(),ActionError>,
              edit:impl FnOnce(&mut Turn,&State)->Result<(),Fault>) -> Result<(),ActionError> {
        self.core.path=2;
        let s=self.state.as_ref().unwrap();
        writes(&self.plan,s)?;
        edit(&mut self.core.turn,s).map_err(ActionError::Core)
    }
}
mod splits {
    use super::*;
    pub(super) fn apply_column_styles(_: &Plan, s:&mut State, _: Option<()>, t:&mut Turn,
                                      _:Geometry) -> Result<(),Fault> {
        s.split_saved_styles=2;
        t.push(12)
    }
}
mod methods {
    use super::*;
    fn refresh_rows(rows:&[usize]) { assert_eq!(rows,&[1]); }
    include!("resize_original.rs");
}
fn encode(g:Option<Geometry>) -> [u64;2] {
    g.map_or([0,0],|g| [1<<63 | u64::from(g.dual_screen)<<32 |
        u64::from(g.hinge.is_some())<<33 | u64::from(g.width_px),
        g.hinge.map_or(0,|h|u64::from(h.x_px)|(u64::from(h.width_px)<<32))])
}

fn probe<const DATA:bool>(label:&str, flags:u64, old:Option<Geometry>, next:Option<Geometry>,
                          width:i32, n:u32, stop:u32) {
    let host=SessionInputs::from(1u64).body;
    let space=Constraints::new(width,320);
    let initial=Sample::from_points([11.,10.]);
    let points=if flags&16!=0 {[12.,10.]} else {initial.points};
    let mut s=Session::<DATA>{
        plan:Plan{router:(flags&1!=0).then_some(())},
        state:(flags&2!=0).then_some(State{
            split_geometry:old, split_saved_styles:1, data:(flags&4!=0).then_some(Data(initial))
        }),
        core:Core{path:0,turn:Turn{ops:0,remaining:stop}},
    };
    let roots:Vec<_>=(0..n).map(|slot|SlotId{slot,generation:0}).collect();
    let result=if flags&8!=0 {
        let sample=Sample{points,..initial};
        s.resize_env_sample(&roots,space,host,sample,(flags&32!=0).then(LayoutEnv::default),next)
    } else {
        s.resize_sample_using(&roots,space,host,points,|t|t.push(1))
    };
    let geom=encode(s.state.as_ref().and_then(|v|v.split_geometry));
    let styles=s.state.as_ref().map_or(0,|v|v.split_saved_styles);
    let changed=s.state.and_then(|v|v.data).is_some_and(|d|d.0.points!=initial.points);
    let [a,b]=encode(old);
    let [c,d]=encode(next);
    super::record(label,182,"",&[],&[flags|(u64::from(DATA)<<6),a,b,c,d,width as u32 as u64,
        n.into(),stop.into()],0,&[s.core.path,s.core.turn.ops,result.is_err().into(),
        geom[0],geom[1],styles,changed.into()]);
}

pub fn cases() {
    stored_geometry();
    let crease=Some(Geometry::with_separating_hinge(1000,true,true,400,0));
    let hinge=Some(Geometry::with_hinge(1000,true,400,10));
    let raw=Some(Geometry{width_px:0,dual_screen:false,
        hinge:Some(HingeRect{x_px:u32::MAX,width_px:u32::MAX})});
    for flags in 0..64 {
        for stop in 0..=7 {
            let label=format!("resize_turn_{}",flags/8);
            probe::<true>(&label,flags,crease,raw,64000,3,stop);
            probe::<false>(&label,flags,hinge,None,25600,0,stop);
        }
    }
    for old in [None,crease,hinge,raw,Some(Geometry::new(1,true)),Some(Geometry::default())] {
        for width in [i32::MIN,0,63,400*64,401*64,410*64+63,411*64,i32::MAX] {
            for flags in [3,11,23,31] {
                probe::<true>("resize_turn_width",flags,old,hinge,width,1,7);
            }
        }
    }
}

fn stored_geometry(){
    let host=SessionInputs::from(1u64).body;
    let sample=Sample::from_points([11.,10.]);
    let crease=Geometry::with_separating_hinge(1000,true,true,400,0);
    let next=Geometry::with_hinge(1000,true,400,10);
    for flags in 0..8 {
        let label=format!("split_store_resize_{flags}");
        let record=|op,input:&[u64],output:&[u64]|super::record(&label,op,"",&[],input,0,output);
        let mounted=flags&1!=0;
        let router=flags&2!=0;
        let old=(flags&4!=0).then_some(crease);
        let mut s=Session::<false>{
            plan:Plan{router:router.then_some(())},
            state:mounted.then_some(State{split_geometry:old,split_saved_styles:1,data:None}),
            core:Core{path:0,turn:Turn{ops:0,remaining:0}},
        };
        record(0,&[0,1,mounted.into(),u32::MAX.into()],&[0,mounted.into()]);
        if mounted {record(210,&encode(old),&[]);}
        for width in [i32::MIN,64000,63,401*64,410*64+63,411*64,i32::MAX] {
            for (whole,offered) in [(false,None),(true,Some(next)),(false,None),(true,None),(true,Some(crease))] {
                for refuse in [true,false] {
                    let edit_count=if whole {2} else {3};
                    s.core.turn=Turn{ops:0,remaining:if refuse {edit_count}else{edit_count+1}};
                    let space=Constraints::new(width,320);
                    let result=if whole {
                        s.resize_env_sample(&[],space,host,sample,None,offered)
                    } else {
                        s.resize_sample_using(&[],space,host,sample.points,|t|t.push(1))
                    };
                    let [a,b]=encode(offered);
                    let staged=s.core.turn.ops&15==12;
                    record(213,&[a,b,router.into(),whole.into(),width as u32 as u64],&[staged.into()]);
                    if staged {record(214,&[result.is_ok().into()],&[]);}
                    record(211,&[],&encode(s.state.as_ref().and_then(|v|v.split_geometry)));
                }
            }
        }
    }
}
