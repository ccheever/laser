//! @ref LLP 0046.023#decision-test — same helper and same certificates.
use super::*;

#[path = "allsame/decode.rs"]
pub(super) mod allsame;
#[path = "allwords/decode.rs"]
pub(super) mod allwords;
#[path = "modular/cache_use.rs"]
mod modular;
#[path = "same/decode.rs"]
pub(super) mod same;
#[path = "selected/decode.rs"]
pub(super) mod selected;

pub(super) fn verify(code: &[u8], want: CacheUse) {
    for result in [
        consume!(same, code),
        consume!(allsame, code),
        consume!(selected, code),
        consume!(allwords, code),
        consume!(modular, code),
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
    pair!(selected, selected);
    pair!(same, selected);
    pair!(allsame, allwords);
    pair!(same, allsame);
    pair!(selected, allwords);
    pair!(modular, selected);
    pair!(placed, allwords);
    pair!(graph, modular);
    pairs::pair(
        action,
        name,
        "matched-selected",
        || {
            for &code in black_box(codes) {
                black_box(matched::<false>(black_box(code)));
            }
        },
        walk!(selected),
    );
    pairs::pair(
        action,
        name,
        "shipping-selected",
        || {
            for &code in black_box(codes) {
                black_box(shipping(black_box(code)));
            }
        },
        walk!(selected),
    );
    pairs::pair(
        action,
        name,
        "ready-selected",
        || {
            for (&code, insts) in black_box(codes).iter().zip(black_box(rows)) {
                black_box(distinct_inline_caches(black_box(code), black_box(insts)));
            }
        },
        walk!(selected),
    );
}
