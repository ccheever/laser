#[path = "adapter/document.rs"]
mod document;
use exact_gpu_painter::*;
include!(concat!(env!("S"), "/exgl_fixtures.rs"));

// Only the observer maps Rust's strings to the K status numbering.
const ERRORS: [&str; 16] = [
    "",
    "short output loan",
    "truncated exgl header",
    "bad exgl magic",
    "unsupported exgl version",
    "truncated u32",
    "truncated source_text",
    "invalid utf-8 source_text",
    "truncated exgl lines",
    "non-finite exgl float",
    "truncated exgl runs",
    "non-finite exgl font size",
    "truncated u8",
    "truncated exgl glyphs",
    "invalid exgl glyph source range",
    "trailing exgl bytes",
];

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn decode_exgl(bytes: &[u8]) -> Result<ExglDoc, &'static str> {
    let result = exact_gpu_painter::decode_exgl(bytes);
    let input = hex(bytes);
    match &result {
        Err(err) => println!(
            "{input} -{} {} -",
            ERRORS.iter().position(|msg| msg == err).unwrap(), hex(err.as_bytes())
        ),
        Ok(doc) => {
            let words = document::words(doc);
            assert_eq!(document::unpack(&words), *doc);
            let dst: Vec<_> = words.iter().flat_map(|x| x.to_le_bytes()).collect();
            println!(
                "{input} {} {} {}",
                words.len(),
                hex(&dst),
                hex(&encode_exgl_v3(doc))
            );
        }
    }
    result
}

fn main() {
    exgl_v3_roundtrip_and_malformed_rejection();
    exgl_v1_v2_v3_decode_and_malformed_rejection();
    let mut v2 = encode_exgl_v3(&sample_doc());
    v2[4] = 2;
    v2.drain(51..56);
    decode_exgl(&v2).unwrap();
    let mut invalid = v2.clone();
    invalid[16] = 0xff;
    assert!(decode_exgl(&invalid).is_err());
    let mut seed = 99417u32;
    for _ in 0..80 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut test = v2.clone();
        let pos = seed as usize % test.len();
        test[pos] ^= (seed >> 24) as u8;
        let _ = decode_exgl(&test);
    }
}
