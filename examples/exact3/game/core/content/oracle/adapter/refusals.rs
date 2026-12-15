#[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
fn refusal_text(code: u32, resource: &str, a: u64, b: u64) -> String {
    let mut dst = vec![0; resource.len() + 256];
    let n = k::gc_content_refusal(code, resource.as_bytes(), a, b, &mut dst).unwrap();
    assert_ne!(n, u32::MAX);
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}
macro_rules! refusals {
    ($( $name:ident ($($arg:ident : $ty:ty),*) = $code:literal, $id:literal, $resource:expr, $a:expr, $b:expr; )*) => {
        $(pub(crate) fn $name($($arg: $ty),*) -> Fragment {
            #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
            { Fragment::new(refusal_text($id,$resource,$a,$b), $code, vec![$($arg.into()),*]) }
            #[cfg(all(target_arch = "wasm32", not(debug_assertions)))]
            { Fragment::delivery($code, vec![$($arg.into()),*]) }
        })*
    };
}
refusals! {
    insertion(resource: &'static str) = "E0498", 498, resource, 0, 0;
    collision(digest: u64) = "E0499", 499, "", digest, 0;
    source_required(resource_id: u64, resource: &'static str) = "E0490", 490, resource, 0, 0;
    start_required(resource_id: u64, resource: &'static str) = "E0491", 491, resource, 0, 0;
    missing(resource_id: u64, resource: &'static str, digest: u64) = "E0492", 492, resource, digest, 0;
    decode(resource_id: u64, resource: &'static str, digest: u64) = "E0493", 493, resource, digest, 0;
    canonical(resource_id: u64, resource: &'static str, expected: u64, actual: u64) = "E0494", 494, resource, expected, actual;
    computed(resource_id: u64, resource: &'static str) = "E0495", 495, resource, 0, 0;
    not_content(resource_id: u64, resource: &'static str) = "E0496", 496, resource, 0, 0;
    wrong_args(resource_id: u64, resource: &'static str) = "E0497", 497, resource, 0, 0;
}
