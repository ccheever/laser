// This pose produces forward (0x358637bd, 1, 0) after normalization.
// Run the same public call in the oracle and in the K-backed package.
pub fn look_tie() {
    use exact_game_math::{Pose, Quat, Vec3};
    use exact_game_steer::{arrive, Limits};
    let [x,y,z,w]=[0x3f3504f3,0x391d4952,0xb91e06da,0x3f3504a0].map(f32::from_bits);
    let rotation=Quat{x,y,z,w};
    let v=rotation.unit().rotate(-Vec3::Z);
    let [a,b,c]=[v.x,v.y,v.z].map(f64::from);
    let n=(a*a+b*b+c*c).sqrt();
    assert_eq!([(a/n) as f32,(b/n) as f32,(c/n) as f32].map(f32::to_bits),
               [0x358637bd,0x3f800000,0]);
    let pose=Pose{rotation,..Pose::IDENTITY};
    let q=arrive(pose,Vec3::Y,4.,0.,Limits::new(4.,2.,1)).facing;
    assert_eq!([q.x,q.y,q.z,q.w].map(f32::to_bits),[0x3f3504f4,0,0,0x3f3504f4]);
}
