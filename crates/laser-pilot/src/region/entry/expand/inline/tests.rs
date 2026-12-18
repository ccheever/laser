//! @ref LLP 0049.019.005#decision-experiment
use super::super::super::{Body, Entry};

const SOURCE: &str = "machine arm64 f abi align 32:
    clobber x0,x2
    bind dst=w2,arg=w0
    inline fn twice(out n:w,a:w,b:w):
        add n,a,b
    inline fn publish(stores p:x,y:w):
        str y,[p]
    entry:
        twice(out n: dst,a: arg,b: w0)
        publish(stores p: x1,y: dst)
        mov arg,#0
        ret";

fn refused(text: &str, why: &str) {
    let Err(err) = Entry::parse(text) else {
        panic!("accepted {text}")
    };
    assert!(err.contains(why), "{why}: {err} in {text}");
}

#[test]
fn public_helpers_use_the_existing_typed_reader() {
    let actual = Entry::parse(SOURCE).unwrap();
    let flat = Entry::parse(
        "machine arm64 f abi align 32:
    clobber x0,x2
    entry:
        add w2,w0,w0
        str w2,[x1]
        mov w0,#0
        ret",
    )
    .unwrap();
    assert_eq!(actual.words, flat.words);
    assert_eq!(actual.operands, flat.operands);
    assert_eq!(actual.stores, [(7, 1)]);
    let copied = SOURCE.replace("add n,a,b", "mov n,a");
    Entry::parse(&copied).unwrap();
    refused(
        &copied.replace("mov n,a", "mov a,n"),
        "read of inline output",
    );
    refused(
        &SOURCE.replace("out n:", "n:"),
        "undeclared register or flag write",
    );
    refused(&SOURCE.replace("stores p:", "p:"), "undeclared store base");
    refused(
        &SOURCE.replace("add n,a,b", "mov n,n"),
        "output before definition",
    );
    refused(
        &SOURCE.replace("add n,a,b", "add n,n,b"),
        "output before definition",
    );
    refused(
        &SOURCE.replace("add n,a,b", "add n,a,b\n        mov a,n"),
        "undeclared register",
    );
    Entry::parse(&SOURCE.replace("add n,a,b", "add n,a,b\n        mov n,a")).unwrap();
}

#[test]
fn inline_names_are_closed_and_simultaneous() {
    let src = SOURCE
        .replace("dst=w2,arg=w0", "a=w2,n=w0")
        .replace("dst", "a")
        .replace("arg", "n");
    assert_eq!(
        Entry::parse(&src).unwrap().words,
        Entry::parse(SOURCE).unwrap().words
    );
    for (a, b, why) in [
        ("n: dst", "n: arg", "overlapping inline"),
        ("b: w0", "b: dst", "overlapping inline"),
        ("out n: dst", "edit n: dst", "declared mode"),
        ("out n: dst", "out n: x2", "expected w register"),
        ("a: arg,b: w0", "b: w0,a: arg", "expected inline argument"),
        (
            "a: arg,b: w0",
            "a: arg,b: w0,t: w0",
            "extra inline argument",
        ),
        ("a: arg,b: w0", "a: arg", "expected named argument"),
        ("add n,a,b", "add n,a,w0", "unbound inline operand"),
        ("add n,a,b", "add n,a,arg", "unbound inline operand"),
        ("add n,a,b", "twice(out n: n,a: a,b: b)", "expected earlier"),
        ("add n,a,b", "ret", "straight-line"),
        ("add n,a,b", "align 8", "straight-line"),
        ("add n,a,b", "b entry", "straight-line"),
        ("add n,a,b", "label:", "straight-line"),
        (
            "twice(out n: dst,a: arg,b: w0)",
            "mov dst,arg",
            "unused inline",
        ),
        (
            "add n,a,b",
            "comptime if b>0:\n            mov n,a\n        else:\n            mov n,b",
            "current constant",
        ),
        ("a:w,b:w", "a:w,a:w", "duplicate inline parameter"),
    ] {
        refused(&SOURCE.replace(a, b), why);
    }
}

#[test]
fn register_views_are_one_location_even_before_the_first_read() {
    for (out, src, ok) in [("x9", "w9", "w10"), ("q1", "v1", "v2"), ("d1", "s1", "s2")] {
        let text = format!(
            "machine arm64 f abi align 32:
    clobber x0
    inline fn use(out dst:{},src:{}):
        mov dst,#0
        mov dst,src
    entry:
        use(out dst: {out},src: {src})
        ret",
            &out[..1],
            &src[..1]
        );
        let Err(e) = Body::parse(&text, true) else {
            panic!("accepted alias")
        };
        assert!(e.contains("overlapping inline"), "{e}");
        assert!(
            Body::parse(
                &text.replace(&format!("src: {src}"), &format!("src: {ok}")),
                true
            )
            .is_ok()
        );
    }
}

#[test]
fn inline_constants_and_unselected_arms() {
    let src = "machine arm64 f abi align 32:
    clobber x0
    inline fn bump(edit y:w,n:const):
        comptime if n>1:
            add y,y,#(n+1)
        else:
            add y,y,#(n)
    entry:
        comptime for i in 0..<2:
            bump(edit y: w0,n: i+1)
        ret";
    let parsed = Entry::parse(src).unwrap();
    assert_eq!(
        parsed.operands[..2],
        [".offset true .plus 0 0 1", ".offset true .plus 0 0 3"]
    );
    refused(&src.replace("n>1", "n>3"), "uninstantiated arm");
    for (a, b, why) in [
        ("n: i+1", "n: 1<<64", "overflow"),
        ("n: i+1", "n: entry", "expected a constant"),
        ("n: i+1", "n: 1+2!", "unexpected text"),
        ("#(n+1)", "#(i+1)", "expected a constant"),
        ("#(n+1)", "#(entry+1)", "expected a constant"),
        ("#(n+1)", "#(n+9223372036854775807)", "overflow"),
        ("        else:", "            else:", "expected else"),
    ] {
        refused(&src.replace(a, b), why);
    }
}

#[test]
fn inline_expansion_is_finite() {
    for fanout in [1, 4] {
        let mut code="machine arm64 f abi align 32:\n    clobber x0\n    inline fn fun0(edit a:w):\n        add a,a,#1\n".to_string();
        let depth = if fanout == 1 { 13 } else { 10 };
        for i in 1..=depth {
            code.push_str(&format!("    inline fn fun{i}(edit a:w):\n"));
            code.push_str(&format!("        fun{}(edit a: a)\n", i - 1).repeat(fanout));
        }
        code.push_str(&format!(
            "    entry:\n        fun{depth}(edit a: w0)\n        ret"
        ));
        refused(
            &code,
            if fanout == 1 {
                "inline depth"
            } else {
                "expanded instruction limit"
            },
        );
    }
}

#[test]
fn helpers_never_introduce_layout_or_lose_a_boundary() {
    for code in [
        "nop #0:\n        add n,a,b",
        "add n,a,b\n        nop #0:\n        mov n,a",
        "add n,a,b\n        nop #0:",
    ] {
        let text = SOURCE
            .replace("add n,a,b", code)
            .replace("    entry:", "    entry:\n        b nop #0");
        for inspect in [false, true] {
            let Err(e) = Body::parse(&text, inspect) else {
                panic!("accepted layout")
            };
            assert!(e.contains("straight-line instruction"), "{e}");
        }
    }
    let long = format!(
        "{}\n//{}",
        "machine arm64 f abi align 32:\n clobber x0\n entry:\n mov x0,#0\n ret",
        "a".repeat(262144)
    );
    refused(&long, "source exceeds");
    let name = "i".repeat(200000);
    let repeated = SOURCE.replace(
        "        mov arg,#0",
        &format!("        comptime for {name} in 0..<16384:\n            mov arg,#0"),
    );
    refused(&repeated, "iteration name exceeds");
    let expensive = format!(
        "machine arm64 f abi align 32:
    clobber x0
    entry:
        comptime for k in 0..<4096:
            comptime if k>{}1:
                a[k]:
            else:
                b[k]:
        mov w0,#0
        ret",
        "0".repeat(200000)
    );
    for inspect in [false, true] {
        let Err(e) = Body::parse(&expensive, inspect) else {
            panic!("accepted excess work")
        };
        assert!(e.contains("expansion work"), "{e}");
    }
    for mode in ["sets", "clobber"] {
        refused(
            &SOURCE.replace("add n,a,b", &format!("{mode} nzcv\n        add n,a,b")),
            "flags require entry inspection",
        );
    }
}

#[test]
fn nested_edits_cannot_read_an_outer_output() {
    let text=SOURCE.replace("    inline fn twice", "    inline fn use(edit value:w,arg:w):\n        add value,value,arg\n    inline fn twice")
        .replace("add n,a,b","use(edit value: n,arg: a)");
    refused(&text, "output before definition");
    let ok = text.replace("use(edit value: n", "mov n,b\n        use(edit value: n");
    Entry::parse(&ok).unwrap();
    let arms = SOURCE
        .replace("out n:w,a:w,b:w", "out n:w,a:w,b:w,i:const")
        .replace(
            "add n,a,b",
            "comptime if i==0:\n            mov n,a\n        else:\n            mov n,n",
        )
        .replace(
            "        twice(out n: dst,a: arg,b: w0)",
            "        comptime for j in 0..<2:\n            twice(out n: dst,a: arg,b: w0,i: j)",
        );
    refused(&arms, "output before definition");
    let skipped = arms
        .replace("mov n,a", "mov n,a\n            mov a,a")
        .replace("mov n,n", "mov a,a")
        .replace("out n:w,a:w", "out n:w,edit a:w")
        .replace("out n: dst,a: arg", "out n: dst,edit a: arg")
        .replace("b: w0", "b: w3");
    refused(&skipped, "unused edit");
}

// @ref LLP 0049.019.005#carry-a-result
fn carried() -> String {
    SOURCE
        .replace(
            "twice(out n: dst,a: arg,b: w0)",
            "let total=twice(out n: dst,a: arg,b: w0).n",
        )
        .replace("y: dst", "y: total")
}

#[test]
fn carry_cannot_be_a_register_alias_or_dummy_read() {
    let body = carried();
    let a = Entry::parse(&body).unwrap();
    let b = Entry::parse(SOURCE).unwrap();
    assert_eq!(a.words, b.words);
    assert_eq!(a.operands, b.operands);
    for (a, b, want) in [
        ("y: total", "y: arg", "unused inline result total"),
        ("y: total", "y: dst", "unused inline result total"),
        (
            "y: total)",
            "y: total)\n        publish(stores p: x1,y: total)",
            "already consumed",
        ),
        (").n", ").a", "expected edit or out"),
        (").n", ").unknown", "expected edit or out"),
        ("let total", "let dst", "result name"),
        ("out n: dst", "out n: x18", "invalid register argument"),
        ("let total", "let x5", "result name"),
        ("let total", "let twice", "result name"),
        ("y:w", "y:x", "expected x register"),
        ("str y,[p]", "str wzr,[p]", "register"),
        (
            "        publish(",
            "        mov w2,arg\n        publish(",
            "stale inline result total",
        ),
        (
            "        publish(",
            "        mov x2,#1\n        publish(",
            "stale inline result total",
        ),
        (
            "        publish(",
            "        ldr w2,[x1]\n        publish(",
            "stale inline result total",
        ),
    ] {
        refused(&body.replace(a, b), want);
    }
    let duplicate = body
        .replace("p:x,y:w", "p:x,y:w,z:w")
        .replace("y: total", "y: total,z: w2")
        .replace("str y,", "str z,");
    refused(&duplicate, "overlapping inline");
    refused(&duplicate.replace("z: w2", "z: w0"), "incoming read");
    let edit = body
        .replace("y:w", "edit y:w")
        .replace("y: total", "edit y: total");
    Entry::parse(&edit.replace("str y,", "add y,y,#1\n        str y,")).unwrap();
    refused(
        &edit.replace("str y,", "mov y,#1\n        str y,"),
        "incoming read",
    );
}

#[test]
fn carry_checks_every_path_to_the_consumer() {
    let src = carried().replace(
        "        publish(",
        "        cbz arg,join\n        mov arg,#0\n    join:\n        publish(",
    );
    Entry::parse(&src).unwrap();
    refused(
        &src.replace(
            "cbz arg,join\n        mov arg,#0",
            "cbz arg,join\n        mov x2,#0",
        ),
        "stale inline result total",
    );
    refused(
        &carried()
            .replace(
                "let total",
                "mov dst,#0\n        cbz arg,join\n        let total",
            )
            .replace("        publish(", "    join:\n        publish("),
        "stale inline result total",
    );
}

#[test]
fn carry_specializes_independently_inside_a_loop_and_a_helper() {
    let code = "machine arm64 f abi align 32:
    clobber x0,x2,x3
    inline fn inc(edit a:w):
        add a,a,#1
    inline fn sum(edit x:w,left:w,right:w):
        add x,left,right
    inline fn combine(edit a:w,edit b:w,edit c:w):
        let first=inc(edit a: a).a
        let second=inc(edit a: b).a
        sum(edit x: c,left: first,right: second)
    entry:
        mov w2,#1
        mov w3,#2
        comptime for i in 0..<2:
            let next=combine(edit a: w2,edit b: w3,edit c: w0).c
            inc(edit a: next)
        combine(edit a: w3,edit b: w0,edit c: w2)
        ret";
    let old = code
        .replace("let first=", "")
        .replace("let second=", "")
        .replace("let next=", "")
        .replace(").a", ")")
        .replace(").c", ")")
        .replace("left: first,right: second", "left: a,right: b")
        .replace("edit a: next", "edit a: w0");
    assert_eq!(
        Entry::parse(code).unwrap().words,
        Entry::parse(&old).unwrap().words
    );
    refused(
        &code.replace("right: second", "right: b"),
        "unused inline result second",
    );
    refused(
        &code.replace(
            "inc(edit a: next)",
            "inc(edit a: next)\n            inc(edit a: next)",
        ),
        "already consumed",
    );
}

#[test]
fn carry_budget_includes_building_the_graph() {
    let text = carried();
    let body = Body::parse(&text, false).unwrap();
    let edges: [&[usize]; 4] = [&[1], &[2], &[3], &[]];
    let check =
        |n| super::result::check_edges(&body.rows, edges.into_iter().map(|next| (0, next)), n);
    check(4).unwrap();
    for n in [2, 3] {
        assert!(check(n).unwrap_err().contains("work limit"));
    }
}

// @ref LLP 0049.019.005#revision-for-direct-operands
#[test]
fn instruction_results_are_occurrences_not_just_register_sets() {
    let body = "machine arm64 f abi align 32:
    clobber x0,x2
    bind dst=w2
    entry:
        let saved=mov dst,#1
        let total=add dst,saved,w0
        str total,[x1]
        mov w0,#0
        ret";
    let flat = body
        .replace("let saved=", "")
        .replace("let total=", "")
        .replace("saved", "w2")
        .replace("total", "w2");
    assert_eq!(
        Entry::parse(body).unwrap().words,
        Entry::parse(&flat).unwrap().words
    );
    // Same register sets, and would encode the exact same instruction.
    refused(&body.replace("dst,saved", "saved,dst"), "explicit input");
    refused(
        &body.replace("str total", "str dst"),
        "unused inline result total",
    );
    refused(
        &body.replace("str total", "let stored=str total"),
        "explicit instruction destination",
    );
    refused(
        &body.replace("let total=", "mov x2,#1\n        let total="),
        "overwritten register",
    );
    refused(
        &body.replace("let saved=", "let reusable saved="),
        "inline out",
    );
    refused(
        &body.replace("let total=add dst,saved,w0", "let total=movk dst,#2"),
        "partial instruction result",
    );
    refused(
        &body.replace("let total=add dst,saved,w0", "let total=mov v1.d[0],x3"),
        "partial instruction result",
    );
    refused(
        &body.replace("let total=", "let saved="),
        "repeated inline result",
    );
    let stored = body.replace("str total,[x1]", "let p=mov x3,x1\n        str total,[p]");
    Entry::parse(&stored).unwrap();
    let label = body.replace(
        "        let total=",
        "        cbz w0,saved\n    saved:\n        let total=",
    );
    Entry::parse(&label).unwrap();
}

#[test]
fn reusable_output_has_one_use_in_each_expansion() {
    let code = "machine arm64 f abi align 32:
    clobber x0,x2,x3
    inline fn number(out y:w):
        mov y,#2
    inline fn put(out d:w,n:w):
        mov d,n
    entry:
        let reusable seed=number(out y: w0).y
        comptime for j in 2..<4:
            put(out d: w[j],n: seed)
        ret";
    let flat = code
        .replace(
            "comptime for j in 2..<4:\n            put(out d: w[j],n: seed)",
            "put(out d: w2,n: w0)\n        put(out d: w3,n: w0)",
        )
        .replace("let reusable seed=number(out y: w0).y", "number(out y: w0)");
    assert_eq!(
        Entry::parse(code).unwrap().words,
        Entry::parse(&flat).unwrap().words
    );
    for (a, b, why) in [
        ("reusable seed", "seed", "not reusable"),
        ("w[j]", "x[j]", "expected w register"),
        ("w[j]", "w[k]", "current iteration"),
        ("2..<4", "0..<2", "overlapping inline register"),
        ("2..<4", "32..<34", "invalid indexed register"),
        ("out y:", "edit y:", "inline out result"),
        (
            "            put(",
            "            mov w0,#2\n            put(",
            "overwritten register",
        ),
        (
            "            put(",
            "            put(out d: w2,n: seed)\n            put(",
            "expected one use",
        ),
        (
            "        ret",
            "        put(out d: w3,n: seed)\n        ret",
            "already consumed",
        ),
    ] {
        refused(&code.replace(a, b), why)
    }
    for (lhs, why) in [("==", "missing expanded use"), ("!=", "expected one use")] {
        let arm = format!(
            "comptime if j{lhs}2:\n                put(out d: w[j],n: seed)\n            else:\n                put(out d: w3,n: w0)"
        );
        refused(&code.replace("put(out d: w[j],n: seed)", &arm), why);
    }
    refused(
        &code.replace("for j", "for seed").replace("w[j]", "w[seed]"),
        "iteration name",
    );
    let high = code
        .replace("2..<4", "18..<19")
        .replace("w[j]", "x[j]")
        .replace("d:w", "d:x");
    refused(&high, "invalid register argument x[j]");
}
