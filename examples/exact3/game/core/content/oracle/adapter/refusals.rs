fn fragment(
    code: u32,
    label: &'static str,
    id: u64,
    name: &'static str,
    a: u64,
    b: u64,
) -> Fragment {
    #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
    let text = {
        let mut dst = vec![0; name.len() + 256];
        let n = k::gc_content_refusal(code, name.as_bytes(), a, b, &mut dst).unwrap();
        assert_ne!(n, u32::MAX);
        dst.truncate(n as usize);
        dst
    };
    #[cfg(all(target_arch = "wasm32", not(debug_assertions)))]
    let text: &[u8] = &[];
    let mut storage = vec![0; text.len() + name.len() + 37];
    let mut pairs = [0; 8];
    let n = k::gc_content_fragment(
        code,
        id,
        name.as_bytes(),
        a,
        b,
        &text,
        &mut storage,
        &mut pairs,
    )
    .unwrap() as usize;
    assert!(n > 0);
    assert_eq!(&storage[text.len()..][..5], label.as_bytes());
    let args = pairs[..2 * n]
        .chunks_exact(2)
        .map(|p| match p[0] {
            1 => p[1].into(),
            3 => name.into(),
            _ => unreachable!(),
        })
        .collect();
    #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
    {
        Fragment::new(String::from_utf8(text).unwrap(), label, args)
    }
    #[cfg(all(target_arch = "wasm32", not(debug_assertions)))]
    {
        Fragment::delivery(label, args)
    }
}
macro_rules! refusals {
    ($( $name:ident ($($arg:ident : $ty:ty),*) = $code:literal, $id:literal, $row:expr, $resource:expr, $a:expr, $b:expr; )*) => {
        $(pub(crate) fn $name($($arg: $ty),*) -> Fragment {
            fragment($id, $code, $row, $resource, $a, $b)
        })*
    };
}
refusals! {
    insertion(resource: &'static str) = "E0498", 498, 0, resource, 0, 0;
    collision(digest: u64) = "E0499", 499, 0, "", digest, 0;
    source_required(resource_id: u64, resource: &'static str) = "E0490", 490, resource_id, resource, 0, 0;
    start_required(resource_id: u64, resource: &'static str) = "E0491", 491, resource_id, resource, 0, 0;
    missing(resource_id: u64, resource: &'static str, digest: u64) = "E0492", 492, resource_id, resource, digest, 0;
    decode(resource_id: u64, resource: &'static str, digest: u64) = "E0493", 493, resource_id, resource, digest, 0;
    canonical(resource_id: u64, resource: &'static str, expected: u64, actual: u64) = "E0494", 494, resource_id, resource, expected, actual;
    computed(resource_id: u64, resource: &'static str) = "E0495", 495, resource_id, resource, 0, 0;
    not_content(resource_id: u64, resource: &'static str) = "E0496", 496, resource_id, resource, 0, 0;
    wrong_args(resource_id: u64, resource: &'static str) = "E0497", 497, resource_id, resource, 0, 0;
}
