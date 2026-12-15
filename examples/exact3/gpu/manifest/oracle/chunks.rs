// Exercise both sides of the adapter chunk boundary against the pinned crate.
mod k {
    include!(concat!(env!("S"), "/abi/gm.rs"));
}
include!("adapter/chunks.rs");
use exact_gpu_manifest::{
    dxil::container_checksum, sha256, shader_text_key, vulkan::spirv_uses_f16,
};
fn main() {
    let data = (0..2 * CHUNK_BYTES + 85)
        .map(|i| b' ' + (i % 95) as u8)
        .collect::<Vec<_>>();
    let mut count = 0;
    for n in [
        0,
        19,
        20,
        21,
        CHUNK_BYTES - 1,
        CHUNK_BYTES,
        CHUNK_BYTES + 1,
        CHUNK_BYTES + 19,
        CHUNK_BYTES + 20,
        CHUNK_BYTES + 21,
        CHUNK_BYTES + 75,
        CHUNK_BYTES + 76,
        2 * CHUNK_BYTES + 85,
    ] {
        let s = &data[..n];
        assert_eq!(sha(3, s), sha256(s));
        assert_eq!(
            sha(5, s),
            shader_text_key(std::str::from_utf8(s).unwrap()).0
        );
        assert_eq!(checksum(s), container_checksum(s));
        count += 3;
    }
    let n = CHUNK_BYTES / 4;
    for start in [n - 2, n - 1, n, n + 1] {
        for len in [1, 2, 3, 65535] {
            let mut words = vec![1 << 16; start + len + 2];
            words[start] = (len as u32) << 16 | 17;
            words[start + 1] = 4433;
            for k in [start + 1, start + len, words.len()] {
                assert_eq!(uses_f16(&words[..k]), spirv_uses_f16(&words[..k]));
                count += 1;
            }
        }
    }
    println!("{count} chunk comparisons matched");
}
