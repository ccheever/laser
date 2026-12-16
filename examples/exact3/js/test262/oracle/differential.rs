include!("engine_cases.rs");
include!("wire.rs");
include!("report.rs");
include!("suite_cases.rs");
include!("judgments.rs");
mod meta_bridge {
    use exact_js_test262::{
        meta::{Meta, Negative},
        Phase,
    };
    include!("adapter/meta.rs");
}
use exact_js_test262::meta;

fn check_text(s: &str) {
    let width = 1 + s.len() % 29;
    assert_eq!(
        meta_bridge::paged(s, width, false).map(|x| x.0),
        meta::parse(s),
        "{s:?}"
    );
    assert_eq!(
        meta_bridge::paged(s, width, true).unwrap().1,
        meta::opens_strict(s),
        "{s:?}"
    );
    assert_eq!(meta_bridge::parse(s), meta::parse(s), "{s:?}");
    assert_eq!(meta_bridge::opens_strict(s), meta::opens_strict(s), "{s:?}");
    assert_eq!(
        ffi::t262_selected(s.as_bytes()).unwrap(),
        selected(s),
        "{s:?}"
    );
}

fn differential(root: &Path, paths: &[String], limit: usize) {
    door_cases(limit);
    let long = "x".repeat((1 << 20) - 2);
    for input in [
        format!("/*{long}*/'use strict'"),
        format!("/*---flags: [a,{long}💡,b]---*/"),
        format!("/*---negative:\n  phase: {long}💡\u{7}---*/"),
        format!("{long}/*---includes:\n - z\n---*/"),
    ] {
        assert_eq!(meta_bridge::parse(&input), meta::parse(&input));
        assert_eq!(
            meta_bridge::opens_strict(&input),
            meta::opens_strict(&input)
        );
    }
    let mut m = meta::Meta::default();
    m.flags = vec![long.clone(), format!("{long}💡")];
    for name in [
        "",
        long.as_str(),
        &format!("{long}💡"),
        &format!("{long}💡x"),
    ] {
        assert_eq!(meta_bridge::flag_in(&m.flags, name), m.flag(name));
    }
    for text in [
        "/*---flags:\n - x\n  - \nincludes: [' a ', ' ' , # y \n b ,c]---*/",
        "/*---negative:\n  phase: parse\n  type: E\nnegative:\n  type: X---*/",
        "/*---negative:\n  phase: parse\n  type: E\nnegative:\n  phase: runtime---*/",
        "/*---negative:\n  phase: resolution\n  type: E---*/",
        "/*---negative:\n  phase: runtime\n  type: E---*/",
        "/*---negative:\n  phase: runtime-x\n  type: E---*/",
        "/*---flags: [one, 'two',\r\n   three]\nfeatures: y---*/",
        "//x\n/* y */ 'use strict'",
    ] {
        for width in 1..=17 {
            assert_eq!(
                meta_bridge::paged(text, width, false).map(|x| x.0),
                meta::parse(text),
                "{text}"
            );
            assert_eq!(
                meta_bridge::paged(text, width, true).unwrap().1,
                meta::opens_strict(text),
                "{text}"
            );
        }
    }
    for p in paths {
        if let Ok(s) = std::fs::read_to_string(root.join(p)) {
            check_text(&s);
        }
    }
    let mut seed = 262u64;
    let mut next = |n: usize| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 32) as usize % n
    };
    let words = [
        "",
        "flags:",
        "includes:",
        "features:",
        "negative:\n  phase: ",
        "  type: E",
        "  phase: ",
        "parse",
        "resolution",
        "runtime",
        " - ",
        " [a, b]",
        " [x,",
        "]",
        "\r\n",
        "\n",
        " #",
        " \t",
        "💡",
        "\u{2003}",
        "  type:",
        "/*---",
        "---*/",
        "//c\n",
        "/* hi */",
        "'use strict'",
        "\"use strict\"",
        "test/",
        ".js",
        "_FIXTURE",
        "test/staging/",
        "a",
        "'",
        "\0",
        " [one, 'two',\r\n   three]",
        "\nnegative:\n  phase: runtime\n  type: T\n",
        "noStrict",
    ];
    let mut count = 0;
    let mut stock = exact_js_test262::totals::Totals::default();
    let mut replay = report::Totals::default();
    stock.add("test/dir/f.js", &State::Passed);
    replay.add("test/dir/f.js", &State::Passed);
    for i in 0..limit {
        let mut s = String::new();
        if i % 3 == 0 {
            s.push_str("/*---\n");
        }
        for _ in 0..next(15) {
            s.push_str(words[next(words.len())]);
        }
        if i % 3 == 0 {
            s.push_str("\n---*/");
        }
        let v = (i as u64).wrapping_mul(1442695040888963407) as usize;
        let v = v.wrapping_mul(4294967311);
        let c = match i % 3 {
            0 => [v, 0, 1usize.wrapping_sub(v), 0, 0, 0, 0],
            1 => [v, v, 0, 0, 0, 0, v],
            _ => [v, 1, 2, 3, 4, v, usize::MAX],
        };
        let rows = std::collections::BTreeMap::from([("k".to_string(), c)]);
        assert_eq!(
            report::Totals::table(&rows),
            reference::Totals::table(&rows),
            "{c:?}"
        );
        let ledger = match i % 4 {
            0 => format!("#ignore\r\nb 1\na 2\nb {s}"),
            1 => format!("dir\t{s}\ndir 4 5"),
            _ => s.clone(),
        };
        assert_eq!(
            replay.compare(&ledger),
            stock.compare(&ledger),
            "{ledger:?}"
        );
        let state = match i % 4 {
            0 => State::Failed(s.clone()),
            1 => State::Refused(s.clone(), s.clone()),
            2 => State::Trapped(s.clone()),
            _ => State::Unsupported(s.clone()),
        };
        assert_eq!(
            report::reason(&state),
            reference::reason(&state),
            "{state:?}"
        );
        assert_eq!(report::directory(&s), reference::directory(&s), "{s:?}");
        let mut meta = meta::Meta::default();
        meta.flags = vec![s.clone(), "other".into(), String::new()];
        let flag = if i % 2 == 0 { s.as_str() } else { "raw" };
        assert_eq!(
            meta_bridge::flag_in(&meta.flags, flag),
            meta.flag(flag),
            "{s:?}"
        );
        check_text(&s);
        diff_suite(&s, i);
        check_wire(&s, i);
        compare_engine(&s, i);
        profile_case(i);
        count += 1;
    }
    for b in 0..=255u8 {
        let x = [b];
        assert_eq!(
            ffi::t262_parse(&x, &mut [0; 3]).unwrap() == -7,
            std::str::from_utf8(&x).is_err()
        );
    }
    println!("{count}");
}

fn bytes(s: &str) -> String {
    let mut a = String::from("b\"");
    for b in s.bytes() {
        if (32..127).contains(&b) && b != 34 && b != 92 {
            a.push(b as char);
        } else {
            a.push_str(&format!("\\x{b:02x}"));
        }
    }
    a.push('"');
    a
}

fn vectors() {
    judgments();
    engine_cases();
    profile_vectors();
    wire_cases();
    worker_vectors();
    report_cases();
    suite_cases();
    let inputs=["no block","/*---","/*---\n---*/","/*---\nnegative:\n  type: E\n---*/","/*---\nnegative:\n  phase: later\n  type: E\n---*/","/*---negative:\n  phase: resolution\n---*/","/*---\nfeatures: [a,\n  b]\nflags: [raw]\n---*/","// c\n/*---\nesid: x\ndescription: |\n  flags: [noStrict]\nincludes: [compareArray.js, propertyHelper.js]\nflags: [onlyStrict, async]\nfeatures:\n  - Symbol\n  - 'class-fields-public'\nnegative:\n  phase: parse\n  type: SyntaxError\n---*/\n","/*---\nflags: onlyStrict # x\nfeatures:\n\n  - ''\nnegative:\n  phase: runtime\n  type: T\n---*/","/*---negative:\n\tphase: resolution\n\ttype: Error\n---*/","// a\n/* b */ 'use strict';","\"use strict\"\n[0]","var x; 'use strict';","/*//","//","/* hi */\u{2003}'use strict'","/*---flags: [axy,'',b]\nincludes: a\nfeatures: []---*/",
        "/*-----*/", "/*----*/", "/*------*/", "/*---*/",
        "/*---negative:\n  phase: a\0b\n  type: E---*/",
        "/*---flags: [a # hidden,b#visible, c # x, 'd']---*/",
        "/*---flags:\n - hello # end\n - x#y\n - ''\nfeatures: ok---*/",
        "/*---negative:\n  phase: resolution\n  type: Z---*/",
        "/*---negative:\n  phase: runtime\n  type: X\nnegative:\n  type: Y---*/",
        "/*---negative:\n  phase: parse\n  type: X\nnegative:\n  phase: runtime---*/",
        "/*---negative:\n  phase: \\A\t\0\r\u{1}\u{301}\"\u{7f}\u{200b}X---*/",
        "/*---flags: a\nflags: b\nflags: c---*/",
        "/*---flags : nope\nflags:\n  - ok\n  -\n  - ignored---*/",
        "/*---features: [x, , ' ', '', \u{3000}\n\t- y\r\n]---*/",
        "/*---negative:\n  phase: parseX\n  type: E---*/",
        "/*---flags: [a, b\n  c---*/", "pre/*-----*/flags: x---*/",
        "/*---flags: [x] # ignored\n  features: [x]---*/",
        "/*---negative:\n  phase: parse\n  type: E\n  phase : runtime---*/",
        "/*---flags:\n \n - \"\"\n\t- x---*/",
        "//c\r'use strict'", "/* */ //hi\n\u{3000}\"use strict\"", "/*/",
        "/*---negative:\n  type: E\n  phase:\n---*/",
        "/*---flags: [a # hidden,b#visible, c # x, 'd']---*/'use strict'",
    ];
    for (i, s) in inputs.iter().enumerate() {
        check_text(s);
        println!(
            "pub fn test_meta_{i}() -> bool:\n\tlet s={}\n\tvar r: FixedArray[u32,96]=fixed_new()",
            bytes(s)
        );
        println!(
            "\tif t262_opens_strict(s)!={}: return false",
            meta::opens_strict(s)
        );
        println!("\tif not t262_check_pages(s): return false");
        println!("\tlet n=t262_parse(s:,edit rows: r.as_mut_slice())");
        match meta::parse(s) {
            Err(e) => {
                let code = match e.as_str() {
                    "no metadata block" => 1,
                    "unterminated metadata block" => 2,
                    "negative phase None" => 3,
                    "negative without a type" => 5,
                    _ => 4,
                };
                println!("\tvar msg: FixedArray[u8,256]=fixed_new()\n\tif n!=-{code}: return false\n\tlet len=t262_meta_error(status:n,phase:s.take(r[2]).tail(r[1]),edit dst:msg.as_mut_slice())\n\treturn t262_eq(a:msg.as_slice().take(len),b:{})",bytes(&e));
            }
            Ok(m) => {
                let lists = [m.includes, m.flags, m.features];
                let n = 3 + lists.iter().map(|v| 3 * v.len()).sum::<usize>();
                println!("\tif n!={n}: return false");
                if let Some(neg) = m.negative {
                    println!("\tif r[0]!={}: return false", neg.phase as u32 + 1);
                    println!(
                        "\tif not t262_eq(a:s.take(r[2]).tail(r[1]),b:{}): return false",
                        bytes(&neg.name)
                    );
                } else {
                    println!("\tif r[0]!=0: return false");
                }
                // These cases have their list keys in source order, which Rust's Meta discards.
                let mut order = [0, 1, 2];
                order.sort_by_key(|&k| {
                    s.find(["includes:", "flags:", "features:"][k])
                        .unwrap_or(usize::MAX)
                });
                if i == 7 {
                    order = [0, 1, 2];
                }
                let mut j = 3;
                for k in order {
                    for v in &lists[k] {
                        println!("\tif r[{j}]!={}: return false", k + 1);
                        println!(
                            "\tif not t262_flag(a:s.take(r[{}]).tail(r[{}]),b:{}): return false",
                            j + 2,
                            j + 1,
                            bytes(v)
                        );
                        j += 3;
                    }
                }
                println!("\treturn true");
            }
        }
    }
}
