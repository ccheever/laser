// Standalone reference pieces come from the pinned web crate, including
// each_runtime, replace_once, JSON quoting, inline escaping and URL encoding.
#[path = "webresources.rs"]
mod k;
use k::*;
include!("hook_ref.rs");
include!("select.rs");
mod sanitize {
    include!("escape.rs");
}
include!("quote.rs");
include!("parts.rs");
fn next(state: &mut u32) -> usize {
    *state = state.wrapping_mul(1664525).wrapping_add(1013904223);
    (*state >> 8) as usize
}
fn compare(buf: &[u8], got: i64, want: &str) {
    assert_eq!(got, want.len() as i64, "{want:?}");
    assert_eq!(&buf[..want.len()], want.as_bytes());
}
fn main() {
    let mut seed = 0x5a7e;
    let tokens = [
        "",
        "💿",
        "-->",
        ">\u{2028}",
        "\u{2029}",
        "</script>",
        "é",
        "?",
        "{",
        "}",
        "%",
        "-._~",
        "\"",
        "\\",
        "\r",
        "\t",
        "@",
        "\0",
        "z",
        "--",
    ];
    let anchors = [
        "catch{kind='Shape'}",
        "reply.message||'',",
        "node.onclick=row.press||null;",
        "node.onclick=row.press||null;",
    ];
    let mut dst = [0; 4096];
    let mut tmp = [0; 4096];
    let mut refused = 0;
    let mut misses = 0;
    let mut parts = 0;
    for i in 0..1_000_000 {
        let mut value = String::new();
        for _ in 0..next(&mut seed) % 12 {
            value.push_str(tokens[next(&mut seed) % tokens.len()]);
        }
        let name = tokens[next(&mut seed) % tokens.len()];
        let q = quote(&value);
        let n = web_resource_quote(value.as_bytes(), &mut tmp, &mut dst).unwrap();
        compare(&dst, n, &q);
        let url = format!("{name}{{{name}}}{{xxx}}{{{name}}}{{");
        let want = url.replace(&format!("{{{name}}}"), &encode(&value));
        let n =
            web_resource_substitute(url.as_bytes(), name.as_bytes(), value.as_bytes(), &mut dst)
                .unwrap();
        compare(&dst, n, &want);

        let phase = i % 4;
        let a = anchors[phase];
        let insert = format!("{value}{a}");
        let b=["catch(error){kind='Shape';reply.message=error.message}","reply.message?resource.source+': '+reply.message:'',",&insert,"node._press=row.press;node._door=e=>r.contains(node)?(node._press(e),'Accepted'):'Dropped';node.onclick=row.press?node._door:null;"][phase];
        let prefix = &a[..next(&mut seed) % a.len()];
        let src = format!(
            "{prefix}{name}{}{value}{prefix}",
            a.repeat(next(&mut seed) % 4)
        );
        let want = src.replace(a, b);
        let n = web_resource_runtime_patch(phase as u8, src.as_bytes(), value.as_bytes(), &mut dst)
            .unwrap();
        compare(&dst, n, &want);
        let names = [value.as_str(), name, prefix, a, name];
        let mut bytes = String::new();
        let ends = names.map(|s| {
            bytes.push_str(s);
            bytes.len() as u32
        });
        let target = [name, &value, prefix, a, &src, "none"][next(&mut seed) % 6];
        let want = names
            .iter()
            .position(|&s| s == target)
            .map_or(-4, |k| k as i64);
        if want < 0 {
            misses += 1;
        }
        assert_eq!(
            web_resource_fetch(target.as_bytes(), bytes.as_bytes(), &ends).unwrap(),
            want
        );

        let flat = phase & 1 != 0;
        let scoped = phase & 2 != 0;
        let mut source =
            format!("{value}function each(rows,key,emit){{key(v);return emit(v,id+':'+ordinal);}}");
        let hooks = [
            "rows,key,emit)",
            "key(v)",
            "return emit(v,id+':'+ordinal);",
            "function each(",
            "return emit(v,id+':'+ordinal,site);",
        ];
        let selected = hooks[next(&mut seed) % 5];
        match next(&mut seed) % 4 {
            0 => source.push_str(selected),
            1 => source = source.replace(selected, ""),
            2 => source = source.replace(selected, &selected[..selected.len() - 1]),
            _ => {}
        }
        let expected = each_runtime(&Plan(scoped), &source, flat);
        let got = web_resource_each_runtime(source.as_bytes(), flat as u8, scoped as u8, &mut dst)
            .unwrap();
        match &expected {
            Ok(s) => compare(&dst, got, s),
            Err(e) => {
                refused += 1;
                assert!((-8..=-4).contains(&got));
                let n = web_resource_hook_error((-got) as u32, &mut dst).unwrap();
                compare(&dst, n, e);
            }
        }
        if i < 16384 {
            assert_eq!(quote_parts(&value, 4 + i % 16), q);
            assert_eq!(each_parts(&source, flat, scoped, 36 + i % 32), expected);
            parts += 1;
        }
    }
    assert!(misses > 0 && refused > 0);
    println!("{{\"cases_per_family\":1000000,\"families\":[\"quote\",\"substitute\",\"runtime_patch\",\"fetch\",\"each\"],\"each_refused\":{refused},\"fetch_misses\":{misses},\"chunk_pairs\":{parts}}}");
}
