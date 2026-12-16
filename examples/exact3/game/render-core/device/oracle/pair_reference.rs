// Compile FramePosePair::read from the pin. The reader compares uploaded
// bytes, so each pose holds its exact byte representation. Admission is
// observable through a serial number even for bit-identical endpoints.
use std::cell::Cell;
#[derive(Clone,Copy)]
struct Pose { bits:[u8;40], serial:u32 }
struct Poses(Cell<u32>);
impl Poses {
    fn admit(&self,mut pose:Pose)->Pose {
        self.0.set(self.0.get()+1);
        pose.serial=self.0.get();
        pose
    }
}
mod poses {
    use super::Pose;
    pub const POSE_BYTES:usize=40;
    pub fn encode(pose:&Pose)->[u8;40]{pose.bits}
}
include!(concat!(env!("OUT_DIR"),"/pinned_pair.rs"));
pub fn trace(i:usize)->Vec<u32>{
    let mut cache=FramePosePair::default();
    let source=Poses(Cell::new(0));
    let mut result=vec![i as u32];
    for (a,b) in [(0,0),(0,1),(1,0),(2,1),(2,2),(0,2),(3,0),(0,4),(4,3)] {
        let pose=|value| {
            let mut bits=[0;40];
            bits[i]=value;
            Pose{bits,serial:0}
        };
        let (first,second)=cache.read(&source,pose(a),pose(b));
        assert_eq!(first.bits,pose(a).bits);
        assert_eq!(second.bits,pose(b).bits);
        result.extend([u32::from(a),u32::from(b),first.serial,second.serial,source.0.get()]);
    }
    result
}
