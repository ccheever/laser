use exact_diag::{ids, render, Applicability, Class, Diagnostic, Fix, Range, Severity};
mod k {
    include!(env!("CLIENT_ABI"));
}
fn span(buf: &mut Vec<u8>, a: Option<&[u8]>) -> [u32; 2] {
    let Some(s) = a else { return [u32::MAX, 0] };
    let p = buf.len();
    buf.extend(s);
    [p as u32, s.len() as u32]
}
fn literal(s: &[u8]) -> String {
    let mut b = String::from("b\"");
    for &x in s {
        if (32..127).contains(&x) && x != 34 && x != 92 {
            b.push(x as char)
        } else {
            b.push_str(&format!("\\x{x:02x}"));
        }
    }
    b.push('"');
    b
}
fn main() {
    use std::io::Write;
    let mut vectors = std::fs::File::create(std::env::args().nth(1).unwrap()).unwrap();
    let mut state = 0x9e3779b97f4a7c15u64;
    let mut pick = |size: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state as usize) % size
    };
    let tokens = [
        "",
        "a",
        "ab",
        "a b",
        "x'y",
        "-_%./:@+,=Z9",
        "é",
        "雪",
        "\0",
        "a\nb",
    ];
    let mut pool = vec![];
    let mut words = vec![];
    let mut dst = vec![0; 8192];
    let mut list = vec![];
    for i in 0..1_000_000 {
        list.clear();
        pool.clear();
        words.clear();
        for j in 0..pick(5) {
            let mut id = ids::SESSION_WHY_UNANSWERED;
            id.name = ["web.static-required", "web.usage", "web.", "", id.name][pick(5)];
            id.class = [
                Class::Finding,
                Class::Usage,
                Class::Environment,
                Class::Internal,
            ][pick(4)];
            id.severity = [Severity::Error, Severity::Warning][pick(2)];
            let mut d = Diagnostic::new(id, tokens[pick(10)]);
            // Force equal and prefix keys while keeping the payload different.
            if j > 0 && i % 3 == 0 {
                let first: &Diagnostic = &list[0];
                d.id = first.id.clone();
                d.message = first.message.clone();
            }
            words.extend(span(&mut pool, Some(d.id.as_bytes())));
            words.extend([id.class as u32 + 1, id.severity as u32 + 1]);
            words.extend(span(&mut pool, Some(d.message.as_bytes())));
            let mut optional = || {
                if pick(3) == 0 {
                    None
                } else {
                    Some(tokens[pick(10)])
                }
            };
            let actual = optional();
            let lost = optional();
            let expected = optional();
            let host = optional();
            let fact = host.map(|_| optional().unwrap_or("web"));
            let doc = optional();
            let saved_doc = d.doc.clone();
            let doc = doc.or_else(|| (id.name != d.id).then_some(saved_doc.as_str()));
            let fix = optional();
            let note = optional();
            let file = optional();
            let related = note.map(|_| "related");
            for x in [actual, lost, expected, host, fact, doc, fix] {
                words.extend(span(&mut pool, x.map(str::as_bytes)));
            }
            if let Some(x) = actual {
                d = d.actual(x)
            }
            if let Some(x) = lost {
                d = d.lost(x)
            }
            if let Some(x) = expected {
                d = d.expected(x)
            }
            if let Some(x) = host {
                d = d.host_fact(x, fact.unwrap())
            }
            if let Some(x) = doc {
                d.doc = x.into()
            }
            let level = [
                Applicability::MachineApplicable,
                Applicability::PossiblyWrong,
                Applicability::None,
            ][pick(3)];
            let mut bytes = vec![];
            if let Some(x) = fix {
                let args: Vec<_> = (0..pick(5)).map(|_| tokens[pick(10)]).collect();
                for a in &args {
                    bytes.extend((a.len() as u32).to_le_bytes());
                    bytes.extend(a.as_bytes());
                }
                d = d.fix(Fix::command(x, level, args));
            }
            words.extend(span(&mut pool, Some(&bytes)));
            words.push(level as u32 + 1);
            for x in [note, file, related] {
                words.extend(span(&mut pool, x.map(str::as_bytes)));
            }
            let line = pick(1000) + 1;
            let column = pick(100) + 1;
            words.extend([line as u32, column as u32, 12]);
            if let Some(f) = file {
                d = d.range(Range {
                    file: f.into(),
                    start: 0,
                    end: usize::MAX,
                    line,
                    column,
                })
            }
            if let Some(x) = note {
                d = d.related(
                    Range {
                        file: "related".into(),
                        start: 1,
                        end: 2,
                        line: 1,
                        column: 12,
                    },
                    x,
                )
            }
            list.push(d);
        }
        list.sort_by(|a, b| (&a.id, &a.message, &a.actual).cmp(&(&b.id, &b.message, &b.actual)));
        let want: String = list.iter().map(render).collect();
        let n = k::web_batch(&pool, &words, &mut dst).unwrap();
        assert!(
            n == want.len() as i64 && dst.starts_with(want.as_bytes()),
            "web list {i} {list:?} expected {want:?} got {n} {:?}",
            String::from_utf8_lossy(&dst[..want.len()])
        );
        if i < 32 {
            if i != 0 {
                writeln!(vectors).unwrap();
            }
            writeln!(vectors,"pub fn test_web_{i}() -> bool:\n\tfacets no_gc, fuel\n\tvar w: FixedArray[u32,128]=fixed_new()").unwrap();
            for (idx, x) in words.iter().enumerate() {
                writeln!(vectors, "\tw[{idx}]={x}").unwrap();
            }
            write!(vectors,"\tvar dst: FixedArray[u8,4096]=fixed_new()\n\tlet s={}\n\tlet n=web_batch(pool: {},words: w.as_slice().take({}),edit dst: dst.as_mut_slice())\n\treturn n==as_i64(s.len) and dst.as_slice().eq_at(0,s)\n",literal(want.as_bytes()),literal(&pool),words.len()).unwrap();
        }
    }
    println!("1000000 web diagnostic lists matched");
}
