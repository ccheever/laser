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

// @ref LLP 0049.014.001#revision — edits change the question independently
// on the source, machine, contract and caller sides.
#[test]
fn edit_input_retains_all_four_boundaries() {
    const SLIDE: &str = include_str!("../../../../../examples/crossing/integral/slide.lsrk");
    const STEPS: &str = include_str!("../../../../../examples/crossing/integral/slide.lsrm");
    let m = checked(SLIDE);
    let g = good(&m, STEPS);
    let body = g.value_input().unwrap();
    let outer = g.caller_value_input("slide").unwrap();
    assert!(outer.starts_with(&body));
    for fragment in [
        "K.minus ",
        "K.rem ",
        "(3, .count 0 4)",
        "K.store 0 ",
        "order := [0, 1, 2]",
        "abbrev ConnectedTo := Connected trial caller",
    ] {
        assert!(outer.contains(fragment), "{fragment}");
    }
    assert!(!outer.contains("outgoing"));
    for src in [
        SLIDE.replace("-%outgoing", "+%outgoing"),
        SLIDE.replace("requires sums.len%4==0", "requires sums.len%2==0"),
    ] {
        assert_ne!(good(&checked(&src), STEPS).value_input().unwrap(), body);
    }
    let swapped = SLIDE.replace(
        "incoming:,outgoing:)",
        "incoming:outgoing,outgoing:incoming)",
    );
    let swapped = checked(&swapped);
    let other = good(&swapped, STEPS);
    assert_eq!(other.value_input().unwrap(), body);
    assert!(
        other
            .caller_value_input("slide")
            .unwrap()
            .contains("order := [0, 2, 1]")
    );
    for g in [
        STEPS.replace("len(sums,4)", "len(sums,2)"),
        STEPS.replace("sub v0.4s, v0.4s, v2.4s", "sub v0.4s, v2.4s, v0.4s"),
    ] {
        assert_ne!(good(&m, &g).value_input().unwrap(), body);
    }
    for src in [
        SLIDE.replace(
            "  if sums.len",
            "  if sums.len!=0: sums[0]=0\n  if sums.len",
        ),
        SLIDE.replace("  return advance", "  let got=advance") + "  return got+%1\n",
        SLIDE.replace("incoming:,outgoing:)", "incoming:,outgoing:incoming)"),
    ] {
        let m = checked(&src);
        assert!(good(&m, STEPS).caller_value_input("slide").is_err());
    }
}

#[test]
fn prefix_scan_preserves_checked_and_wrapping_expressions() {
    let m = checked(include_str!(
        "../../../../../examples/crossing/integral/jade/area.lsrk"
    ));
    let g = good(
        &m,
        include_str!("../../../../../examples/crossing/integral/jade/tree.lsrm"),
    );
    let unit = g.caller_value_input("extend").unwrap();
    for piece in [
        "K.loop (K.conj",
        "K.sub (K.len",
        "K.check [(K.le",
        "K.add (K.get",
        "K.mul (K.len",
        "K.times (K.len",
        "K.disj (K.disj",
        "K.shr (K.get",
    ] {
        assert!(unit.contains(piece), "{piece}");
    }
    assert!(g.caller_value_input("construct").is_err());
}

// @ref LLP 0049.014.003#revision — an outer client may call only the
// checked guarded caller. Its own guards and view cuts stay in the unit.
#[test]
fn clients_are_typed_extensions_of_the_guarded_question() {
    const PROGRAM: &str = include_str!("../../../../../examples/crossing/integral/jade/area.lsrk");
    const GRAPH: &str = include_str!("../../../../../examples/crossing/integral/jade/tree.lsrm");
    let m = checked(PROGRAM);
    let g = good(&m, GRAPH);
    let outer = g.caller_value_input("extend").unwrap();
    let query = |g: &Region<'_>| g.client_value_input("extend", "construct,query").unwrap();
    let both = query(&g);
    assert!(both.starts_with(&outer));
    for part in [
        "K.Client trial caller",
        "[.scalar, .scalar, .read, .edit],false",
        "K.wideTimes (K.get 0) (K.get 1)",
        "K.part true ",
        "K.part false ",
        "K.call _hook 29 [26, 27, 28]",
        "K.lit 18446744073709551615",
        ".scalar],true",
    ] {
        assert!(both.contains(part), "{part}");
    }
    let renamed = checked(&PROGRAM.replace("construct(", "other_fn("));
    assert_eq!(
        good(&renamed, GRAPH)
            .client_value_input("extend", "other_fn,query")
            .unwrap(),
        both
    );
    for names in ["", "extend", "scan", "query,query", "query,", "unknown"] {
        assert!(g.client_value_input("extend", names).is_err(), "{names}");
    }
    for src in [
        PROGRAM.replace("head[i]=a", "head[i]=b"),
        PROGRAM.replace("cut=start*%4", "cut=start*%3"),
        PROGRAM.replace("s=s-%table[j]", "s=s+%table[j]"),
    ] {
        let m = checked(&src);
        let other = good(&m, GRAPH);
        assert_eq!(other.caller_value_input("extend").unwrap(), outer);
        assert_ne!(query(&other), both);
    }
    let direct = checked(&PROGRAM.replace("ok=extend(", "ok=scan("));
    assert!(
        good(&direct, GRAPH)
            .client_value_input("extend", "construct")
            .is_err()
    );
    let unsupported = checked(&PROGRAM.replace("let dx=(x1-%x0)*%4", "let dx=(x1-%x0)|4"));
    assert!(
        good(&unsupported, GRAPH)
            .client_value_input("extend", "query")
            .is_err()
    );
}

// @ref LLP 0049.017.008#revision — a nested application needs the
// actual, earlier definition. Only the guarded parent is a hook.
#[test]
fn nested_edit_clients_bind_values_and_order_before_resuming() {
    const SOURCE: &str = include_str!("../../../../../examples/crossing/resume/part.lsrk");
    const GRAPH: &str = include_str!("../../../../../examples/crossing/resume/one.lsrm");
    let m = checked(SOURCE);
    let g = good(&m, GRAPH);
    let both = g.client_value_input("checked", "split,last").unwrap();
    assert!(both.contains("K.Client.enter client0 _hook _fuel 3 [.read 0, .edit 1, .scalar 2]"));
    assert!(both.contains("K.call _hook 9 [7, 8]"));
    assert!(both.contains("K.read 5 1 (K.sub (K.get 4) (K.lit 1))"));
    assert_eq!(both.matches("K.call _hook ").count(), 2);
    for order in [
        "last",
        "last,split",
        "split,split",
        "advance,last",
        "checked,split,last",
    ] {
        assert!(g.client_value_input("checked", order).is_err(), "{order}");
    }
    let renamed = checked(&SOURCE.replace("split(", "prefix("));
    assert_eq!(
        good(&renamed, GRAPH)
            .client_value_input("checked", "prefix,last")
            .unwrap(),
        both
    );
    let wrong = checked(&SOURCE.replace("dst[n-1]", "dst[0]"));
    assert_ne!(
        good(&wrong, GRAPH)
            .client_value_input("checked", "split,last")
            .unwrap(),
        both
    );
    // Isolate the callee width guard from the caller's u32-local filter.
    let mut stale = checked(SOURCE);
    stale
        .functions
        .iter_mut()
        .find(|f| f.name == "split")
        .unwrap()
        .ret_ty = laser_ir::Ty::Scalar(laser_ir::ScalarTy::U64);
    assert_eq!(
        good(&stale, GRAPH)
            .client_value_input("checked", "split,last")
            .unwrap_err(),
        "nested clients must return u32"
    );
    let extra = checked(&format!(
        "{SOURCE}\nfn other(src:Slice[u32],edit dst:Slice[u32],cut:u32)->u64:\n\tfacets no_gc, fuel\n\treturn last(src:,edit dst:,cut:)\n"
    ));
    assert!(
        good(&extra, GRAPH)
            .client_value_input("checked", "split,last,other")
            .is_err()
    );
}
