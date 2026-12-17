//! @ref LLP 0049.002#caller-review-revision — never link a mutation.
use super::{PAIR, SHORT, Trial, combined, lean, quote};

const CLIP: &str = include_str!("../splits/clipped.lsrk");

fn rejects(source: &str, mutation: Option<(&str, &str)>, n: u64, k: u64, extra: &str) {
    let t = Trial::new("caller-rejection");
    let body = quote(&t, &format!("{PAIR}\n{source}"), SHORT);
    let mut input = combined(&t, "clipped");
    assert!(input.starts_with(&body));
    if let Some((from, to)) = mutation {
        assert_eq!(input.matches(from).count(), 1);
        input = input.replace(from, to);
    }
    let proof = format!(
        "{input}{}{}{}
example : ¬ Direct.ConnectedTo (Split.spec true true) :=
  Reject.changed {n} {k} (by decide) (by decide +kernel)
",
        include_str!("Route.lean"),
        include_str!("Reject.lean"),
        extra
    );
    assert!(lean(&t, &proof, None).is_empty());
}

#[test]
#[ignore = "pinned Lean"]
fn changed_caller() {
    for (from, to, n, k, extra) in [
        (
            "left:left.take_mut(n)",
            "left:left",
            3,
            2,
            concat!(include_str!("Refute.lean"), include_str!("Missing.lean")),
        ),
        ("right:right.take_mut(n)", "right:right", 3, 1, ""),
        (
            "left:left.take_mut(n),edit right:right.take_mut(n)",
            "left:right.take_mut(n),edit right:left.take_mut(n)",
            4,
            2,
            "",
        ),
        (
            "if cut>as_u64(data.len)",
            "if as_u32(cut)>data.len",
            2,
            4294967297,
            "",
        ),
        ("return 2", "return 1", 1, 2, ""),
        (
            "  return pair_edit",
            "  if n==0: return 1\n  return pair_edit",
            2,
            2,
            "",
        ),
        (
            "  let k=",
            "  if cut==cut: return 1\n  let k=",
            2,
            1,
            "open Laser.Values Caller
example : ¬ Reaches Direct.caller := by
  rintro ⟨n,x,vs,_,call⟩
  by_cases h : n < (x 1).toNat <;>
    simp [Direct.caller,dispatch,seq,lt,len,Caller.get,branch,h,stop,lit,Caller.eq] at call\n",
        ),
    ] {
        let source = CLIP.replace(from, to);
        assert_ne!(source, CLIP);
        rejects(&source, None, n, k, extra);
    }
}

#[test]
#[ignore = "pinned Lean"]
fn changed_quotation() {
    // Force a tail projection to use the first child's base.
    rejects(
        CLIP,
        Some(("Caller.project true", "Caller.project false")),
        4,
        2,
        "",
    );
    // Moving the right window into the gap keeps containment and
    // disjointness. Both clips have length 2, but the offset must be 3.
    rejects(
        CLIP,
        Some((
            "Caller.project true 5 0 (Caller.get 2)",
            "Caller.project true 5 0 (Caller.lit 2)",
        )),
        5,
        3,
        "",
    );
}
