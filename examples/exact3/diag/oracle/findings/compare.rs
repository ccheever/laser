// The K client receives only raw inputs. Rust constructs the expected tree.
use exact_diag::{
    ids, Applicability, Class, Diagnostic, FileEdit, Fix, Range, Replacement, Severity,
};
use std::io::Write;

#[cfg(compare)]
mod k {
    include!(env!("CLIENT_ABI"));
}

fn literal(bytes: &[u8]) -> String {
    let mut s = String::from("b\"");
    for &b in bytes {
        if (32..127).contains(&b) && b != 34 && b != 92 {
            s.push(b as char);
        } else {
            s.push_str(&format!("\\x{b:02x}"));
        }
    }
    s + "\""
}

fn main() {
    let mut vectors = std::fs::File::create(std::env::args().nth(1).unwrap()).unwrap();
    let mut seed = 0x81b084bf52780317u64;
    let mut pick = |n: u32| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as u32 % n
    };
    let tokens = [
        "",
        "é",
        "\r\n",
        "😺x",
        "\u{0000}\u{001f}",
        "\\\"/",
        "\x08\t\n\x0c\r",
        "雪",
        "?",
        "a.exact",
        "0",
        " ",
    ];
    let mut pool = vec![];
    let mut words = vec![];
    #[cfg(compare)]
    let mut dst = vec![0; 8192];
    for i in 0..if cfg!(compare) { 1_000_000 } else { 32 } {
        let mut id = [
            ids::SESSION_EXPECTATION,
            ids::CHECK_FINDING,
            ids::SESSION_REFUSED,
        ][i % 3];
        let mut vals = [
            "not a match",
            "a.exact",
            "first",
            "b.exact",
            "String",
            "?",
            "é😺\n雪a\r\nz",
            "Nothing ran.",
            "Read the rule for session.expectation",
            "exact",
            "explain",
            "rev",
            "web",
            "fact",
            "doc",
        ];
        // flags, start, end, locations, argv, files, replacements, applicability, children
        let mut spec = [
            pick(256),
            pick(20),
            pick(20),
            pick(3),
            pick(4),
            pick(3),
            pick(3),
            pick(3) + 1,
            pick(4),
        ];
        if i == 0 {
            spec = [67, 8, 11, 0, 3, 0, 0, 3, 0];
        } else if i == 1 {
            spec = [255, 5, 1, 2, 3, 2, 2, 1, 3];
        } else if i == 2 {
            spec = [0, 0, 0, 0, 0, 0, 0, 3, 0];
        } else {
            for v in &mut vals {
                *v = tokens[pick(tokens.len() as u32) as usize];
            }
            if pick(3) == 0 {
                id.name = tokens[pick(tokens.len() as u32) as usize];
            }
            id.class = [
                Class::Finding,
                Class::Usage,
                Class::Environment,
                Class::Internal,
            ][pick(4) as usize];
            id.severity = [Severity::Error, Severity::Warning][pick(2) as usize];
        }
        let [flags, start, end, sites, argc, nfiles, nreps, app, kids] = spec;
        let [msg, file, note, other, expected, actual, text, lost, title, arg, verb, rev, host, fact, doc] =
            vals;
        let mut d = Diagnostic::new(id, msg);
        if flags & 1 != 0 {
            d = d.range(Range::in_text(file, text, start as usize, end as usize));
        }
        if flags & 2 != 0 {
            d = d.lost(lost);
        }
        if flags & 4 != 0 {
            d = d.expected(expected);
        }
        if flags & 8 != 0 {
            d = d.actual(actual);
        }
        if flags & 16 != 0 {
            d = d.host_fact(host, fact);
        }
        if flags & 32 != 0 {
            d.doc = doc.into();
        }
        for j in 0..sites {
            d = d.related(
                Range {
                    file: other.into(),
                    start: j as usize,
                    end: usize::MAX,
                    line: 2,
                    column: 11,
                },
                if j == 0 { note } else { actual },
            );
        }
        let applies = [
            Applicability::MachineApplicable,
            Applicability::PossiblyWrong,
            Applicability::None,
        ][app as usize - 1];
        if flags & 64 != 0 {
            d = d.fix(Fix::command(
                title,
                applies,
                [arg, verb, id.name].into_iter().take(argc as usize),
            ));
        }
        if flags & 128 != 0 {
            let files = (0..nfiles)
                .map(|j| FileEdit {
                    file: [file, other][j as usize].into(),
                    revision: rev.into(),
                    replacements: (0..nreps)
                        .map(|k| Replacement {
                            start: k as usize,
                            end: k as usize + 2,
                            text: if k == 0 { text.into() } else { note.into() },
                        })
                        .collect(),
                })
                .collect();
            d = d.fix(Fix::edit(note, applies, files));
        }
        if kids > 0 {
            let mut child = Diagnostic::new(id, note);
            if kids == 3 {
                child = child.consequence(Diagnostic::new(id, fact));
            }
            d = d.consequence(child);
            if kids >= 2 {
                d = d.consequence(Diagnostic::new(id, other));
            }
        }
        let want = serde_json::to_vec(&d).unwrap();
        pool.clear();
        words.clear();
        words.extend(spec);
        words.extend([id.class as u32 + 1, id.severity as u32 + 1]);
        for s in std::iter::once(id.name).chain(vals) {
            words.push(pool.len() as u32);
            pool.extend_from_slice(s.as_bytes());
        }
        words.push(pool.len() as u32);
        #[cfg(compare)]
        {
            let n = k::finding_case(&pool, &words, &mut dst).unwrap();
            assert!(
                n == want.len() as i64 && dst.starts_with(&want),
                "case {i} {d:?} got {n} {:?}",
                String::from_utf8_lossy(&dst[..want.len()])
            );
        }
        if i < 32 {
            writeln!(vectors,"\npub fn test_payload_{i}() -> bool:\n\tfacets no_gc, fuel\n\tvar w: FixedArray[u32,28]=fixed_new()").unwrap();
            for (j, x) in words.iter().enumerate() {
                writeln!(vectors, "\tw[{j}]={x}").unwrap();
            }
            writeln!(
                vectors,
                "\treturn replay(pool: {},words: w.as_slice(),want: {})",
                literal(&pool),
                literal(&want)
            )
            .unwrap();
        }
    }
    #[cfg(compare)]
    println!("1000000 finding payloads matched");
}
