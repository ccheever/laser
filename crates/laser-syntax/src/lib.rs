//! Laser v2 canonical Beam syntax crate: lexer, lossless CST, LL(1) parser, and zero-knob formatter.
//!
//! @ref LLP 0011.000#2-locked-canonical-beam-grammar-ll1-lossless-cst — Beam syntax

pub mod ast;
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
}
