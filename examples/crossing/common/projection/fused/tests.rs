//! @ref LLP 0049.017.014#register-returns
use super::{LASER, Trial, ready};

const K: &str = include_str!("read_word.lsrk");
const PLAN: &str = include_str!("read_word.lsrm");

#[test]
fn private_call_has_only_the_requested_abi() {
    if !ready() {
        return;
    }
    let t = Trial::new("private-call");
    t.write("call.lsrk", K);
    let ask = |body: &str, ok| {
        t.write("call.lsrm", body);
        t.run(
            LASER,
            &["query", "entry", "call.lsrk", "call.lsrm", "--json"],
            ok,
        )
    };
    let report = ask(PLAN, true);
    for field in [
        r#""private_registers":"x0,w1,x2,x3,x4,x5,w6,x7,w10,x11,w12,w13,w14 -> x0""#,
        r#""caller_binding","no_veneer""#,
        r#""root":7,"store":false,"bytes":4"#,
        r#""root":11,"store":false,"bytes":4"#,
        r#""proved":false,"selectable":false,"runtime_binding_verified":false"#,
    ] {
        assert!(report.contains(field), "{report}");
    }
    for (from, to, why) in [
        ("x0,w1", "x0,w0", "overlapping register"),
        ("x0,w1", "x0,x1", "wrong width"),
        ("x0,w1", "w0,w1", "wrong width"),
        ("w14 ->", "w14,x17 ->", "extra input"),
        (",w14 ->", " ->", "missing input"),
        ("-> x0", "-> w0", "wrong result"),
        ("-> x0", "-> x17", "undefined"),
        ("-> x0", "-> x18", "expected a register"),
        ("-> x0", "-> x00", "expected a register"),
        ("-> x0", "-> x5", "expected data"),
        ("pitch,x9", "pitch,x13", "unspecified upper bits"),
        ("pitch,x9", "pitch,x5", "expected data"),
    ] {
        let err = ask(&PLAN.replace(from, to), false);
        assert!(err.contains(why), "{from} => {to} {err}");
    }
    ask(&PLAN.replace("pitch,x9", "pitch,xzr"), true);
    ask(&PLAN.replace("pitch,x9", "pitch,x8"), true);
    let public = PLAN
        .lines()
        .filter(|s| !s.contains("registers "))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(ask(&public, false).contains("result pointer must fit"));
    t.write("call.lsrm", PLAN);
    for last in [&["--proof-input"][..], &["--refine-bits", "3"]] {
        let mut args = vec!["query", "entry", "call.lsrk", "call.lsrm"];
        args.extend_from_slice(last);
        let err = t.run(LASER, &args, false);
        assert!(err.contains("private registers"), "{err}");
    }
    t.write("call.lsrk", &K.replace("@export_abi\npub fn", "fn"));
    ask(PLAN, true);
    t.write(
        "call.lsrk",
        &format!("{K}\nrecord Slot size 4 align 4:\n\tpc:u32 at 0\n"),
    );
    let err = ask(
        &PLAN.replace("bind ids", "place pins=Slot.pc\n\tbind ids"),
        false,
    );
    assert!(err.contains("record placement assumes"), "{err}");
    t.write("call.lsrk", super::K);
    t.write(
        "call.lsrm",
        &super::CODE.replace("entry:", "registers x0,w1,w2 -> w0\n\tentry:"),
    );
    let err = t.run(
        LASER,
        &[
            "build",
            "call.lsrk",
            "--release",
            "--prove-asm",
            "--machine-entry",
            "call.lsrm",
            "--emit-abi",
            "denied",
            "--static-lib",
            "denied/lib.a",
        ],
        false,
    );
    assert!(
        err.contains("private registers require standalone"),
        "{err}"
    );
    assert!(!t.0.join("denied").exists(), "{err}");
}

#[test]
fn result_can_reuse_an_input_but_cannot_widen_its_unknown_bits() {
    if !ready() {
        return;
    }
    let t = Trial::new("private-return");
    let ask = |ty: &str, result: &str, instruction: &str, ok| {
        t.write("f.lsrk",&format!("@export_abi\npub fn f(x:u32)->{ty}:\n\tfacets no_gc, fuel\n\tcertify no_alloc\n\treturn as_{ty}(x)\n"));
        let writes = if instruction.contains("umaddl") {
            "x16"
        } else {
            "x17"
        };
        t.write("f.lsrm",&format!("machine arm64 f abi align 4:\n\tclobber {writes}\n\tregisters w16 -> {result}\n\tentry:\n\t\t{instruction}\n\t\tret\n"));
        t.run(LASER, &["query", "entry", "f.lsrk", "f.lsrm", "--json"], ok)
    };
    ask("u32", "w16", "mov x17,x16", true);
    ask("u32", "w17", "mov x17,x16", true);
    ask("u64", "x17", "mov w17,w16", true);
    let join = "mov x17,x16\n\t\tcbz w16,done\n\t\tmov w17,#0\n\tdone:\n\t\tmov x17,x17";
    assert!(ask("u64", "x17", join, false).contains("unspecified upper bits"));
    for prefix in ["", "cbz w16,join\n\t\tmov w16,#0\n\tjoin:\n\t\t"] {
        let madd = format!("{prefix}umaddl x16,w16,w16,x16");
        assert!(ask("u64", "x16", &madd, false).contains("unspecified upper bits"));
        ask("u64", "x16", &madd.replace(",x16", ",xzr"), true);
    }
    for result in ["x16", "x17"] {
        assert!(ask("u64", result, "mov x17,x16", false).contains("unspecified upper bits"));
    }
}
