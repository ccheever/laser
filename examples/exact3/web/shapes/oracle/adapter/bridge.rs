mod k {
    include!(env!("BINDINGS"));
}

// A single K slice has a u32 length. For the JS writers, large fields
// travel by index. Only the small K-authored draft crosses the ABI.
fn indirect(op: u32, bytes: u64) -> bool {
    matches!(op, 1 | 2 | 3 | 10 | 20..=23 | 26) && bytes >= 16 * 1024 * 1024
}

pub fn emit(op: u32, args: &[u32], fields: &[&str]) -> String {
    let bytes = fields.iter().map(|s| s.len() as u64).sum();
    let answer = if indirect(op, bytes) {
        referenced(op, args, fields, 1024 * 1024)
    } else {
        flat(op, args, fields)
    };
    answer
}

fn flat(op: u32, args: &[u32], fields: &[&str]) -> String {
    let mut ends = vec![0];
    let mut store = String::new();
    for s in fields {
        store.push_str(s);
        ends.push(store.len().try_into().expect("K field store exceeds u32"));
    }
    let mut dst = vec![0; store.len().saturating_add(64).min(u32::MAX as usize)];
    loop {
        let n = if op == 67 && store.len() > 4096 && args.is_empty() && fields.len() == 1 {
            let mut tape = vec![0; store.len()];
            k::web_shapes_json(store.as_bytes(), &mut tape, &mut dst).unwrap()
        } else {
            k::web_shapes_emit(op, args, &ends, store.as_bytes(), &mut dst).unwrap()
        };
        if n == -1 {
            let capacity = dst.len().saturating_mul(2).min(u32::MAX as usize);
            assert!(capacity > dst.len(), "K draft exceeds u32");
            dst.resize(capacity, 0);
            continue;
        }
        dst.truncate(usize::try_from(n).unwrap());
        return String::from_utf8(dst).unwrap();
    }
}

// Never scan inserted text for handles. Only K literals and handles
// occur in the draft, so even NULs in the source are unambiguous.
fn expand(dst: &mut String, mut draft: &str, fields: &[&str], quote: bool, chunk: usize) {
    while let Some((literal, next)) = draft.split_once('\0') {
        dst.push_str(literal);
        let (index, rest) = next.split_once('\0').unwrap();
        let i = index.parse::<usize>().unwrap();
        let field = fields[i];
        if quote && i == 0 {
            let mut start = 0;
            while start < field.len() {
                let mut end = (start + chunk).min(field.len());
                while !field.is_char_boundary(end) {
                    end -= 1;
                }
                // The escape predicate needs two preceding bytes. Extend
                // the overlap backwards to a complete UTF-8 scalar.
                let mut from = start.saturating_sub(2);
                while !field.is_char_boundary(from) {
                    from -= 1;
                }
                dst.push_str(&flat(65, &[], &[&field[from..start], &field[start..end]]));
                start = end;
            }
        } else {
            dst.push_str(field);
        }
        draft = rest;
    }
    dst.push_str(draft);
}

pub fn frame(data: &str) -> (&str, &str) {
    let (n, rest) = if let Some(s) = data.strip_prefix('+') {
        s.split_at(20)
    } else {
        data.split_at(10)
    };
    rest.split_at(n.parse().unwrap())
}

fn header(bytes: usize) -> String {
    if bytes as u64 > 9_999_999_999 {
        format!("+{bytes:020}")
    } else {
        format!("{bytes:010}")
    }
}

pub fn referenced(op: u32, args: &[u32], fields: &[&str], chunk: usize) -> String {
    assert!(chunk >= 4);
    let handles = (0..fields.len())
        .map(|i| format!("\0{i}\0"))
        .collect::<Vec<_>>();
    let mut refs = handles.iter().map(String::as_str).collect::<Vec<_>>();
    if op == 26 {
        // K still checks the first scalar and decides whether to quote.
        refs[0] = &fields[0][..fields[0].chars().next().map_or(0, char::len_utf8)];
        refs.push(&handles[0]);
    }
    let draft = flat(op, args, &refs);
    let (at, count) = match op {
        10 if !draft.starts_with('E') => (
            if draft.starts_with('S') {
                draft.find('\n').unwrap() + 1
            } else {
                2
            },
            draft.as_bytes()[1] - b'0',
        ),
        23 if draft.starts_with('1') => (1, 1),
        _ => (0, 0),
    };
    let mut dst = draft[..at].to_owned();
    let mut rest = &draft[at..];
    for _ in 0..count {
        let (body, next) = frame(rest);
        let mut expanded = String::new();
        expand(&mut expanded, body, fields, false, chunk);
        dst.push_str(&header(expanded.len()));
        dst.push_str(&expanded);
        rest = next;
    }
    expand(&mut dst, rest, fields, op == 26, chunk);
    dst
}

#[cfg(bridge_checks)]
pub fn check_limits() {
    for n in [
        u32::MAX as u64 - 1,
        u32::MAX as u64,
        1 << 32,
        (1 << 32) + 1,
        10_000_000_000,
    ] {
        assert!(indirect(10, n) && indirect(23, n) && indirect(26, n));
        assert_eq!(
            header(n as usize)
                .trim_start_matches('+')
                .parse::<u64>()
                .unwrap(),
            n
        );
    }
    assert!(!indirect(10, 16 * 1024 * 1024 - 1));
    assert!(indirect(10, 16 * 1024 * 1024));
    assert_eq!(frame("+00000000000000000002éz"), ("é", "z"));
}
