// Evaluate the original macro with the development switch explicitly supplied.
// The optimized library itself has no Seeded enum.
use exact_game_core::math::Lerp;
use super::{Interp, Key, Kind, Quat, Value};
macro_rules! seeded { ($mode:expr, CubicIgnoresTangents) => { $mode }; }
include!(env!("INTERPOLATION"));
include!(env!("SEGMENT_HELPERS"));

pub(super) fn record() {
    let mut data=Vec::new();
    for (kind,left,right) in [
        (Kind::Number,[f32::MAX,0.0,-0.0,2.0],[-f32::MAX,1.0,-1.0,3.0]),
        (Kind::Colour,[0.1,0.2,0.3,0.4],[0.6,-0.75,1.25,0.0]),
        (Kind::Rotation,[0.,0.,0.,1.],[0.,0.,0.6,-0.8]),
        (Kind::Rotation,[0.,0.,0.,1.],[0.,0.,1.,0.]),
    ] {
        let out=[0.125,-0.5,1.25,0.25];
        let into=[-0.25,0.5,-1.25,0.75];
        for (start,end) in [(0u32,1u32),(9,27),(u32::MAX-1,u32::MAX)] {
            for (tag,ignore) in [(1u8,false),(2,false),(2,true)] {
                let a=Key{tick:start,value:left,interp:if tag==1 {Interp::Linear} else {Interp::Cubic{out,into}}};
                let b=Key{tick:end,value:right,interp:Interp::Step};
                let x0=u64::from(start)<<16;
                let span=u64::from(end-start)<<16;
                for delta in [0,1,span/4,span/2,span-1,span] {
                    let pos=x0+delta;
                    let (answer,steps)=interpolated!(kind,a,b,pos,x0,ignore);
                    data.extend([kind as u8,tag,ignore as u8,steps as u8]);
                    data.extend(start.to_le_bytes());
                    data.extend(end.to_le_bytes());
                    data.extend(pos.to_le_bytes());
                    for x in left.into_iter().chain(right).chain(out).chain(into).chain(answer) {
                        data.extend(x.to_le_bytes());
                    }
                }
            }
        }
    }
    super::emit("segments",&data,data.len()/100);
}
