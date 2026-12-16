//! @ref LLP 0046.022#decision-test — compile the same checked modules
//! as ordinary objects, private copies and experimental bitcode controls.
use super::*;

#[path = "copied/cache_use.rs"]
mod copied;
#[path = "forced/cache_use.rs"]
mod forced;
#[path = "hinted/cache_use.rs"]
mod hinted;
#[path = "hintedall/cache_use.rs"]
mod hintedall;
#[path = "joined/cache_use.rs"]
mod joined;
#[path = "joinedall/cache_use.rs"]
mod joinedall;
#[path = "plain/cache_use.rs"]
mod plain;
#[path = "split/cache_use.rs"]
mod split;
#[path = "splitall/cache_use.rs"]
mod splitall;

pub(super) fn verify(code: &[u8], want: CacheUse) {
    for result in [
        consume!(copied, code),
        consume!(plain, code),
        consume!(forced, code),
        consume!(split, code),
        consume!(joined, code),
        consume!(hinted, code),
        consume!(splitall, code),
        consume!(joinedall, code),
        consume!(hintedall, code),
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
    macro_rules! compare {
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
    compare!(copied, copied);
    compare!(graph, copied);
    compare!(lean, copied);
    compare!(plain, forced);
    compare!(copied, forced);
    compare!(split, joined);
    compare!(joined, hinted);
    compare!(hinted, copied);
    compare!(splitall, joinedall);
    compare!(joinedall, hintedall);
    compare!(hintedall, forced);
    pairs::pair(
        action,
        name,
        "matched-copied",
        || {
            for &code in black_box(codes) {
                black_box(matched::<false>(black_box(code)));
            }
        },
        walk!(copied),
    );
    pairs::pair(
        action,
        name,
        "shipping-copied",
        || {
            for &code in black_box(codes) {
                black_box(shipping(black_box(code)));
            }
        },
        walk!(copied),
    );
    pairs::pair(
        action,
        name,
        "ready-copied",
        || {
            for (&code, insts) in black_box(codes).iter().zip(black_box(rows)) {
                black_box(distinct_inline_caches(black_box(code), black_box(insts)));
            }
        },
        walk!(copied),
    );
}
