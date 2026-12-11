//! Laser v2 stratified ANF `TypedIR`, Hazelnut total elaboration, 3-level privilege lattice,
//! Tier-0 Laws 1–6 checker, and Bradley–Manna–Sipma `forall` decidability linter.
//!
//! @ref LLP 0011.000#3-canonical-typedir--hazelnut-total-elaboration — TypedIR crate

pub mod elaborate;
mod elaborate_expr;
pub mod ir;
pub mod laws;
pub mod types;

pub use elaborate::elaborate_source;
pub use ir::*;
pub use laws::{check_tier0, summarize_locks_map};
pub use types::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_slab_scan_and_computes_ibsl_layout() {
        let src = r#"slab MessageRow {
  id: u64
  channel_id: u32
  score: f64
  author_off: u32
  author_len: u32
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
"#;
        let m = elaborate_source("slab_scan", src);
        assert!(!m.has_errors(), "unexpected diags: {:?}", m.diagnostics);
        let row = &m.records[0];
        // id: 0..8, channel_id: 8..12, score: 16..24, author_off: 24..28, author_len: 28..32 -> 32B (8B-aligned)
        assert_eq!(row.size, 32);
        assert_eq!(row.align, 8);
        assert_eq!(row.fields[2].offset, 16);
    }

    #[test]
    fn enforces_laws_1_to_6_and_bms_linter_in_one_pass() {
        let bad = r#"record BadViewHolder {
  escaped: Slice[u8]
}

fn bad_view_return(in x: Slice[u8]) -> Slice[u8] {
  return x
}

fn bad_no_gc(inout vm: IbexRealm, move raw: Own[ByteBuf], inout alloc: AllocCap) -> HostArenaLease
  facets: no_gc
{
  return lease_arena(inout vm, move raw, inout alloc)
}

fn bad_bms(in a: Slice[u32], in n: u32) -> bool
  requires: forall i where (0 <= i) && (i + 1 < n) => a.at(i) <= a.at(i + 1)
{
  return true
}

fn bad_linear_leak(move f: FrameBuffer[u64]) -> u32 {
  return 0
}
"#;
        let m = elaborate_source("bad_laws", bad);
        let codes: Vec<&str> = m.diagnostics.iter().map(|d| d.code).collect();
        assert!(codes.contains(&"LSR1001"), "missing Law 1/2 escaped view: {codes:?}");
        assert!(codes.contains(&"LSR1002"), "missing Law 1a missing project root: {codes:?}");
        assert!(codes.contains(&"LSR1006"), "missing Law 3 no_gc calling may_gc: {codes:?}");
        assert!(codes.contains(&"LSR2012"), "missing BMS guard arith: {codes:?}");
        assert!(codes.contains(&"LSR2014"), "missing BMS body a[i+1]: {codes:?}");
        assert!(codes.contains(&"LSR1005"), "missing Law 4 linear leak: {codes:?}");
    }

    #[test]
    fn enforces_named_args_and_catches_swapped_labels() {
        let src = r#"fn target(in a: u32, in b: u32) -> u32 {
  return a + b
}

fn caller() -> u32 {
  let x = target(1, 2)
  let y = target(b: 1, a: 2)
  return x + y
}
"#;
        let m = elaborate_source("named", src);
        let codes: Vec<&str> = m.diagnostics.iter().map(|d| d.code).collect();
        assert!(codes.contains(&"LSR0108"), "expected missing named arg: {codes:?}");
        assert!(codes.contains(&"LSR0109"), "expected swapped named arg: {codes:?}");
    }
}
