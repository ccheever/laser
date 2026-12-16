// Generated Rust ABI and the unmodified Rust oracle are both in scratch.
include!("native/fx.rs");
#[path = "overlay/game/fx/src/ct.rs"]
mod ct;
#[path = "overlay/game/fx/src/constant_text.rs"]
mod declared;
mod reference;
extern crate self as exact_game_fx;
pub mod text_abi {
    pub use crate::ffi::{fx_compact, fx_text};
}
#[path = "overlay/game/fx/src/minify.rs"]
mod runtime;
use std::panic::catch_unwind;

fn next(seed: &mut u64) -> usize {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    (*seed >> 32) as usize
}

fn main() {
    // Limit failures are expected for some short buffers and invalid prefixes.
    // Restore the panic hook before reporting any mismatch.
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let tokens = [
        "",
        " ",
        "  ",
        "\n\r\t",
        "\u{b}",
        "\u{c}",
        "+ +",
        "- -",
        "| |",
        "& &",
        "< <",
        "> >",
        "/ /",
        "dimensions",
        "start_phase",
        "quotient",
        "phase_borrow",
        "velocity",
        "fraction",
        "_fraction",
        "q",
        "é",
        "日",
        "🌱",
        "0AZaz9_",
        "{}",
        "()",
        ",",
        "x",
        "1.0",
        "fn",
        "//",
        "\0",
        "\n\t ",
    ];
    let mut seed = 0x5eed_2026_d15c_a11e;
    let (mut count, mut bad_text, mut short) = (0, 0, 0);
    let invalid: &[&[u8]] = &[
        &[0x80],
        &[0xc0, 0x80],
        &[0xed, 0xa0, 0x80],
        &[0xf4, 0x90, 0x80, 0x80],
        &[0xff],
        &[0xe2, 0x82],
        &[0xf0, 0x90, 0x80],
    ];
    let mut bad_compact = 0;
    let mut input = String::with_capacity(256);
    for i in 0..1_000_000 {
        input.clear();
        for _ in 0..next(&mut seed) % 20 {
            input.push_str(tokens[next(&mut seed) % tokens.len()]);
        }
        if i % 127 == 0 {
            input.push((next(&mut seed) % 128) as u8 as char);
        }
        if i % 251 == 0 {
            while input.len() < 256 {
                input.push('A');
            }
        }
        let shorten = next(&mut seed) & 1 == 0;
        if i % 20 == 0 {
            let mut raw = input.as_bytes().to_vec();
            raw.extend(invalid[(i / 20) % invalid.len()]);
            let mut out = [0xa5; 264];
            let got = ffi::fx_compact(&raw, shorten, &mut out);
            if std::str::from_utf8(&raw).is_ok() || got != Ok(u64::MAX) || out != [0xa5; 264] {
                std::panic::set_hook(hook);
                panic!("invalid UTF-8 compact mismatch at {i}, input={raw:?}, got {got:?}");
            }
            bad_compact += 1;
        }
        let expected = reference::compact::<256>(&input, shorten);
        assert_eq!(
            declared::compact::<256>(&input, shorten),
            expected,
            "const compact {i}"
        );
        if runtime::compact::<256>(&input, shorten) != expected {
            std::panic::set_hook(hook);
            panic!("runtime compact mismatch at {i}, shorten={shorten}, input={input:?}");
        }
        let mut bytes = [0xa5; 256];
        let result = ffi::fx_compact(input.as_bytes(), shorten, &mut bytes);
        if result != Ok(expected.1 as u64) || bytes != expected.0 {
            std::panic::set_hook(hook);
            panic!("compact mismatch at {i}, shorten={shorten}, input={input:?}, got {result:?} {bytes:?}, expected {expected:?}");
        }
        if i % 257 == 0 {
            let trial = catch_unwind(|| reference::compact::<7>(&input, shorten));
            let declaration = catch_unwind(|| declared::compact::<7>(&input, shorten));
            assert_eq!(
                declaration.ok(),
                trial.as_ref().ok().copied(),
                "const compact limit {i}"
            );
            let actual = catch_unwind(|| runtime::compact::<7>(&input, shorten));
            if actual.ok() != trial.as_ref().ok().copied() {
                std::panic::set_hook(hook);
                panic!("runtime compact limit mismatch at {i}, shorten={shorten}, input={input:?}");
            }
            let mut small = [0; 7];
            let got = ffi::fx_compact(input.as_bytes(), shorten, &mut small);
            let ok = match trial {
                Ok((buf, n)) => got == Ok(n as u64) && small == buf,
                Err(_) => {
                    short += 1;
                    got == Ok(u64::MAX - 1)
                }
            };
            if !ok {
                std::panic::set_hook(hook);
                panic!("short output mismatch at {i}, input={input:?}, shorten={shorten}");
            }
        }
        let mut prefix = expected;
        if i % 37 == 0 {
            prefix.1 = (next(&mut seed) % 256) + 1;
            prefix.0[prefix.1 - 1] = (i / 37) as u8;
        }
        if i % 563 == 0 {
            prefix.1 = 257;
        }
        let answer = catch_unwind(|| reference::text(&prefix));
        let declaration = catch_unwind(|| declared::text(&prefix));
        assert_eq!(
            declaration.ok(),
            answer.as_ref().ok().copied(),
            "const text {i}"
        );
        let actual = catch_unwind(|| runtime::text(&prefix));
        if actual.ok() != answer.as_ref().ok().copied() {
            std::panic::set_hook(hook);
            panic!("runtime prefix mismatch at {i}, packed={prefix:?}");
        }
        let valid = ffi::fx_text(&prefix.0, prefix.1 as u32);
        if valid != Ok(answer.is_ok())
            || answer.is_ok_and(|s| s.as_bytes() != &prefix.0[..prefix.1])
        {
            std::panic::set_hook(hook);
            panic!("text mismatch at {i}, packed={prefix:?}, got {valid:?}");
        }
        bad_text += (valid == Ok(false)) as usize;
        count += 1;
    }
    std::panic::set_hook(hook);
    println!("{count} {short} {bad_text} {bad_compact}");
}
