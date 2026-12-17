//! @ref LLP 0049.002#revision — the statement must depend on the
//! actual program and entry, even with identical arithmetic words.
use super::*;

const PAIR: &str = include_str!("../../../../../examples/crossing/paired.lsrk");
const FULL: &str = include_str!("../../../../../examples/crossing/splits/pair.lsrm");

#[test]
fn value_input_tracks_both_sides_and_rejects_unsupported_effects() {
    let m = checked(PAIR);
    let graph = good(&m, FULL);
    let unit = graph.value_input().unwrap();
    let image = format!("words := {:?}", graph.call_image().unwrap());
    assert!(unit.contains(&image) && unit.contains("K.call (K.xor64"));
    assert!(!unit.contains("xor_step"));
    let changed = checked(&PAIR.replace("return a^word", "return word-%a"));
    let other = good(&changed, FULL).value_input().unwrap();
    assert!(other.contains(&image) && other.contains("K.call (K.minus (K.var 1) (K.var 0)"));
    assert_ne!(other, unit);
    let unsupported = checked(&PAIR.replace("a^word", "a*%word"));
    assert!(good(&unsupported, FULL).value_input().is_err());
    let seed = good(&m, &FULL.replace("#3", "#4")).value_input().unwrap();
    assert!(!seed.contains(&image));
    for i in [0, 1] {
        let mut g = good(&m, FULL);
        if i == 0 {
            g.bindings.swap(0, 1);
            g.bindings[0].0 = 0;
            g.bindings[1].0 = 1;
        } else {
            g.outputs[0].0 = 9;
        }
        let edit = g.value_input().unwrap();
        assert!(edit.contains(&image));
        assert_ne!(edit, unit);
    }
}

#[test]
fn only_distinct_ordinary_registers_at_entry() {
    let m = checked(PAIR);
    for r in [0, 16, 17, 30] {
        let invalid = FULL.replace("bind x1", &format!("bind x{r}"));
        assert!(Region::parse(&m, &invalid).is_err());
        let mut g = good(&m, FULL);
        g.bindings[1].0 = r;
        assert!(g.value_input().is_err());
        if r > 0 {
            let mut g = good(&m, FULL);
            g.outputs[0].0 = r;
            assert!(g.value_input().is_err());
        }
    }
}

// @ref LLP 0049.002#caller-review-revision — changing a call boundary
// must change the question, even when the inner words are identical.
#[test]
fn caller_question_binds_the_resolved_tail_call() {
    let clip = include_str!("../../../../../examples/crossing/splits/clipped.lsrk");
    let spec = format!("{PAIR}\n{clip}");
    let m = checked(&spec);
    let graph = good(&m, FULL);
    let body = graph.value_input().unwrap();
    let caller = graph.caller_value_input("clipped").unwrap();
    assert!(caller.starts_with(&body));
    assert_ne!(caller, graph.caller_value_input("paired").unwrap());
    assert!(graph.caller_value_input("pair_edit").is_err());
    assert!(graph.caller_value_input("absent").is_err());

    for changed in [
        clip.replace("right:right.take_mut(n)", "right:right"),
        clip.replace("return 2", "return 1"),
        clip.replace("cut>as_u64(data.len)", "as_u32(cut)>data.len"),
    ] {
        let m = checked(&format!("{PAIR}\n{changed}"));
        let g = good(&m, FULL);
        assert_eq!(body, g.value_input().unwrap());
        assert_ne!(caller, g.caller_value_input("clipped").unwrap());
    }

    let other = "fn redirect(edit left, edit right:Slice[u64]) -> u64:\n  facets no_gc, fuel\n  certify no_alloc\n  return 0\n";
    for changed in [
        clip.replace("  let k=", "  if data.len>0: data[0]=0\n  let k="),
        clip.replace("  return pair_edit", "  let result=pair_edit") + "  return result+%1\n",
        clip.replace("return pair_edit", "return redirect"),
    ] {
        let m = checked(&format!("{PAIR}\n{other}\n{changed}"));
        let g = good(&m, FULL);
        assert!(g.caller_value_input("clipped").is_err(), "{changed}");
    }
}

// @ref LLP 0049.007#revision — no checked sum in a total subexpression.
#[test]
fn compact_checks_u32_addition_and_keeps_pointer_and_scalar_roles_distinct() {
    const SRC: &str = include_str!("../../../../../examples/crossing/compact/ne.lsrk");
    const COPY: &str = include_str!("../../../../../examples/crossing/compact/copied.lsrm");
    let m = checked(SRC);
    let question = good(&m, COPY).value_input().unwrap();
    for part in [
        "K.ne ",
        "K.add32 1 (K.var 1) (K.lit 1)",
        "K.widen (K.var 1)",
    ] {
        assert!(question.contains(part), "{part}");
    }
    for edit in [
        SRC.replace("written + 1", "(written + 1) + 1"),
        SRC.replace("data[written]", "data[written + 1]"),
        SRC.replace("word != 0", "(written + 1) != 0"),
        SRC.replace("as_u64(written)", "as_u64(written) + 1"),
        SRC.replace("as_u64(written)", "as_u64(written + 1)"),
    ] {
        assert!(good(&checked(&edit), COPY).value_input().is_err());
    }
    for n in [2147483648u32, u32::MAX] {
        let edit = SRC.replace("u32 = 0", &format!("u32 = {n}"));
        let q = good(&checked(&edit), COPY).value_input().unwrap();
        assert!(q.contains(&format!("K.set 1 (K.lit {n})")));
    }
    let skip = COPY.replace(
        "mov x.count, #0\n    cbz x.left, done",
        "cbz x.left, done\n    mov x.count, #0",
    );
    assert_ne!(skip, COPY);
    assert!(Region::parse(&m, &skip).is_err());
}
