// The native harness borrows typed objects directly, including a bundle
// whose second shader fails validation after a successful first shader.
use super::*;
mod wire {
    use super::*;
    include!(concat!(env!("S"), "/transport.rs"));
}
mod values {
    include!("adapter/stream.rs");
    include!("adapter/values.rs");
}
pub fn check() {
    let bytes = std::fs::read(concat!(env!("S"), "/vectors")).unwrap();
    let mut s = &bytes[..];
    let mut seen = [false; 3];
    while !s.is_empty() {
        let [op, cfg, n, _, m, k] = std::array::from_fn(|_| {
            let x = u32::from_le_bytes(s[..4].try_into().unwrap());
            s = &s[4..];
            x as usize
        });
        if op == 32 && (11..=13).contains(&cfg) {
            seen[cfg - 11] = true;
            match cfg {
                11 => {
                    let v: BakedMetalVariant = wire::unpack(&s[..n]);
                    assert_eq!(values::streamed_digest(34, &v), wire::metal_digest(&v));
                    assert_eq!(
                        values::streamed_layouts(&v.vertex_layouts),
                        vertex_layouts_digest(&v.vertex_layouts)
                    );
                }
                12 => {
                    let mut v: BakedVulkanShader = wire::unpack(&s[..n]);
                    assert_eq!(values::streamed_digest(35, &v), v.digest());
                    v.reflection.key = ShaderKey([0; 32]);
                    v.manifest_sha256 = v.digest();
                    v.verify().unwrap();
                    let mut bad = v.clone();
                    bad.reflection.key = ShaderKey([1; 32]);
                    let list = vec![v, bad];
                    let want = encode_vulkan_manifest(&list).unwrap_err();
                    let mut out = vec![0; 1024];
                    assert_eq!(
                        compare::gm_call(26, 0, &wire::pack(&list), &mut out),
                        Ok((1 << 32) | want.len() as u64)
                    );
                    assert_eq!(&out[..want.len()], want.as_bytes());
                }
                _ => {
                    let v: BakedDxilShader = wire::unpack(&s[..n]);
                    assert_eq!(values::streamed_digest(36, &v), v.digest());
                }
            }
        }
        s = &s[n + m + k..];
    }
    assert_eq!(seen, [true; 3]);
}
