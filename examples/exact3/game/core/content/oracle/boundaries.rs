// Extra cross-product for a check output directory. Rust returns a bool
// and diagnostic text. Also compare K's retained payload to the input bits.
use exact_game_core::authoring::{Description, Node};
#[allow(dead_code, unused_imports)]
mod k {
    include!(env!("CONTENT_ABI"));
}
fn main() {
    compare_refusals();
    let endpoints = [
        0.,
        -0.,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::from_bits(0x7ff8_0000_0000_0042),
        f64::from_bits(1),
        -f64::from_bits(1),
        -0.5,
        0.5,
        -1.,
        1.,
        -((1u64 << 63) as f64),
        (1u64 << 63) as f64,
        18446744073709551616.,
    ];
    let mut cases = 0;
    let mut accepted = 0;
    for kind in [4u8, 8, 9, 10] {
        let values = match kind {
            4 | 8 => vec![0, 1, u64::MAX, 1 << 63, (1 << 63) - 1],
            9 => vec![
                0,
                1 << 31,
                0x7f800000,
                0xff800000,
                0x7fc00042,
                1,
                0x80000001,
                0x3f800000,
            ],
            _ => endpoints.iter().map(|x| x.to_bits()).collect(),
        };
        for lo in endpoints {
            for hi in endpoints {
                let d = Description {
                    format: 2,
                    hz: 60,
                    chance: 0,
                    lists: vec![],
                    columns: vec![],
                    tools: vec![],
                    assets: vec![],
                    nodes: vec![
                        Node::Leaf(kind),
                        Node::Hint {
                            node: 0,
                            extent: Some([lo, hi]),
                            step: None,
                            group: String::new(),
                            kind: String::new(),
                        },
                    ],
                };
                let nodes = [
                    0,
                    kind as u64,
                    0,
                    0,
                    0,
                    0,
                    7,
                    0,
                    0,
                    1,
                    lo.to_bits(),
                    hi.to_bits(),
                ];
                for &bits in &values {
                    let bytes = bits.to_le_bytes();
                    let payload = &bytes[..if kind == 9 { 4 } else { 8 }];
                    let stock = d.check_command_value(1, payload);
                    let mut stack = [0; 12];
                    let got = k::gc_authoring_description_check_command_value(
                        &nodes,
                        &[],
                        1,
                        payload,
                        &mut stack,
                    )
                    .unwrap();
                    assert_eq!(got.raw, bits);
                    assert_eq!(
                        k::gc_content_within(kind as u32, bits, lo, hi).unwrap(),
                        stock.is_ok()
                    );
                    assert_eq!(got.code == 0, stock.is_ok());
                    let mut text = [0; 4096];
                    let n = k::gc_content_command_text(&got, &nodes, &[], &[], &stack, &mut text)
                        .unwrap();
                    assert_eq!(
                        &text[..n as usize],
                        stock.err().unwrap_or_default().as_bytes()
                    );
                    cases += 1;
                    accepted += usize::from(got.code == 0);
                }
            }
        }
    }
    assert_eq!(cases, 6272);
    assert!(accepted > 0 && accepted < cases);
    println!("float endpoints {cases} accepted {accepted}");
}

mod refusals;
fn compare_refusals() {
    let mut x = 0xc13e_4068_7d2a_5ea1u64;
    let mut cases = 0;
    let mut fragments = 0;
    for i in 0..4096 {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        let name = ["", "a", "🎮β", "q\0\n\t"][i % 4];
        let a = [0, u64::MAX, x, !x][i % 4];
        let b = x.rotate_right(11);
        for code in [121, 490, 491, 492, 493, 494, 495, 496, 497, 498, 499] {
            let f = refusals::stock(code, name, a, b);
            let expected = f.to_string();
            let (argument, wire, pairs) = refusals::project(code, name, &f);
            for text in [expected.as_bytes(), &[][..]] {
                let mut storage = [0; 512];
                let end = text.len() + wire.len();
                let mut slots = [u64::MAX; 8];
                let short = k::gc_content_fragment(
                    code,
                    17,
                    argument.as_bytes(),
                    a,
                    b,
                    text,
                    &mut storage[..end - 1],
                    &mut slots,
                )
                .unwrap();
                assert_eq!(short, 0, "short case {i} code {code}");
                assert_eq!(slots, [u64::MAX; 8]);
                let count = k::gc_content_fragment(
                    code,
                    17,
                    argument.as_bytes(),
                    a,
                    b,
                    text,
                    &mut storage[..end],
                    &mut slots,
                )
                .unwrap();
                assert_eq!(&slots[..2 * count as usize], pairs, "case {i} code {code}");
                assert_eq!(&storage[..text.len()], text);
                assert_eq!(&storage[text.len()..end], wire, "case {i} code {code}");
                fragments += 1;
            }
            let mut out = [0; 512];
            let n = k::gc_content_refusal(code, name.as_bytes(), a, b, &mut out).unwrap();
            assert_eq!(&out[..n as usize], expected.as_bytes());
            let short = &mut out[..expected.len() - 1];
            assert_eq!(
                k::gc_content_refusal(code, name.as_bytes(), a, b, short).unwrap(),
                u32::MAX
            );
            cases += 1;
        }
    }
    assert_eq!(cases, 45056);
    println!("refusal messages {cases}");
    println!("refusal fragments {fragments}");
}
