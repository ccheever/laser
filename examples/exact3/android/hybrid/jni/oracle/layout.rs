extern "C" fn box_region(_: JNIEnv, _: JDoubleArray, _: JSize, n: JSize, p: *const f64) {
    for value in unsafe { std::slice::from_raw_parts(p, n as usize) } {
        for b in value.to_bits().to_le_bytes() {
            event(b);
        }
    }
}
#[test]
fn ah_vm_layout() {
    use super::layout::*;
    let mut t = table();
    t[171] = length as _;
    t[214] = box_region as _;
    let e = t.as_ptr();
    let env = &e as JNIEnv;
    let nil = ptr::null_mut();
    let handle = Java_exact_android_LayoutNative_create(env, nil);
    unsafe {
        for (x, curve) in [(10., -1), (110., 0)] {
            assert_eq!(
                Java_exact_android_LayoutNative_observe(
                    env, nil, handle, 3, x, 20., 40., 20., curve, 1., 0., 0., 0., 0., 0.
                ),
                1
            );
        }
        assert_eq!(
            Java_exact_android_LayoutNative_advance(env, nil, handle, 0.5),
            1
        );
        // Refusal must leave the running transition intact.
        assert_eq!(
            Java_exact_android_LayoutNative_observe(
                env, nil, handle, 3, 1000., 8., 1., 2., 7, 1., 0., 0., 0., 0., 0.
            ),
            0
        );
        for n in [-1, 3, 4, 5] {
            reset(0, n);
            assert_eq!(
                Java_exact_android_LayoutNative_sample(env, nil, handle, 3, nil),
                0
            );
            let result =
                Java_exact_android_LayoutNative_sample(env, nil, handle, 3, ptr::dangling_mut());
            assert_eq!(result, (n == 4) as u8);
            let mut expected = vec![6];
            if n == 4 {
                for f in [60f64, 20., 40., 20.] {
                    expected.extend(f.to_bits().to_le_bytes());
                }
            }
            EVENTS.with(|e| assert_eq!(*e.borrow(), expected));
        }
        Java_exact_android_LayoutNative_remove(env, nil, handle, 3);
        assert_eq!(
            Java_exact_android_LayoutNative_sample(env, nil, handle, 3, ptr::dangling_mut()),
            0
        );
        Java_exact_android_LayoutNative_destroy(env, nil, handle);
    }
}
