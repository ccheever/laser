// A seeded plan per iteration. The stock public functions supply every answer.
use contract::{RustOptions, ValueCrate};
use exact_plan::{TypeKind, builder::PlanBuilder};
#[path = "adapter/view.rs"]
mod view;
mod cli_k {
    include!(env!("EMIT_BINDINGS"));
}
mod project {
    use super::cli_k;
    include!("adapter/project.rs");
}
fn main() {
    let limit: u32 = std::env::args().nth(1).unwrap().parse().unwrap();
    let base = contract::compile("component App\n  view\n    text \"test\"\n").unwrap();
    let mut with_calls = 0;
    let mut competing = 0;
    let mut boundary = 0;
    let mut op_calls = 0;
    let mutation = contract::compile("type ResultRow = {\n  value: number,\n}\ncomponent App\n  mutation outcome as shape ResultRow\n  view\n    text \"hi\"\n").unwrap();
    let mut seed = 191u32;
    let mut dst = vec![0u8; 65536];
    let mut tape = Vec::new();
    let mut refused = [0usize; 6];
    let mut checks = 0;
    let mut inputs = 0;
    let mut anonymous_refusals = 0;
    for i in 0..limit {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let byte = (i & 255) as u8;
        let raw = [b'a', byte, b'z'];
        let valid = std::str::from_utf8(&raw).is_ok();
        assert_eq!(
            cli_k::cli_emit_utf8(&raw).unwrap(),
            valid,
            "utf8 {i}: {raw:?}"
        );
        let mut order = [0; 3];
        let indices = [0, 1, 2, 3];
        let n = cli_k::cli_emit_exports(&raw, &indices, &mut order).unwrap();
        assert_eq!(n, if valid { 3 } else { -2 }, "exports {i}: {raw:?}");
        if valid {
            assert_eq!(order, [0, 1, 2]);
        }
        let n = cli_k::cli_emit_records(&raw, &indices, &mut order).unwrap();
        if valid {
            let mut rust = std::collections::BTreeMap::new();
            for (j, c) in raw.iter().enumerate() {
                rust.entry(c).or_insert(j as u32);
            }
            assert_eq!(n, rust.len() as i64, "records {i}: {raw:?}");
            assert!(
                rust.values()
                    .copied()
                    .eq(order[..n as usize].iter().copied()),
                "{i}: {raw:?}"
            );
        } else {
            assert_eq!(n, -2);
        }
        let word = format!(
            "{}{}",
            [
                "",
                "$",
                "__",
                "9",
                "A-B",
                "class",
                "界",
                "\n",
                "_",
                "e\u{301}",
                "x\u{2028}"
            ][seed as usize % 11],
            seed
        );
        let key = match i % 23 {
            0 => "a-b",
            1 => "r#type",
            2 => "",
            3 => "type",
            4 => "myKey",
            _ => word.as_str(),
        };
        let with_action = i % 17 == 0;
        let mut b = PlanBuilder::from_plan(if with_action { mutation.clone() } else { base.clone() });
        if with_action {
            use exact_plan::{MutationsId, Stdlib, asm::Asm};
            let mut asm = Asm::new();
            asm.list(0).call(Stdlib::Length).send(MutationsId(0), b.str(&word), 1);
            let body = b.code(asm);
            b.action("run", &[], &[], body);
            op_calls += 1;
        }
        let mut ty = b.primitive(TypeKind::String);
        if i % 7 == 0 {
            ty = b.string_enum(&["A".into(), word.clone(), "B".into()]);
        }
        if seed & 8 != 0 {
            ty = b.option(ty);
        }
        if seed & 16 != 0 {
            ty = b.list(ty);
        }
        let shape = match i % 41 {
            0 => "ContractValue",
            1 => "ContractJson",
            2 => "dispatch_source",
            3 => "Sources",
            4 => "Dup",
            5 => { boundary += 1; "__" },
            6 => "_",
            7 => "__x",
            _ => "Input",
        };
        let row = b.record(shape, &[(key, ty)]);
        let source = b.source("invoke", &[row], row);
        let value = match i % 19 {
            0 => "null".into(),
            1 => "{}".into(),
            2 => format!("{{\"owner\":\"\\u{:04x}\"}}", byte),
            3 => format!("{{\"owner\":\"x{}y\"}}", char::from(byte)),
            4 => format!("{{\"owner\":true,\"owner\":\"{seed}\"}}"),
            5 => "{\"json\":{\"answers\":true,\"options\":[\"myKey\",null]}}".into(),
            6 => "{\"owner\":\"\\ud83d\\ude03\"}".into(),
            7 => "{\"owner\":\"\\udc00\"}".into(),
            8 => "{\"toolInputs\":[null,1,true,[],{},\"x\"]}".into(),
            9 => {
                format!("{{\"toolInputs\":[{{\"z\":{seed},\"a\":[]}},{{\"a\":[],\"z\":{seed}}}]}}")
            }
            10 => format!("{{\"toolInputs\":[{seed},false]}}!"),
            11 => "{\n\"owner\": \"\\t\\n\\r\\u0000\", \"toolInputs\": [false]\n}".into(),
            12 => format!(
                "{{\"owner\":\"{}\"}}",
                "a".repeat(if i < 32 { 4096 } else { seed as usize % 64 })
            ),
            13 => format!(
                "{{\"toolInputs\":[{}0{}]}}",
                "[".repeat((i % 131) as usize),
                "]".repeat((i % 131) as usize)
            ),
            14 => "{\"toolInputs\":false,\"json\":{},\"owner\":\"\"}".into(),
            15 => format!("{{\"toolInputs\":[{}]}}", seed),
            16 => format!("{{\"owner\":\"{seed}\",\"items\":[1,2,"),
            17 => "{\"toolInputs\":[{\"nested\":[{\"a\":\"x\"}]}]}".into(),
            _ => format!("{{\"owner\":\"{seed}\"}}"),
        };
        b.module(
            source,
            ("sample", "@fixture/sample"),
            "call",
            i % 3 == 0,
            i % 3 == 1,
            "never",
            "",
            &value,
        );
        let flags = if i % 5 == 0 {
            // Distinct anonymous rows that normalize to the same spelling.
            // Alternate return-only, competing and wrapped failures.
            let ret = b.record("", &[(key, ty)]);
            let arg = b.record("", &[("other", ty)]);
            let nested = b.list(ret);
            let result = if i % 3 == 2 { nested } else { ret };
            let first = if i % 3 == 0 { ty } else { arg };
            b.source(&format!("read{seed}"), &[first], result);
            [6, 7, 14, 15][(seed >> 8) as usize % 4]
        } else {
            b.source(&format!("read{seed}"), &[ty], row);
            seed & 15
        };
        if i % 41 == 4 {
            b.record("Dup", &[("other", ty)]);
        }
        if i % 7 == 0 {
            for token in ["param", "param.", "accent", "accent", &word] {
                b.theme_entry(token, "", "#ffffff");
            }
        }
        // Keep these shapes out of the source roots so the call set
        // can remove a declaration. Vary indirect reach independently.
        let opt = b.record("Opt", &[("field", ty)]);
        if seed & 32 != 0 { b.record("Outer", &[("child", opt)]); }
        let mut names = std::collections::BTreeSet::new();
        if seed & 64 != 0 { names.insert("Opt".to_owned()); with_calls += 1; }
        if seed & 128 != 0 { names.insert("Missing".to_owned()); }
        if i % 41 == 0 || i % 41 == 3 {
            b.record("ContractJson", &[("value", ty)]);
            if shape == "Sources" { b.record("dispatch_source", &[("value", ty)]); }
            competing += 1;
        }
        let calls: Vec<_> = names.iter().cloned().collect();
        let ready = b.finish().unwrap();
        let p = &ready;
        let extras = [word.clone()];
        for (index, mode) in [18, 19, flags, 16, 17, 20].into_iter().enumerate() {
            let opts = RustOptions {
                value_crate: if mode & 1 == 1 {
                    ValueCrate::Plan
                } else {
                    ValueCrate::DataSeam
                },
                emit_value: mode & 2 != 0,
                emit_sources: mode & 4 != 0,
                emit_json: mode & 8 != 0,
            };
            let expected = match mode {
                18 => contract::rust(p, &names),
                19 => contract::rust_json(p, &names),
                16 => contract::module_rust(p),
                17 => contract::typescript(p),
                20 => contract::typescript_exporting(p, Some(&extras), &extras),
                _ => contract::rust_with_options(p, &names, &opts),
            };
            let input = if mode == 20 {
                project::project(p, &extras, Some(&extras))
            } else if mode < 16 || matches!(mode, 18 | 19) {
                project::project(p, &calls, None)
            } else {
                project::project(p, &[], None)
            };
            tape.resize(input.len(), 0);
            let want = match &expected {
                Ok(s) => s,
                Err(s) => {
                    refused[index] += 1;
                    if s.ends_with(" is a record with no shape name") {
                        anonymous_refusals += 1;
                    }
                    s
                }
            };
            dst.resize(dst.len().max(want.len() + 1), 0);
            let n = match mode {
                18 => cli_k::cli_rust(&input, &mut dst),
                19 => cli_k::cli_rust_json(&input, &mut dst),
                16 => cli_k::cli_module_rust(&input, &mut dst),
                17 => cli_k::cli_typescript(&input, &mut tape, &mut dst),
                20 => cli_k::cli_typescript_exporting(&input, &mut tape, &mut dst),
                _ => cli_k::cli_rust_with_options(&input, mode, &mut dst),
            };
            if n.as_ref().ok().copied() != Some((want.len() + 1) as i64)
                || dst[0] != expected.is_err() as u8
                || &dst[1..1 + want.len()] != want.as_bytes()
            {
                let at = dst[1..]
                    .iter()
                    .zip(want.bytes())
                    .position(|(a, b)| *a != b)
                    .unwrap_or(want.len());
                let begin = at.saturating_sub(40);
                panic!(
                    "iteration {i} mode {mode} calls {calls:?} shape {shape:?} seed {seed} key {key:?} substitute {value:?} offset {at} got {n:?} {:?}, expected {} {:?}",
                    String::from_utf8_lossy(&dst[1 + begin..1 + (at + 110).min(dst.len() - 1)]),
                    want.len(),
                    String::from_utf8_lossy(&want.as_bytes()[begin..(at + 110).min(want.len())])
                );
            }
            checks += 1;
        }
        inputs += 1;
        if inputs % 100000 == 0 {
            eprintln!("checked {inputs} plans");
        }
    }
    assert!(inputs < 1000 || anonymous_refusals > 0);
    assert!(inputs < 1000 || [with_calls, competing, boundary, op_calls].into_iter().all(|n| n > 0));
    println!("Opt hidden {with_calls} competing {competing} exact __ {boundary} opcode33 {op_calls}");
    println!("anonymous refusals {anonymous_refusals}");
    println!("refusals {refused:?}\nwriter calls {checks}\nplans {inputs}");
}
