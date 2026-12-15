// Compiled with the pin's inline test module as a child. The public
// functions and stream draws forward to the unmodified crate.
use exact_data_crypto::{self as reference, Sha};
fn bytes(a: &[u8]) -> String {
    format!(
        "b\"{}\"",
        a.iter().map(|x| format!("\\x{x:02x}")).collect::<String>()
    )
}
fn digest(sha: Sha, data: &[u8]) -> Vec<u8> {
    let r = reference::digest(sha, data);
    println!("digest {} {} {}", r.len() * 8, bytes(data), bytes(&r));
    r
}
fn format_uuid(data: [u8; 16]) -> String {
    let r = reference::format_uuid(data);
    println!("uuid {} {}", bytes(&data), bytes(r.as_bytes()));
    r
}
struct AgentStream(Option<reference::AgentStream>, Option<private::AgentStream>);
impl AgentStream {
    fn new(seed: u64, label: &str) -> Self {
        println!("new {seed} {}", bytes(label.as_bytes()));
        Self(Some(reference::AgentStream::new(seed, label)), None)
    }
    fn keyed(k: [u8; 32], n: [u8; 12], c: u32) -> Self {
        println!("keyed {} {} {c}", bytes(&k), bytes(&n));
        Self(None, Some(private::keyed(k, n, c)))
    }
    fn fill(&mut self, d: &mut [u8]) {
        if let Some(a) = &mut self.0 {
            a.fill(d)
        } else {
            self.1.as_mut().unwrap().fill(d)
        }
        println!("fill {} {}", d.len(), bytes(d))
    }
}
fn main() {
    tests::the_block_function_is_rfc_8439s();
    tests::a_seed_and_a_label_name_one_stream_drawn_in_order();
    tests::digests_are_the_sha2_vectors();
    tests::uuid_sets_only_version_and_variant_bits();
    // The block counter at its last value: the next block wraps it to zero.
    let mut stream = AgentStream::keyed([7; 32], *b"counter wrap", u32::MAX);
    stream.fill(&mut [0; 70]);
    stream.fill(&mut [0; 70]);
    let mut seed = 9122026u64;
    for n in [0, 1, 55, 56, 63, 64, 65, 111, 112, 127, 128, 129, 256] {
        let a: Vec<u8> = (0..n)
            .map(|_| {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                (seed >> 56) as u8
            })
            .collect();
        for alg in [Sha::Sha256, Sha::Sha384, Sha::Sha512] {
            digest(alg, &a);
        }
        let mut stream = AgentStream::new(seed, "12345678901日本");
        stream.fill(&mut vec![0; n]);
        let mut block = [0; 16];
        stream.fill(&mut block);
        format_uuid(block);
    }
    // The length words past 2^29 bytes. The state after a message and its
    // padding is that message's digest, so a longer message continues from it
    // with `before` the padded length. Rust hashes the whole of each.
    let mut long = vec![0x5au8; 1 << 29];
    for (alg, bits, block, msg) in [(Sha::Sha256, 256, 64, (1usize << 29) + 64), (Sha::Sha512, 512, 128, 1 << 29)] {
        long.resize(msg, 0x5a);
        let state = reference::digest(alg, &long);
        let words = block / 8;
        long.push(0x80);
        while (long.len() + words) % block != 0 {
            long.push(0);
        }
        long.extend_from_slice(&((msg as u128) * 8).to_be_bytes()[16 - words..]);
        let before = long.len();
        for tail in [0usize, 77, 200] {
            long.extend((0..tail).map(|i| (i * 7 + 3) as u8));
            let want = reference::digest(alg, &long);
            println!("last {bits} {before} {} {} {}", bytes(&state), bytes(&long[before..]), bytes(&want));
            long.truncate(before);
        }
        long.truncate(msg);
    }
}
