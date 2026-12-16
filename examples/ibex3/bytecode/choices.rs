//! @ref LLP 0046.025#decision-test — identical input per placement.
use super::*;

#[path = "both/decode.rs"]
pub(super) mod both;
#[path = "earlyboth/decode.rs"]
pub(super) mod earlyboth;
#[path = "earlyport/decode.rs"]
pub(super) mod earlyport;
#[path = "earlyrest/decode.rs"]
pub(super) mod earlyrest;
#[path = "earlywidth/decode.rs"]
pub(super) mod earlywidth;
#[path = "late/decode.rs"]
pub(super) mod late;
#[path = "port/decode.rs"]
pub(super) mod port;
#[path = "rest/decode.rs"]
pub(super) mod rest;
#[path = "retained/decode.rs"]
pub(super) mod retained;
#[path = "same/decode.rs"]
pub(super) mod same;
#[path = "selected/decode.rs"]
pub(super) mod selected;
#[path = "sourcebits/decode.rs"]
pub(super) mod sourcebits;
#[path = "split/decode.rs"]
pub(super) mod split;
#[path = "width/decode.rs"]
pub(super) mod width;

pub(super) fn verify(code: &[u8], want: CacheUse) {
    for result in [
        consume!(same, code),
        consume!(selected, code),
        consume!(sourcebits, code),
        consume!(retained, code),
        consume!(split, code),
        consume!(late, code),
        consume!(port, code),
        consume!(width, code),
        consume!(rest, code),
        consume!(both, code),
        consume!(earlyport, code),
        consume!(earlywidth, code),
        consume!(earlyrest, code),
        consume!(earlyboth, code),
    ] {
        assert_eq!(result, want, "{code:02x?}");
    }
}

pub(super) fn measure(action: &str, name: &str, codes: &[&[u8]], rows: &[Vec<DecodedInst>]) {
    macro_rules! walk {
        ($m:ident) => {
            || {
                for &code in black_box(codes) {
                    black_box(consume!($m, black_box(code)));
                }
            }
        };
    }
    macro_rules! pair {
        ($left:ident,$right:ident) => {
            pairs::pair(
                action,
                name,
                concat!(stringify!($left), "-", stringify!($right)),
                walk!($left),
                walk!($right),
            )
        };
    }
    // Same reusable, caller-owned 40-byte rows in both timed arms.
    let capacity = rows.iter().map(Vec::len).max().unwrap();
    if action == "memory" {
        println!(
            "storage {name} rows {capacity} bytes_per_arm {}",
            capacity * size_of::<k::Instruction>()
        );
    }
    macro_rules! batch {
        ($m:ident) => {{
            let mut left = vec![k::Instruction::default(); capacity];
            let mut right = vec![$m::Instruction::default(); capacity];
            pairs::pair(
                action,
                name,
                concat!("rows-", stringify!($m)),
                || {
                    for &code in black_box(codes) {
                        let b = flat::all(code, &mut left);
                        assert_eq!(b.status, 0);
                        black_box(&left[..b.count as usize]);
                    }
                },
                || {
                    for &code in black_box(codes) {
                        let b = $m::decode_all(code, &mut right).unwrap();
                        assert_eq!(b.status, 0);
                        black_box(&right[..b.count as usize]);
                    }
                },
            );
        }};
    }
    batch!(port);
    batch!(width);
    batch!(rest);
    batch!(both);
    pair!(port, port);
    pair!(port, width);
    pair!(port, rest);
    pair!(port, both);
    pair!(width, both);
    pair!(rest, both);
    pair!(earlyport, earlywidth);
    pair!(earlyport, earlyrest);
    pair!(earlyport, earlyboth);
    pair!(earlyrest, rest);
    pair!(earlyboth, both);
    pair!(same, selected);
    pair!(selected, sourcebits);
    pair!(selected, retained);
    pair!(retained, split);
    pair!(split, late);
    pair!(same, late);
    pair!(selected, both);
    pair!(same, port);
    pair!(late, rest);
    let matched_walk = || {
        for &code in black_box(codes) {
            black_box(matched::<false>(black_box(code)));
        }
    };
    pairs::pair(action, name, "matched-same", matched_walk, walk!(same));
    pairs::pair(
        action,
        name,
        "matched-selected",
        matched_walk,
        walk!(selected),
    );
    pairs::pair(action, name, "matched-port", matched_walk, walk!(port));
    pairs::pair(action, name, "matched-width", matched_walk, walk!(width));
    pairs::pair(action, name, "matched-rest", matched_walk, walk!(rest));
    pairs::pair(action, name, "matched-both", matched_walk, walk!(both));
    pairs::pair(
        action,
        name,
        "matched-earlyrest",
        matched_walk,
        walk!(earlyrest),
    );
    pairs::pair(
        action,
        name,
        "matched-earlyboth",
        matched_walk,
        walk!(earlyboth),
    );
    pairs::pair(action, name, "matched-late", matched_walk, walk!(late));
    pairs::pair(
        action,
        name,
        "shipping-rest",
        || {
            for &code in black_box(codes) {
                black_box(shipping(black_box(code)));
            }
        },
        walk!(rest),
    );
    pairs::pair(
        action,
        name,
        "ready-rest",
        || {
            for (&code, insts) in black_box(codes).iter().zip(black_box(rows)) {
                black_box(distinct_inline_caches(black_box(code), black_box(insts)));
            }
        },
        walk!(rest),
    );
}
