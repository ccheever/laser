// @ref LLP 0038#state-and-lookahead — bind symbol names to pinned class values.
// Zero denotes an absent token. Fail if a table revision outgrows the field.
use exact_text_tables::{LineBreakClass::*, UNICODE_VERSION};
use std::fmt::Write;

include!("scripts_table.rs.in");

fn main() {
    assert_eq!(UNICODE_VERSION, "18.0.0");
    let classes = [
        AI, AK, AL, AP, AS, B2, BA, BB, BK, CB, CJ, CL, CM, CP, CR, EB, EM, EX, GL, H2, H3, HH, HL,
        HY, ID, IN, IS, JL, JT, JV, LF, NL, NS, NU, OP, PO, PR, QU, RI, SA, SG, SP, SY, VF, VI, WJ,
        XX, ZW, ZWJ,
    ];
    assert!(classes.len() < 64);
    check_script_table();
    let mut src = String::new();
    for (i, class) in classes.into_iter().enumerate() {
        assert_eq!(class as usize, i);
        writeln!(src, "const {class:?}: u32={}", i + 1).unwrap();
    }
    // @ref LLP 0038#css-break-kinds — use the same declarations on both sides.
    macro_rules! css_words {
        ($($name:ident = $value:literal;)*) => {{
            $(writeln!(src, "const {}: u32={}", stringify!($name), $value).unwrap();)*
        }};
    }
    include!("css_words.rs.in");
    // @ref LLP 0038#paint-positions — K uses unique names across the groups.
    macro_rules! paint_words {
        ($($group:ident { $($name:ident = $value:literal;)* })*) => {{
            $(css_words! { $($name = $value;)* })*
        }};
    }
    include!("paint_words.rs.in");
    macro_rules! paragraph_words {
        ($($name:ident = $value:literal;)*) => {{
            $(writeln!(src, "const {}: u32={}", stringify!($name), $value).unwrap();)*
        }};
    }
    include!("paragraph_words.rs.in");
    include!("fit_words.rs.in");
    include!("geometry_words.rs.in");
    include!("scan_words.rs.in");
    include!("boxes_rect_words.rs.in");
    include!("boxes_observe_words.rs.in");
    include!("order_words.rs.in");
    include!("sequence_words.rs.in");
    include!("embedding_words.rs.in");
    include!("batch_words.rs.in");
    include!("shaping_words.rs.in");
    include!("itemizer_words.rs.in");
    include!("script_words.rs.in");
    include!("white_words.rs.in");
    {
        use exact_text_tables::BidiClass::*;
        let classes = [
            AL, AN, B, BN, CS, EN, ES, ET, FSI, L, LRE, LRI, LRO, NSM, ON, PDF,
            PDI, R, RLE, RLI, RLO, S, WS,
        ];
        for (i, class) in classes.into_iter().enumerate() {
            assert_eq!(class as usize, i);
            writeln!(src, "const BC_{class:?}: u32={i}").unwrap();
        }
    }
    dictionary(&mut src);
    script_table(&mut src);
    src.push_str(include_str!("kernel.lsrk.in"));
    src.push_str(include_str!("paragraph.lsrk.in"));
    src.push_str(include_str!("fit.lsrk.in"));
    src.push_str(include_str!("scan.lsrk.in"));
    src.push_str(include_str!("refit.lsrk.in"));
    src.push_str(include_str!("geometry.lsrk.in"));
    src.push_str(include_str!("glyphs.lsrk.in"));
    src.push_str(include_str!("cache_policy/kernel.lsrk"));
    src.push('\n');
    src.push_str(include_str!("cache.lsrk.in"));
    src.push('\n');
    src.push_str(include_str!("emission.lsrk.in"));
    src.push_str(include_str!("cells.lsrk.in"));
    src.push_str(include_str!("boxes.lsrk.in"));
    src.push_str(include_str!("rectangles.lsrk.in"));
    src.push_str(include_str!("observe.lsrk.in"));
    src.push_str(include_str!("revisit.lsrk.in"));
    src.push_str(include_str!("order.lsrk.in"));
    src.push_str(include_str!("sequence.lsrk.in"));
    src.push_str(include_str!("embedding.lsrk.in"));
    src.push_str(include_str!("grouping.lsrk.in"));
    src.push_str(include_str!("batch.lsrk.in"));
    src.push_str(include_str!("left.lsrk.in"));
    src.push_str(include_str!("left_ascii.lsrk.in"));
    src.push_str(include_str!("restarts.lsrk.in"));
    src.push_str(include_str!("publish.lsrk.in"));
    src.push_str(include_str!("shaping.lsrk.in"));
    src.push_str(include_str!("scripts.lsrk.in"));
    src.push_str(include_str!("fallback.lsrk.in"));
    src.push_str(include_str!("edges.lsrk.in"));
    src.push_str(include_str!("itemizer.lsrk.in"));
    src.push_str(include_str!("font_cut/kernel.lsrk"));
    src.push('\n');
    src.push_str(include_str!("replies.lsrk.in"));
    src.push_str(include_str!("scripts_stack.lsrk.in"));
    src.push_str(include_str!("intrinsic.lsrk.in"));
    src.push_str(include_str!("white.lsrk.in"));
    src.push_str(include_str!("white_prepare.lsrk.in"));
    src.push_str(include_str!("white_stream.lsrk.in"));
    src.push_str(include_str!("white_headers.lsrk.in"));
    src.push_str(include_str!("white_normal.lsrk.in"));
    src.push_str(include_str!("white_window.lsrk.in"));
    std::fs::write(std::env::args_os().nth(1).unwrap(), src).unwrap();
}

// @ref LLP 0038#language-runs — specialize the pinned SA predicate by UTF-8
// prefix. The low six bits select one continuation byte in a 64-bit mask.
fn dictionary(src: &mut String) {
    let mut masks = std::collections::BTreeMap::<u32, u64>::new();
    for ch in (0..0x110000).filter_map(char::from_u32) {
        if exact_text_tables::line_break_class(ch) == SA {
            assert!(matches!(ch.len_utf8(), 3 | 4));
            let mut bytes = [0; 4];
            ch.encode_utf8(&mut bytes[4 - ch.len_utf8()..]);
            // Keep the lead-byte filter and Unicode data in lockstep.
            assert!(matches!(
                (ch.len_utf8(), bytes[4 - ch.len_utf8()]),
                (3, 0xe0 | 0xe1 | 0xea) | (4, 0xf0)
            ));
            let key = u32::from_be_bytes(bytes);
            *masks.entry(key >> 8).or_default() |= 1u64 << (key & 63);
        }
    }
    // Group prefixes by their leading bytes. A group spans at most
    // 64 consecutive prefixes because its last byte is a continuation.
    let mut table = Vec::new();
    writeln!(src, "fn sa_page(tail: u32) -> u32:\n\tfacets no_gc").unwrap();
    writeln!(src, "\tlet short=(tail>>8)&65535\n\tlet full=tail>>8").unwrap();
    while let Some((&lo, _)) = masks.first_key_value() {
        let hi = *masks.range(lo..=(lo | 63)).next_back().unwrap().0;
        let key = if lo <= 65535 { "short" } else { "full" };
        let base = table.len() / 8;
        writeln!(
            src,
            "\tif {key}>=0x{lo:x} and {key}<=0x{hi:x}: return ({key}-%0x{lo:x})+%{base}"
        )
        .unwrap();
        for prefix in lo..=hi {
            table.extend_from_slice(&masks.remove(&prefix).unwrap_or_default().to_le_bytes());
        }
    }
    let beyond = u32::try_from(table.len()).unwrap() / 8;
    writeln!(src, "\treturn {beyond}\n").unwrap();
    src.push_str("const SA_MASKS: Slice[u8]=b\"");
    for b in table {
        write!(src, "\\x{b:02x}").unwrap();
    }
    src.push_str("\"\n");
}

// @ref LLP 0038#ordered-script-selection — refuse a stale bound
// before emitting K or running a layout on new tables.
fn check_script_table() {
    use exact_text_tables::{Script, script_extensions};
    mod bounds {
        macro_rules! paragraph_words {
            ($($name:ident = $value:literal;)*) => {
                $(#[allow(dead_code)] pub(super) const $name:usize=$value;)*
            };
        }
        include!("script_words.rs.in");
    }
    use bounds::{SCR_LAST, SCR_LIMIT};
    let mut limit = 0;
    for ch in char::MIN..=char::MAX {
        let mut count = 0;
        for &s in script_extensions(ch) {
            if !matches!(s, Script::Inherited | Script::Common | Script::Unknown) {
                assert!((s as usize) < SCR_LAST);
                count += 1;
            }
        }
        limit = limit.max(count);
    }
    assert_eq!(limit, SCR_LIMIT, "update the script choice bound");
}
