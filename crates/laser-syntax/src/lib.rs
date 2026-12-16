//! Laser v2 canonical Beam syntax crate: lexer, lossless CST, LL(1) parser, and zero-knob formatter.
//!
//! @ref LLP 0011.000#2-locked-canonical-beam-grammar-ll1-lossless-cst — Beam syntax

pub mod ast;
pub mod compact;
pub mod fmt;
pub mod lexer;
pub mod parser;
mod parser_stmt;

pub use ast::*;
pub use fmt::format_source;
pub use lexer::{lex, Span, Token, TokenKind};
pub use parser::{parse, ParseOutput};

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_BEAM: &str = r#"use std.seam.{SlabView, SharedBytes}

slab MessageRow {
  id: u64
  channel_id: u32
  score: f64
}

record Span {
  off: u32
  len: u32
}

sum ParseRes {
  NeedMore(scanned: u32)
  Complete(head: Span)
  Invalid(code: u32)
}

pub fn filter_messages(
  in slab: SlabView[MessageRow],
  in channel: u32,
  in min_score: f64,
  out out_ids: Slice[u64],
) -> u32
  facets: fuel, no_gc
  certify: no_alloc, bounds_eliminated, no_trap
  requires: out_ids.len >= slab.len
  ensures: result <= slab.len
{
  var count: u32 = 0
  for i in 0 .. slab.len {
    invariant count <= i
    let row = slab.at(i)
    if (row.channel_id == channel) && (row.score >= min_score) {
      out_ids.set(count, row.id)
      count += 1
    }
  }
  return count
}

pub fn parse_demo(in rx_buf: Slice[u8], in filled: u32) -> ParseRes
  facets: fuel, no_gc
  requires: filled <= rx_buf.len
  ensures: when result is ParseRes.Complete(h) => (h.off + h.len <= filled)
{
  let updated: u32 = with v = try node_view(inout pool, h) {
    v.weight += 1
    give v.weight
  }
  if (filled >= 4) && rx_buf.eq_at(0, b"\r\n\r\n") {
    return ParseRes.Complete(head: Span(off: 0, len: updated))
  }
  tailcall op_next(inout vm:, in cage:, pc: pc + 4, fp:, dst: 0, lhs: 0, rhs: 0)
}
"#;

    #[test]
    fn lossless_cst_roundtrip_and_idempotent_fmt() {
        let out = parse(SAMPLE_BEAM);
        assert!(out.errors.is_empty(), "unexpected errors: {:?}", out.errors);
        assert_eq!(out.cst.text(SAMPLE_BEAM), SAMPLE_BEAM);
        assert_eq!(out.ast.items.len(), 6);

        let f1 = format_source(SAMPLE_BEAM).expect("fmt1");
        let f2 = format_source(&f1).expect("fmt2");
        assert_eq!(f1, f2, "formatter must be strictly idempotent");
        let reparsed = parse(&f1);
        assert!(reparsed.errors.is_empty(), "reparsed errors: {:?}", reparsed.errors);
    }

    #[test]
    fn rejects_wildcard_imports_and_mixed_precedence_in_one_pass() {
        let bad = r#"use std.seam.*

fn bad(in a: u32, in b: u32) -> bool {
  return a == b && a < b
}
"#;
        let out = parse(bad);
        assert_eq!(out.cst.text(bad), bad, "CST stays lossless even on errors");
        let codes: Vec<&str> = out.errors.iter().map(|e| e.code).collect();
        assert!(codes.contains(&"LSR0004"), "expected wildcard error, got {codes:?}");
        assert!(codes.contains(&"LSR0010"), "expected mixed-precedence error, got {codes:?}");
    }

    #[test]
    fn fmt_preserves_comments_hex_bytes_trailing_and_eof_and_is_idempotent_across_all_repo_lsr() {
        // 1. Adversarial comment torture test: file header, doc comment, trailing comments on
        //    items/fields/variants/params/clauses/invariants/stmts/match arms, comments inside
        //    2-param list and call args, empty block comment, hex literals, b'\0', b'\xff', EOF!
        let torture = concat!("// File header comment   ", r#"
// @ref LLP 0032.000#1-summary — torture test

// Doc comment on const
const MASK: u64 = 0x8080_8080_8080_8080 // trailing const comment

// Record doc
record Pair { // brace trailing
  // Field a doc
  a: u32 // trailing field a
  b: u8
  // Dangling record comment
} // after record

sum Choice {
  // Variant 0 doc
  One(x: u32) // trailing variant
  // Variant 1 doc
  None
}

@export_abi // attr trailing
// Comment between attr and fn
pub fn demo(
  // param 1 doc
  in buf: Slice[u8], // trailing param 1
  in n: u32, // trailing param 2
) -> u32
  // before facets
  facets: fuel, no_gc // trailing facets
  // before requires
  requires: n <= buf.len // trailing requires
{
  // inside fn start
  var acc: u32 = 0 // trailing binding
  for i in 0 .. n {
    // before invariant
    invariant acc <= i // trailing invariant
    let b: u8 = buf.at(i)
    if (b == b'\0') || (b == b'\xff') {
      // empty-ish branch comment
      acc = acc +% 1
    } else {
      // dangling only comment in else
    }
  }
  let p = Pair(
    // arg 1 comment
    a: acc, // trailing arg 1
    b: b'\0',
  )
  match Choice.One(x: p.a) {
    // arm 1
    Choice.One(v) => {
      return v
    } // after arm 1
    _ => {
      return 0
    }
    // dangling match comment
  }
}
// EOF comment without trailing newline"#);

        let f1 = format_source(torture).expect("torture fmt1");
        let f2 = format_source(&f1).expect("torture fmt2");
        assert_eq!(f1, f2, "torture fmt must be strictly idempotent");
        assert!(f1.contains("0x8080_8080_8080_8080"), "hex literal must be preserved:\n{f1}");
        assert!(f1.contains("b'\\0'"), "b'\\0' must be preserved:\n{f1}");
        assert!(f1.contains("b'\\xff'"), "b'\\xff' must be preserved:\n{f1}");
        assert!(f1.contains("// EOF comment without trailing newline"), "EOF comment preserved:\n{f1}");
        assert!(f1.contains("// trailing param 1"), "param comment preserved:\n{f1}");
        assert!(f1.contains("// arg 1 comment"), "call arg comment preserved:\n{f1}");

        // 2. Every single `.lsr` file in the repository (`examples/`, `std/`, `targets/`) MUST
        //    pass self-verifying `format_source` (0 parse errors, exact comment multiset, idempotent)!
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let mut checked = 0usize;
        for rel in [
            "examples/http_head.lsr",
            "examples/slab_scan.lsr",
            "std/fmt_bytes.lsr",
            "std/sha256.lsr",
            "std/utf8.lsr",
            "targets/target_a0_link/a0_kernel.lsr",
            "targets/target_a1_seam/laser/ascii_simd.lsr",
            "targets/target_a1_seam/laser/ibsl_v1.lsr",
            "targets/target_a1_seam/laser/seam_tokens.lsr",
            "targets/target_a2_ibc/laser/ibc_cfg.lsr",
            "targets/target_a2_ibc/laser/ibc_decode.lsr",
            "targets/target_a2_ibc/laser/ibc_header.lsr",
            "targets/target_a2_ibc/laser/ibc_manifest.lsr",
            "targets/target_a2_ibc/laser/ibc_types.lsr",
            "targets/target_a2_ibc/laser/ibc_upvals.lsr",
            "targets/target_a3_dispatch/laser/dispatch_arith_laser.lsr",
            "targets/target_a4_vm_simd/laser/vm_simd.lsr",
            "targets/target_b_edge_router/laser/conn_machine.lsr",
            "targets/target_b_edge_router/laser/http1_parse.lsr",
            "targets/target_b_edge_router/laser/webhook_json.lsr",
            "targets/target_c_exact_drawer/laser/caltrain_map.lsr",
            "targets/target_d_levenshtein/laser/levenshtein_wf.lsr",
            "targets/target_d_levenshtein/laser/levenshtein_myers.lsr",
        ] {
            let src = std::fs::read_to_string(root.join(rel)).unwrap();
            let formatted = format_source(&src)
                .unwrap_or_else(|e| panic!("format_source failed on {rel}: {e:?}"));
            let again = format_source(&formatted)
                .unwrap_or_else(|e| panic!("second pass failed on {rel}: {e:?}"));
            assert_eq!(formatted, again, "non-idempotent on {rel}");
            checked += 1;
        }
        assert_eq!(checked, 23);
    }
}
