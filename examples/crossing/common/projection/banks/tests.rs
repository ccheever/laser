//! @ref LLP 0049.017.014#chunk-contracts
use super::{LASER, Trial, ready};

#[test]
fn inspect_immutable_doublewords_without_certifying_them() {
    if !ready() {
        return;
    }
    let t = Trial::new("doubleword-inputs");
    let source = include_str!("locate.lsrk");
    let plan = include_str!("locate.lsrm");
    let ask = |body: &str, ok| {
        t.write("entry.lsrm", body);
        t.run(
            LASER,
            &["query", "entry", "locate.lsrk", "entry.lsrm", "--json"],
            ok,
        )
    };
    t.write("locate.lsrk", source);
    let report = ask(plan, true);
    for field in [
        r#""root":0,"store":false,"bytes":8,"base":0,"index":8,"scale":8,"uxtw":true"#,
        r#""root":5,"store":true,"bytes":8"#,
        r#""selectable":false"#,
        r#""proved":false"#,
        r#""runtime_binding_verified":false"#,
    ] {
        assert!(report.contains(field), "{report}");
    }
    let load = "ldr tag,[ids,i,uxtw #3]";
    for (instruction, bytes, written) in [
        ("ldp x9,x8,[ids]", 16, "x9"),
        ("ldr q0,[ids]\n\t\tmov tag,#0", 16, "x9,v0"),
        ("ldp q0,q1,[ids]\n\t\tmov tag,#0", 32, "x9,v0,v1"),
        ("ldur tag,[ids,#4]", 8, "x9"),
        ("ldr tag,[ids,i,uxtw]", 8, "x9"),
    ] {
        // Inspection reports transfer widths. Neither offset alignment
        // nor element boundaries follow from a view root.
        let body = plan
            .replace(load, instruction)
            .replace("x9,nzcv", &format!("{written},nzcv"));
        let report = ask(&body, true);
        let access = format!(r#""root":0,"store":false,"bytes":{bytes},"base":0"#);
        assert!(report.contains(&access), "{report}");
    }
    for (from, to, reason) in [
        (load, "cmp needle,ids", "flags from view"),
        (load, "adds tag,ids,#8", "flags from view"),
        (load, "subs tag,ids,ids", "flags from view"),
        (load, "cbz ids,done", "branch needs scalar"),
        (load, "ldrb w9,[ids,x8]", "width disagrees"),
        (load, "tst ids,#8\n\t\tcset w9,ne", "expected data"),
        (
            load,
            "and tag,ids,#8\n\t\tcmp w9,#0\n\t\tcset w9,ne",
            "expected data",
        ),
        (load, "cmp ids,needle\n\t\tcset w9,lo", "flags from view"),
        (
            load,
            "mov x9,x1\n\t\tldr tag,[ids,x9,lsl #3]",
            "unspecified upper bits",
        ),
        (load, "ldr w9,[ids,i,uxtw #2]", "width disagrees"),
        (load, "ldp w9,w8,[ids]", "width disagrees"),
        (load, "str needle,[ids,i,uxtw #3]", "read-only root"),
        (load, "ldr tag,[ids,x1,lsl #3]", "unspecified upper bits"),
        (
            "str x8,[reply]",
            "str x8,[reply]\n\t\tldr tag,[ids]",
            "after result publication",
        ),
    ] {
        let err = ask(&plan.replace(from, to), false);
        assert!(err.contains(reason), "{err}");
    }
    for op in [
        "sub tag,ids,ids",
        "tst ids,#7\n\t\tb.ne done\n\t\tldr tag,[ids]",
    ] {
        ask(&plan.replace(load, op), true);
    }
    t.write("entry.lsrm", plan);
    let err = t.run(
        LASER,
        &[
            "query",
            "entry",
            "locate.lsrk",
            "entry.lsrm",
            "--proof-input",
            "--with-source",
        ],
        false,
    );
    assert!(err.contains("unsupported portable parameter"), "{err}");
    let err = t.run(
        LASER,
        &[
            "query",
            "entry",
            "locate.lsrk",
            "entry.lsrm",
            "--refine-bits",
            "4",
        ],
        false,
    );
    assert!(err.contains("refinement needs one u32"), "{err}");
    t.write(
        "locate.lsrk",
        &source.replace("ids:Slice", "edit ids:Slice"),
    );
    let err = ask(plan, false);
    assert!(err.contains("read-only u8/u64"), "{err}");
}

#[test]
fn doubleword_placements_and_result_slot_boundary() {
    if !ready() {
        return;
    }
    let t = Trial::new("doubleword-layout");
    let source = include_str!("locate.lsrk");
    let plan = include_str!("locate.lsrm");
    let ask = |src: &str, code: &str, ok| {
        t.write("locate.lsrk", src);
        t.write("entry.lsrm", code);
        t.run(
            LASER,
            &["query", "entry", "locate.lsrk", "entry.lsrm", "--json"],
            ok,
        )
    };
    let src = format!("{source}record Row size 8 align 8:\n\tticket: u64 at 0\n");
    let code = plan.replace("bind ids", "place ids=Row.ticket\n\tbind ids");
    let report = ask(&src, &code, true);
    for field in [
        r#""field":"ticket","size":8"#,
        r#""physical_placement""#,
        r#""layout_scalar_crosschecks":[false]"#,
    ] {
        assert!(report.contains(field), "{report}");
    }
    let src = source.replace("id:u64)", "id:u64,more:Slice[u8])");
    let code = plan.replace("reply=x5", "reply=x7");
    let report = ask(&src, &code, true);
    assert!(report.contains(r#""root":7,"store":true"#), "{report}");
    let err = ask(&src.replace("more:", "extra:u32,more:"), &code, false);
    assert!(err.contains("result pointer must fit"), "{err}");
}

#[test]
fn alignment_flags_survive_a_join_until_redefined() {
    if !ready() {
        return;
    }
    let t = Trial::new("alignment-join");
    let source = include_str!("locate.lsrk");
    let plan = include_str!("locate.lsrm");
    let ask = |op: &str, ok| {
        let choice = format!(
            "cbz count,aligned\n\t\tcmp needle,#0\n\t\tb merge\n\taligned:\n\t\ttst ids,#8\n\tmerge:\n\t\t{op}\n\t\tmov i,#0"
        );
        t.write("entry.lsrm", &plan.replacen("mov i,#0", &choice, 1));
        t.run(
            LASER,
            &["query", "entry", "locate.lsrk", "entry.lsrm", "--json"],
            ok,
        )
    };
    for (slice, load) in [
        ("Slice[u64]", "ldr tag,[ids]"),
        ("Slice[u32]", "ldr w9,[ids]"),
        ("edit ids:Slice[u32]", "ldr w9,[ids]"),
        ("Slice[u8]", "ldrb w9,[ids,x8]"),
    ] {
        let ty = if slice.starts_with("edit") {
            slice.to_string()
        } else {
            format!("ids:{slice}")
        };
        t.write(
            "locate.lsrk",
            &source
                .replace("ids:Slice[u64]", &ty)
                .replace("if ids[i]==id", "if as_u64(ids[i])==id"),
        );
        for op in [
            "cmp ids,needle",
            "subs tag,ids,ids",
            "mov tag,ids\n\t\tcmp tag,#8",
        ] {
            t.write("entry.lsrm", &plan.replace("ldr tag,[ids,i,uxtw #3]", op));
            let err = t.run(
                LASER,
                &["query", "entry", "locate.lsrk", "entry.lsrm", "--json"],
                false,
            );
            assert!(err.contains("flags from view"), "{slice} {op} {err}");
        }
        t.write(
            "entry.lsrm",
            &plan.replace(
                "ldr tag,[ids,i,uxtw #3]",
                &format!("sub tag,ids,ids\n\t\t{load}"),
            ),
        );
        t.run(
            LASER,
            &["query", "entry", "locate.lsrk", "entry.lsrm", "--json"],
            true,
        );
    }
    t.write("locate.lsrk", source);
    for op in ["cset w9,ne", "csel x9,x2,x4,eq", "ccmp w2,w4,#0,ne"] {
        let err = ask(op, false);
        assert!(err.contains("expected data"), "{err}");
    }
    ask("cmp needle,#0\n\t\tcset w9,ne", true);
}
