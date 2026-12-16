// This transport observer is separate from the ignored validation tests.
// The executable behind each symlink records bytes and returns a fixed status.
#[test]
fn observe_vulkan_transport() {
    use std::{fs, path::Path};
    let root = Path::new(env!("S"));
    let accepted = SpirvValidator::open(root.join("validator-3")).unwrap();
    let denied = SpirvValidator::open(root.join("validator-2")).unwrap();
    let words = (0..40000u32).map(|i| i.rotate_left(17)).collect::<Vec<_>>();
    accepted.validate_module(&words).unwrap();
    assert_eq!(
        fs::read(root.join("validator-3.bin")).unwrap(),
        words
            .iter()
            .flat_map(|w| w.to_le_bytes())
            .collect::<Vec<_>>()
    );
    let mut observed = denied.validate_module(&words).unwrap_err().into_bytes();
    for source in [
        "@vertex fn v()->@builtin(position) vec4f { return vec4f(0.); }",
        "@compute @workgroup_size(1) fn c() {}",
    ] {
        let shader = bake_vulkan(source, &[&[], &[]], &accepted).unwrap();
        observed.extend(exact_gpu_manifest::encode_vulkan_manifest(&[shader]).unwrap());
    }
    observed.extend(bake_vulkan("", &[], &accepted).err().unwrap().bytes());
    fs::write(root.join(env!("GB_TRANSPORT")), observed).unwrap();
}
