use exact_session_host::{Answered, Verdict};
use exact_session_host_engine::Interim;
fn main() {
    preimages();
    let _launch = Interim::launch;
    for v in Verdict::ALL {
        let n = *v as u32;
        let spent = Answered::Replied(*v).admits_event();
        for m in [true, false] {
            println!("pub fn test_reply{n}_{m}() -> bool:\n\treturn se_journal(tag: 13, verdict: {n}, moved: {m}, admitted: true, keep: true)=={}\n",m && spent);
        }
    }
}

fn preimages() {
    let mut seed = 0x5eed_u32;
    for i in 0..16 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let source = format!("app {seed}");
        let held = exact_session_host::revision_of(&[], source.as_bytes());
        println!("pub fn test_preimage{i}() -> bool:\n\tvar digest: FixedArray[u8, 16]=fixed_new()\n\tif se_preimage(source: b\"{source}\", wanted: b\"\", edit held: digest.as_mut_slice()): return false\n\tif true:\n\t\tif not digest.as_slice().eq_at(0, b\"{held}\"): return false\n\treturn se_preimage(source: b\"{source}\", wanted: b\"{held}\", edit held: digest.as_mut_slice())\n");
    }
}
