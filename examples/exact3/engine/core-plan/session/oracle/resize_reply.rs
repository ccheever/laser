use exact_core::{CoreFault, CoreVerdict, RefusalCause, SlotId, layout_seam::Constraints, style_ir::BodyFont};
use exact_core_plan::ActionError;

struct Session { answer:Result<(),ActionError>, points:[f32;2] }
impl Session {
    fn resize_sample(&mut self, roots:&[SlotId], space:Constraints, body:BodyFont, points:[f32;2])
        -> Result<(),ActionError> {
        assert_eq!(roots.len(),1);
        assert_eq!(body.points(),12.);
        let _=space;
        self.points=points;
        std::mem::replace(&mut self.answer,Ok(()))
    }
}
mod original {
    use super::*;
    include!("original_resize_reply.rs");
}

pub fn cases(){
    let sizes=[i32::MIN,-16777219,-65,-1,0,1,63,64,65,16777217,16777219,i32::MAX];
    let body=BodyFont::from_points(12.).unwrap();
    for width in sizes {
        for height in sizes {
            for mode in 0..4 {
                let answer=match mode {
                    0=>Ok(()),
                    1=>Err(ActionError::Core(CoreVerdict::ResourceExhausted)),
                    2=>Err(ActionError::SlotType{slot:"title".into()}),
                    _=>Err(ActionError::ArgumentType{action:"edit".into(),param:"title".into()}),
                };
                let mut s=Session{answer,points:[f32::NAN;2]};
                let constraints=Constraints::new(width,height);
                let verdict=match s.resize_session(&[SlotId::initial(1)],constraints,body){
                    Ok(())=>0,
                    Err(CoreVerdict::ResourceExhausted)=>7,
                    Err(CoreVerdict::Refused(RefusalCause::Fault(CoreFault::InvalidPlan)))=>5,
                    Err(other)=>panic!("unexpected resize verdict {other:?}"),
                };
                let [x,y]=s.points.map(|p|u64::from(p.to_bits()));
                super::record(&format!("point_result_{mode}"),209,"",&[],
                    &[width as u32 as u64,height as u32 as u64,(mode!=0).into(),(mode==1).into()],
                    0,&[x,y,verdict]);
            }
        }
    }
}
