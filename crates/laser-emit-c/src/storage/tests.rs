//! @ref LLP 0049.009.000#panel-resolution — exercise the real export
//! signatures and distinguish loss of precision from invalid permission.
use super::*;
const INDEX: &str = include_str!("../../../../examples/crossing/storage/index.lsrk");
const KERNELS: &str = include_str!("../../../../examples/crossing/storage/kernels.lsrk");

fn provider() -> laser_ir::IrModule {
    let (beam, _) = laser_syntax::compact::lower_selection(KERNELS).unwrap();
    let m = laser_ir::elaborate_k("kernels", &beam, &[], None).0;
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    m
}

fn reject(m: &laser_ir::IrModule, source: &str, reason: &str) {
    let err = lower(m, source).err().expect("unexpected storage approval");
    assert!(err.contains(reason), "{reason}: {err}");
}

#[test]
fn actual_exports_and_projected_borrows() {
    let m = provider();
    let b = lower(&m, INDEX).unwrap();
    assert_eq!(b.exports.len(), 15);
    assert!(b.c.contains("laser_mix("));
    assert!(b.c.contains("laser_digest("));
    for (before, after, reason) in [
        ("kernels.lsrk", "different.lsrk", "expected sibling"),
        ("import clear,", "import clear bogus", "expected a comma"),
        (
            "import clear,",
            "import clear, clear,",
            "duplicate imported",
        ),
        ("idx_init", "static_assert", "unique prefixed"),
        (
            "if s.live: return 2",
            "if s.live: return 2\n  if s.live: return 3",
            "redundant occupancy",
        ),
        ("import clear", "import merge_valid", "missing public ABI"),
        ("edit bins:s.data)", "bins:s.data)", "expected edit bins"),
        ("n==0", "n==4294967296", "literal exceeds u32"),
        ("capacity:s.n", "capacity:s.used", "expected Word(32)"),
        ("capacity:s.n", "n:s.n", "expected capacity"),
        (
            "edit order:s.order",
            "edit order:s.data",
            "overlapping edit",
        ),
        (
            "edit bins:s.data)",
            "edit bins:s.missing)",
            "unknown storage field",
        ),
        ("idx_feed(edit s", "idx_feed(s", "cannot edit read-only"),
        ("n:u32)->u64:", "n:u64)->u64:", "capacity must be u32"),
        ("2*n", "0*n", "invalid or duplicate"),
        ("2*n", "4294967296*n", "invalid or duplicate"),
        (
            "edit src:src,cancel:)",
            "edit src:scratch,cancel:)",
            "overlapping edit",
        ),
    ] {
        let variant = INDEX.replacen(before, after, 1);
        assert_ne!(variant, INDEX);
        reject(&m, &variant, reason);
    }
    let read =
        "\npub fn read_slot(s:Index,seed:u64)->u64:\n  let r=idx_digest(s:,seed:)\n  return r\n";
    lower(&m, &format!("{INDEX}{read}")).unwrap();
    reject(
        &m,
        &format!(
            "{INDEX}{}",
            read.replace("idx_digest(s:,seed:)", "idx_drop(edit s:)")
        ),
        "read-only",
    );
}

#[test]
fn complete_token_paths() {
    let m = provider();
    for (before, after, reason) in [
        ("  if not src.live: return 0\n", "", "expected src live"),
        ("  if dst.live: return 0\n", "", "expected dst empty"),
        ("  dst.put(held)\n", "", "unconsumed storage token"),
        (
            "  dst.put(held)",
            "  dst.put(held)\n  src.put(held)",
            "consumed token",
        ),
        (
            "  dst.put(held)",
            "  let again=src.take()",
            "expected src live",
        ),
        ("  dst.put(held)", "  if src.live: return 2", "resolve held"),
        (
            "  dst.put(held)",
            "  let x=idx_drop(edit s:src)",
            "resolve held",
        ),
        ("  dst.put(held)", "  src.release()", "resolve held"),
        (
            "    src.put(held)",
            "    return 0\n    src.put(held)",
            "statement after return",
        ),
        (
            "  let held=src.take()",
            "  let held=src.data.take()",
            "expected storage operation",
        ),
    ] {
        reject(&m, &INDEX.replacen(before, after, 1), reason)
    }
}

const WRAP: &str = "
pub fn extra_move(edit a:Index,edit b:Index,k:u32)->u64:
  let x=idx_transfer(edit dst:b,edit src:a,cancel:k)
  return x
";
#[test]
fn nested_swapped_actuals_and_one_shot_status() {
    let m = provider();
    let via = INDEX
        .replace("pub fn idx_handoff", &format!("{WRAP}\npub fn idx_handoff"))
        .replace(
            "idx_transfer(edit dst:scratch,edit src:src,cancel:)",
            "extra_move(edit a:src,edit b:scratch,k:cancel)",
        );
    lower(&m, &via).unwrap();
    reject(
        &m,
        &via.replace("a:src,edit b:scratch", "a:scratch,edit b:src"),
        "expected scratch live",
    );
    for (from, to, err) in [
        (
            "if moved!=1: return moved",
            "src.release()",
            "test moved immediately",
        ),
        (
            "if moved!=1: return moved",
            "if cancel==0: return 3",
            "test moved immediately",
        ),
        (
            "if moved!=1: return moved",
            "return 0\n  if moved!=1: return moved",
            "statement after return",
        ),
        (
            "if r!=1: return r\n  src.release()",
            "if r!=1:\n    src.release()\n    return r\n  src.release()",
            "expected scratch live",
        ),
        ("    return 3", "    return 1", "expected scratch live"),
        (
            "if moved!=1: return moved",
            "if moved!=1: return moved\n  scratch.release()\n  if moved!=1: return 0",
            "expected scratch live",
        ),
    ] {
        reject(&m, &via.replace(from, to), err)
    }
}

#[test]
fn preserve_is_relative_to_callee_entry() {
    let m = provider();
    let src = format!(
        "{INDEX}
pub fn keep_slot(edit s:Index)->u64:
  return 9

pub fn wrap_slot(edit s:Index)->u64:
  if not s.live: return 0
  s.release()
  let kept=keep_slot(edit s:)
  return kept

pub fn try_slot(edit s:Index)->u64:
  if not s.live: return 0
  let x=wrap_slot(edit s:)
  if x!=9: return 2
  s.release()
  return x
"
    );
    reject(&m, &src, "expected s live");
    lower(
        &m,
        &src.replacen("  s.release()\n  let kept", "  let kept", 1),
    )
    .unwrap();
    assert!(Values::Except(2).overlaps(Values::Except(1)));
    assert!(!Values::Except(2).overlaps(Values::Only(2)));
}

#[test]
fn postconditions_survive_extraction_only_with_agreement() {
    let m = provider();
    let code = format!(
        "{INDEX}
pub fn move_again(edit dst:Index,edit tmp:Index,edit src:Index,x:u32)->u64:
  let r=idx_handoff(edit dst:,edit scratch:tmp,edit src:,cancel:x)
  if r!=1: return r
  let saved=dst.take()
  tmp.put(saved)
  return 1
"
    );
    lower(&m, &code).unwrap();
    reject(
        &m,
        &code.replace(
            "if r!=1: return r\n  let saved=dst",
            "if r==1: return r\n  let saved=dst",
        ),
        "expected dst live",
    );
    let dup = format!(
        "{INDEX}
pub fn read_both(x:Index,y:Index)->u64:
  return 1

pub fn call_both(x:Index)->u64:
  let r=read_both(x:,y:x)
  return r
"
    );
    reject(&m, &dup, "whole slot");
}

// Compare all 36 two-exit status/effect combinations with an independent
// concrete model. The caller starts live and needs live on the zero edge.
#[test]
fn both_origins_of_the_same_status_matter() {
    let m = provider();
    let mut approved = 0;
    for a in 0..3 {
        for b in 0..3 {
            for drop_first in [false, true] {
                for drop_second in [false, true] {
                    let code = format!(
                        r#"from "kernels.lsrk" import mix
storage Cell(size:u32):
  words: Buffer[u64,size]

pub fn maybe_drop(edit s:Cell,k:u32)->u64:
  if not s.live: return 7
  if k==1:
    {}return {a}
  {}return {b}

pub fn try_use(edit s:Cell,k:u32)->u64:
  if not s.live: return 7
  let r=maybe_drop(edit s:,k:)
  if r!=0: return r
  s.release()
  return 0
"#,
                        if drop_first { "s.release()\n    " } else { "" },
                        if drop_second { "s.release()\n  " } else { "" }
                    );
                    let expect =
                        (a == 0 || b == 0) && !(drop_first && a == 0 || drop_second && b == 0);
                    let got = lower(&m, &code);
                    assert_eq!(expect, got.is_ok(), "{code} {:?}", got.err());
                    approved += usize::from(expect);
                }
            }
        }
    }
    assert_eq!(approved, 9);
}
