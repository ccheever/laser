extern "C" fn hit_region(_: JNIEnv, _: JLongArray, _: JSize, n: JSize, p: *mut JLong) {
    let raw = [i64::MIN, -1, 17];
    unsafe {
        ptr::copy_nonoverlapping(raw.as_ptr(), p, n as usize);
    }
}
#[test]
fn ah_vm_projection() {
    use exact_motion::gesture::{GestureCommit, GestureCommitKind::*};
    let mut flat = Vec::new();
    vm::commit(
        &mut flat,
        GestureCommit {
            node: 123,
            kind: PanRelease { vx: -0., vy: 1.25 },
        },
    );
    vm::append_fields(&mut flat, true, u64::MAX, 0, "id".into());
    assert_eq!(flat, ["123", "16", "-0,1.25", "18446744073709551615", "id"]);
    let mut t = table();
    t[171] = length as _;
    t[204] = hit_region as _;
    let e = t.as_ptr();
    let env = &e as JNIEnv;
    for n in [-1, 0, 1, 2, 3] {
        reset(0, n);
        let got = unsafe { gestures::jni_hits(env, ptr::dangling_mut()) };
        assert_eq!(got, &[1 << 63, u64::MAX, 17][..n.max(0) as usize]);
        assert!(unsafe { gestures::jni_hits(env, ptr::null_mut()) }.is_empty());
    }
}
