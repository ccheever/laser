mod events {
    include!(concat!(env!("EXACT_ORACLE"), "/events.rs"));
}
use exact_session_host::*;
use sha2::{Digest, Sha256};
fn b(s: impl AsRef<[u8]>) -> String {
    let mut l = String::from("b\"");
    for x in s.as_ref() {
        l.push_str(&format!("\\x{x:02x}"))
    }
    l + "\""
}
fn case(name: &str, body: &str) {
    println!(
        "pub fn test_host_{name}() -> bool:\n\tfacets no_gc, fuel\n\t{}",
        body.replace('\n', "\n\t")
    );
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("timing") {
        return events::child();
    }
    if std::env::args().nth(1).as_deref() == Some("fail-time") {
        edit_timing::finish(
            Some(std::time::Instant::now()),
            "blocked",
            serde_json::Value::Null,
        );
        return;
    }
    events::events();
    events::launches();
    events::displays();
    let mut cases = vec![
        (String::new(), String::new()),
        ("é日".into(), "ê日".into()),
        ("x\nA".into(), "x\nAB".into()),
        ("🧰\nxé".into(), "🧰\ny©".into()),
        ("a\nb\n".into(), "a\n".into()),
    ];
    cases.push(("aé".into(), "aê".into()));
    let mut seed = 126u32;
    for _ in 0..15 {
        let mut word = || {
            (0..9)
                .map(|_| {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    ['a', 'é', '🧰', '\n'][(seed >> 30) as usize]
                })
                .collect::<String>()
        };
        cases.push((word(), word()));
    }
    for (i, (a, z)) in cases.iter().enumerate() {
        let old = splice_range(a, z);
        let mut code = format!(
            "var span: FixedArray[u32, 4]=fixed_new()\nlet a={}\nlet z={}\nif host_splice(before: a, after: z)!={}: return false\nlet change=host_changed(before: a, after: z, edit span: span.as_mut_slice())\n",
            b(a),
            b(z),
            ((old.start as u64) << 32) | old.end as u64
        );
        if let Some(input) = BuildInput::changed("x", a, z) {
            code += "if change!=1: return false\n";
            for (j, x) in input.range.unwrap().iter().enumerate() {
                code += &format!("if span[{j}]!={x}: return false\n");
            }
        } else {
            code += "if change!=0: return false\n"
        }
        code += &format!(
            "var hex: FixedArray[u8, 16]=fixed_new()\nif not host_revision(design: a, source: z, edit dst: hex.as_mut_slice()): return false\nreturn base_compare(a: hex.as_slice(), b: {})==0",
            b(revision_of(a.as_bytes(), z.as_bytes()))
        );
        case(&format!("edit_{i}"), &code);
    }
    for (i, start) in [2, 1, 9, 2].into_iter().enumerate() {
        let sha = if i == 3 {
            "0".repeat(64)
        } else {
            format!("{:x}", Sha256::digest("é🧰!"))
        };
        let edit = SourceSplice {
            file: "x".into(),
            start,
            was: "a".into(),
            written: "🧰".into(),
            after_sha256: sha,
        };
        let mut code = format!(
            "var dst: FixedArray[u8, 16]=fixed_new()\nlet n=host_apply(before: {}, was: b\"a\", written: {}, sha: {}, start: {start}, edit dst: dst.as_mut_slice())\n",
            b("éa!"),
            b("🧰"),
            b(&edit.after_sha256)
        );
        match edit.apply("éa!") {
            Ok(s) => {
                code += &format!(
                    "let v=dst.as_slice()\nreturn n=={} and base_compare(a: v.take({}), b: {})==0",
                    s.len(),
                    s.len(),
                    b(s)
                )
            }
            Err(_) => code += "return n==-2",
        }
        case(&format!("apply_{i}"), &code)
    }
    let record = BuildRecord {
        target: "ios/publication".into(),
        key: "a".repeat(64),
        previous_key: None,
        steps: vec![BuildStep {
            name: "hello.plan".into(),
            status: BuildStatus::Rebuilt,
            inputs: vec![],
            reason: Some("compiled".into()),
            elapsed_ms: Some(42),
        }],
        publication: None,
    };
    case(
        "timing",
        &format!(
            "return host_timings(ios: false, clear: false, present: true)=={} and host_timings(ios: false, clear: true, present: true)=={}",
            record.steps[0].elapsed_ms().is_some(),
            record.without_timings().steps[0].elapsed_ms().is_some()
        ),
    );
    events::builds(record);
}
