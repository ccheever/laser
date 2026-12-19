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

// @ref LLP 0049.017.010.002#passing-exits-to-machine-helpers
const CHOICE: &str = "machine arm64 f abi align 32:
    clobber x0,x2
    inline fn choose(out n:w,a:w,stop:label):
        mov n,a
        cbz a,stop
    entry:
        let answer=choose(out n: w2,a: w0,stop: zero).n
        str answer,[x1]
        mov w0,#0
        ret
    zero:
        str w0,[x1]
        ret";

#[test]
fn branch_to_fallthrough_does_not_create_a_result() {
    let same = CHOICE
        .replace("stop: zero", "stop: join")
        .replace("        str answer", "    join:\n        str answer")
        .split("    zero:")
        .next()
        .unwrap()
        .to_string();
    refused(&same, "exit bypasses result");
    let flat = "machine arm64 f abi align 32:
    clobber x0,x2
    entry:
        mov w2,w0
        cbz w0,zero
        str w2,[x1]
        mov w0,#0
        ret
    zero:
        str w0,[x1]
        ret";
    let actual = Entry::parse(CHOICE).unwrap();
    let expected = Entry::parse(flat).unwrap();
    assert_eq!(actual.words, expected.words);
    assert_eq!(actual.operands, expected.operands);
}

#[test]
fn exit_checks_enclosing_prefixes() {
    let nested = CHOICE
        .replace(
            "    inline fn choose",
            "    inline fn guard(x:w,fail:label):\n        cbz x,fail\n    inline fn choose",
        )
        .replace("cbz a,stop", "guard(x: a,fail: stop)");
    assert_eq!(
        Entry::parse(&nested).unwrap().words,
        Entry::parse(CHOICE).unwrap().words
    );
    refused(
        &nested.replace(
            "mov n,a\n        guard(x: a,fail: stop)",
            "guard(x: a,fail: stop)\n        mov n,a",
        ),
        "undefined output",
    );
    refused(
        &nested.replace("fail: stop", "fail: zero"),
        "label parameter",
    );
    refused(
        &CHOICE.replace("stop: zero", "stop: entry"),
        "cycle in public entry",
    );
    refused(&CHOICE.replace("stop: zero", "stop: x0"), "label argument");
    refused(&CHOICE.replace("stop: zero", "stop: not_here"), "unknown");
    refused(
        &CHOICE.replace("stop:label", "edit stop:label"),
        "invalid class",
    );
    refused(
        &CHOICE.replace("mov n,a", "mov n,stop"),
        "unbound inline operand",
    );
    refused(
        &CHOICE.replace("cbz a,stop", "cbz a,zero"),
        "label parameter",
    );
    refused(&CHOICE.replace("cbz a,stop", "cbz a,a"), "label parameter");
    refused(
        &CHOICE.replace("cbz a,stop", "cbz a,stop+4"),
        "label parameter",
    );
    refused(
        &CHOICE.replace("cbz a,stop", "cbz a,stop\n        mov n,stop"),
        "unbound inline operand",
    );
}

#[test]
fn labels_are_closed_and_jumps_cannot_continue() {
    let jump = "machine arm64 f abi align 32:
    clobber x0
    inline fn leave(edit n:w,done:label):
        mov n,#0
        b done
    entry:
        leave(edit n: w0,done: end)
    end:
        ret";
    Entry::parse(jump).unwrap();
    refused(
        &jump.replace("b done", "mov n,#0"),
        "unused label parameter",
    );
    refused(
        &jump.replace("b done", "b done\n        mov n,#0"),
        "unconditional exit",
    );
    refused(
        &jump
            .replace("done:label", "done:label,other:label")
            .replace("done: end", "done: end,other: end"),
        "unused label parameter other",
    );
    refused(
        &jump.replace(
            "leave(edit n: w0,done: end)",
            "let ans=leave(edit n: w0,done: end).n",
        ),
        "no normal result",
    );
    for code in ["lo", "hi"] {
        refused(
            &jump.replace("done:label", &format!("{code}:label")),
            "reserved for an Arm64 condition code",
        );
    }
    refused(
        &jump.replace("mov n,#0", "let done=mov n,#0"),
        "shadows label",
    );
    let bypass = jump.replace("    entry:", "    inline fn outer(edit x:w,next:label):\n        leave(edit n: x,done: next)\n        mov x,#0\n    entry:")
        .replace("leave(edit n: w0,done: end)","outer(edit x: w0,next: end)");
    refused(&bypass, "unconditional exit");
}

#[test]
fn connected_inputs_are_required_on_every_inline_exit() {
    let guarded = "machine arm64 f abi align 32:
    clobber x0,x2
    inline fn guard(a:w,skip:label):
        cbz a,skip
    inline fn put(a:w,n:w,stores p:x,stop:label):
        guard(a: a,skip: stop)
        str n,[p]
    entry:
        let saved=mov w2,w0
        put(a: w0,n: saved,stores p: x1,stop: exit)
    exit:
        mov w0,#0
        ret";
    refused(guarded, "exit before reading connected input");
    Entry::parse(&guarded.replace("a: w0,n: saved", "a: saved,n: w0")).unwrap();
}

#[test]
fn inline_exits_keep_the_entry_budgets() {
    let prefix = "machine arm64 f abi align 32:
    clobber x0
    inline fn test(n:w,skip:label):
        cbz n,skip
    entry:
";
    let mut branches = String::new();
    for i in 0..9 {
        branches.push_str(&format!("        test(n: w0,skip: to{i})\n    to{i}:\n"));
    }
    // Nine parallel-edge pairs yield 511 branch visits and 512 returns.
    let counted = |n| {
        format!(
            "{prefix}{}{branches}        ret",
            "        mov w0,#0\n".repeat(n)
        )
    };
    Entry::parse(&counted(1)).unwrap();
    refused(&counted(2), "1024 path steps");
    let sized = |n: usize| {
        format!(
            "{prefix}        test(n: w0,skip: end)\n{}    end:\n        ret",
            "        mov w0,#0\n".repeat(n - 2)
        )
    };
    Entry::parse(&sized(256)).unwrap();
    refused(&sized(257), "expanded instruction limit");
    Body::parse(&sized(4096), true).unwrap();
    assert!(Body::parse(&sized(4097), true).is_err());
}

// @ref LLP 0049.017.010.002#passing-exits-to-machine-helpers
#[test]
fn inline_exit_checks_the_decoded_branch_and_scalar_limits() {
    let body = Body::parse(CHOICE, false).unwrap();
    let branch = &body.rows[1];
    let target = body.labels["zero"];
    let word = Entry::parse(CHOICE).unwrap().words[1];
    branch
        .check_exit(&body.labels, Some((target, true)), word)
        .unwrap();
    // Invert CBZ, widen W0 to X0, or read W1 instead.
    for difference in [1 << 24, 1 << 31, 1] {
        assert!(
            branch
                .check_exit(&body.labels, Some((target, true)), word ^ difference)
                .is_err()
        );
    }
    let changed = CHOICE.replace(
        "mov n,a\n        cbz a,stop",
        "sets nzcv\n        cbz a,stop\n        subs n,a,#1",
    );
    refused(&changed, "flags require entry inspection");
    let flags = CHOICE.replace(
        "mov n,a\n        cbz a,stop",
        "clobber nzcv\n        mov n,a\n        cmp a,#0\n        b.lo stop",
    );
    let other = Body::parse(&flags, true).unwrap();
    let dest = Some((other.labels["zero"], true));
    other.rows[2]
        .check_exit(&other.labels, dest, 0x54000003)
        .unwrap();
    assert!(
        other.rows[2]
            .check_exit(&other.labels, dest, 0x54000008)
            .is_err()
    );
}

#[test]
fn no_interior_entry_to_nested_helper_or_result_word() {
    let text = CHOICE.replace("    inline fn choose",
        "    inline fn inner(out n:w,a:w):\n        mov n,a\n        add n,n,#1\n    inline fn choose")
        .replace("        mov n,a\n        cbz","        inner(out n: n,a: a)\n        cbz")
        .replace("    entry:", "    entry:\n        cbz w0,begin\n    begin:");
    let body = Body::parse(&text, false).unwrap();
    let entry = Entry::parse(&text).unwrap();
    assert_eq!(body.labels["begin"], 1);
    assert_eq!(body.rows[2].calls.len(), 2);
    for pc in [2, 3] {
        assert!(!body.labels.values().any(|i| *i == pc));
        let changed = text.replace("w0,begin", &format!("w0,begin+{}", 4 * (pc - 1)));
        assert!(Entry::parse(&changed).is_err());
        // Retarget the decoded exit at either interior word.
        assert!(
            body.rows[3]
                .check_exit(&body.labels, Some((pc, true)), entry.words[3])
                .is_err()
        );
    }
}

// @ref LLP 0049.017.010.002#physical-order-of-continuations
#[test]
fn earlier_exits_and_path_multiplicity() {
    let prefix = "machine arm64 f abi align 32:\n    clobber x0\n    entry:\n";
    // Entry jump, 255 parallel-edge tests, 256 suffixes of 3 words.
    let head = "        b checks\n    done:\n        ret\n    checks:\n";
    let mut arms = String::new();
    for i in 0..8 {
        arms.push_str(&format!("        cbz w0,next{i}\n    next{i}:\n"));
    }
    let counted =
        |extra: &str| format!("{prefix}{head}{extra}{arms}        mov w0,#0\n        b done");
    Entry::parse(&counted("")).unwrap();
    refused(&counted("        mov w0,#0\n"), "1024 path steps");
    for bad in [
        "b entry",
        "cbz w0,entry\n        ret",
        "b after\n    before:\n        b after\n    after:\n        b before",
        "cbnz w0,rare\n        ret\n    rare:\n        cbz w0,rare\n        ret",
    ] {
        refused(&format!("{prefix}        {bad}"), "cycle in public entry");
    }
    for dead in ["ret", "b island"] {
        refused(
            &format!("{prefix}        ret\n    island:\n        {dead}"),
            "unreachable instruction",
        );
    }
    refused(
        &format!("{prefix}{head}        cbz w0,done"),
        "falls through",
    );
}

#[test]
fn earlier_join_needs_the_result_on_both_paths() {
    let valid = "machine arm64 f abi align 32:
    clobber x0,x2
    entry:
        let answer=mov w2,w0
        cbz w0,later
    publish:
        str answer,[x1]
        mov w0,#0
        ret
    later:
        b publish";
    Entry::parse(valid).unwrap();
    refused(
        &valid.replace("b publish", "mov x2,#0\n        b publish"),
        "overwritten register",
    );
    refused(
        &valid.replace(
            "let answer=mov w2,w0",
            "cbnz w0,later\n        let answer=mov w2,w0",
        ),
        "missing producer",
    );
    let bypass = CHOICE
        .replace("        str answer", "    publish:\n        str answer")
        .replace("str w0,[x1]\n        ret", "b publish");
    refused(&bypass, "exit bypasses result");
}

// @ref LLP 0049.017.012.000#selecting-values-across-decisions
#[test]
fn nzcv_is_a_path_fact_even_at_the_same_physical_target() {
    let nested = "machine arm64 f abi align 32:
    clobber x0,nzcv
    inline fn inner(t:w):
        sets nzcv
        cmp t,#0
    inline fn outer(v:w):
        sets nzcv
        inner(t: v)
    entry:
        outer(v: w0)
        csel w0,w0,wzr,eq
        ret";
    Entry::parse(nested).unwrap();
    refused(
        &nested.replacen("sets nzcv", "clobber nzcv", 1),
        "missing exported nzcv",
    );
    refused(
        &nested.replace("sets nzcv\n        inner", "clobber nzcv\n        inner"),
        "requires live nzcv",
    );

    let early = "machine arm64 f abi align 32:
    clobber x0,nzcv
    inline fn guard(a:w,leave:label):
        sets nzcv
        cbz a,leave
        cmp a,#0
    entry:
        cmp w0,#0
        guard(a: w0,leave: done)
    done:
        csel w0,wzr,w0,ne
        ret";
    refused(early, "missing exported nzcv");
    let shared = early.replace(
        "cbz a,leave\n        cmp a,#0",
        "cmp a,#0\n        cbz a,leave",
    );
    Entry::parse(&shared).unwrap();
    refused(
        &shared.replace("sets nzcv", "clobber nzcv"),
        "requires live nzcv",
    );

    let join = "machine arm64 f abi align 32:
    clobber x0,nzcv
    entry:
        cbnz w0,set
        b join
    set:
        cmp w0,#0
    join:
        csel w0,w0,wzr,ne
        ret";
    refused(join, "requires live nzcv");
    let late = "machine arm64 f abi align 32:
    clobber x0,nzcv
    inline fn late(edit t:w):
        sets nzcv
        csel t,t,wzr,eq
        cmp t,#0
    entry:
        cmp w0,#0
        late(edit t: w0)
        ret";
    refused(late, "requires live nzcv");
}

#[test]
fn nzcv_only_the_first_consumer_duplicates_the_continuation() {
    let entry = "machine arm64 f abi align 32:\n    clobber x0,nzcv\n    entry:\n";
    let cmp = "        cmp w0,#0\n";
    let select = "        csel w0,w0,wzr,eq\n";
    let cycle = format!("{cmp}{select}");
    Entry::parse(&format!("{entry}{cmp}{}        ret", select.repeat(254))).unwrap();
    Entry::parse(&format!("{entry}{}        ret", cycle.repeat(8))).unwrap();
    refused(
        &format!("{entry}{}        ret", cycle.repeat(9)),
        "1024 path steps",
    );
    let cut = "machine arm64 f abi align 32:
    clobber x0,nzcv
    iterate visit index w1 remaining w2
    entry:
        cmp w0,#0
    visit:
        csel w0,w0,wzr,eq
        cbnz w2,visit
        ret";
    refused(cut, "requires live nzcv");
}

#[test]
fn split_replay_charges_the_whole_continuation() {
    // @ref LLP 0049.017.012.000#pure-conditional-values
    // Two setup instructions, 2 * (1 + ... + 128) at the compares
    // and selects, then 256 copies of two final instructions.
    let entry = |prefix: usize, pairs: usize, counted: bool| {
        let mut code = String::from("machine arm64 f abi align 32:\n    clobber x0,nzcv\n");
        if counted {
            code.push_str("    iterate visit index w1 remaining w2\n");
        }
        code.push_str("    entry:\n");
        code.push_str(&"        mov w0,#0\n".repeat(prefix));
        if counted {
            code.push_str("    visit:\n");
        }
        code.push_str(&"        cmp w0,#0\n        csel w0,w0,wzr,eq\n".repeat(pairs));
        code.push_str("        mov w0,#0\n        ret");
        code
    };
    for counted in [true, false] {
        assert!(Entry::parse(&entry(2, 8, counted)).unwrap().split_fits);
    }
    refused(&entry(3, 8, false), "1024 path steps");
    assert!(!Entry::parse(&entry(3, 8, true)).unwrap().split_fits);
    assert!(!Entry::parse(&entry(3, 120, true)).unwrap().split_fits);
}
