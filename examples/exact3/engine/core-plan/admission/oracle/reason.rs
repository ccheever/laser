include!("abi/admission.rs");
use exact_core_plan::{require_supported, Admission};
use ffi as adm;

fn repair<const SELECT: u32>(admission: &Admission) -> Result<(), String> {
    include!("repair_body.rs")
}
fn test<const SELECT: u32>(admission: &Admission) {
    assert_eq!(
        repair::<SELECT>(admission),
        require_supported::<SELECT>(admission)
    );
}
fn main() {
    let keys = include!("repairs.rs");
    let mut state = 1519795u64;
    for i in 0..2048 {
        let mut admission = Admission::default();
        for (j, key) in keys.iter().enumerate() {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            if i == 1 || i == 2 + j || (i > keys.len() + 1 && state >> 63 == 1) {
                admission
                    .missing
                    .insert(key.to_string(), (state % 13) as usize);
            }
        }
        test::<0>(&admission);
        test::<256>(&admission);
        test::<65792>(&admission);
        test::<1048832>(&admission);
        test::<1114368>(&admission);
        test::<{ u32::MAX }>(&admission);
    }
    println!("{}", 2048 * 6);
}
