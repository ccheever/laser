// Replay the same public K entry on both targets. The JS driver
// supplies the raw input and complete output buffers, including any
// sentinel bytes outside the projection compared with the Rust crate.
include!(env!("K_SOURCE_ABI"));

fn take<'a>(input: &mut &'a [u8], n: usize) -> &'a [u8] {
    let (a, b) = input.split_at(n);
    *input = b;
    a
}

fn word(input: &mut &[u8]) -> u32 {
    u32::from_le_bytes(take(input, 4).try_into().unwrap())
}

fn main() {
    let bytes = std::fs::read("source.trace").unwrap();
    let mut trace = bytes.as_slice();
    let mut count = 0;
    while !trace.is_empty() {
        let request = word(&mut trace);
        let mode = request & 0x7fff_ffff;
        let len = word(&mut trace) as usize;
        let src = take(&mut trace, len);
        let mut summary = [0xa5a5a5a5; 36];
        let mut output = [0x5a; 4096];
        // Match the explicit scratch loans in shared/source.js.
        let capacity = |small, wide| match len {
            0..=480 if request == mode => small,
            0..=3584 => wide,
            _ if wide == 60000 => 524288,
            _ => wide * 4,
        };
        let status = cs_probe_source(
            src,
            mode,
            &mut summary,
            &mut output,
            &mut vec![0; capacity(32768, 60000)],
            &mut vec![0; capacity(4096, 65536)],
            &mut vec![0; capacity(8192, 65536)],
            &mut vec![0; capacity(4096, 65536)],
            &mut vec![0; capacity(4096, 65536)],
            &mut vec![0; capacity(4096, 65536)],
            &mut vec![0; capacity(4096, 65536)],
            &mut vec![0; capacity(140, 16384)],
            &mut vec![0; capacity(384, 16384)],
            &mut vec![0; capacity(384, 16384)],
            &mut vec![0; capacity(384, 16384)],
            &mut vec![0; capacity(128, 16384)],
            &mut vec![0; capacity(1024, 16384)],
            &mut vec![0; capacity(1024, 16384)],
            &mut vec![0; capacity(384, 16384)],
            &mut vec![0; capacity(256, 16384)],
            &mut vec![0; capacity(384, 16384)],
            &mut vec![0; capacity(1024, 16384)],
            &mut vec![0; capacity(384, 16384)],
            &mut vec![0; capacity(512, 16384)],
            &mut vec![0; capacity(384, 16384)],
            &mut vec![0; capacity(1024, 16384)],
        )
        .unwrap();
        assert_eq!(status, word(&mut trace), "status at case {count}");
        for (i, n) in summary.iter().enumerate() {
            assert_eq!(*n, word(&mut trace), "case {count} summary word {i}");
        }
        let expected = take(&mut trace, output.len());
        if let Some(i) = output.iter().zip(expected).position(|(a, b)| a != b) {
            panic!("case {count} output byte {i}, mode {mode}");
        }
        count += 1;
    }
    assert!(count >= 2955);
    println!("{count} native source and expansion results matched Wasm byte for byte");
}
