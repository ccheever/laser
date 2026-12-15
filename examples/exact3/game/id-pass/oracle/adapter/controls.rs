use exact_game_id_pass::*;
use exact_gpu_device::{encode, Handle};

#[test]
fn cpu_frame() {
    let spec = IdTargetSpec {
        width: 4001, height: 197, texture: Handle::new(23,83),
        view: Handle::new(1050,42), readback_id: u64::MAX-42,
    };
    let frame = build_id_readback_frame(spec, vec![], vec![42,0,255,13,8]);
    assert_eq!(encode(&frame).as_slice(), EXPECTED_FRAME);
}
