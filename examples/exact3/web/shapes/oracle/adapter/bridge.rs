mod k {
    include!(env!("BINDINGS"));
}

// A single K slice has a u32 length. For the JS writers, large fields
// travel by index. Only the small K-authored draft crosses the ABI.
fn indirect(op: u32, bytes: u64) -> bool {
    matches!(op, 1 | 2 | 3 | 10 | 20..=23 | 26 | 46 | 68..=70) && bytes >= 16 * 1024 * 1024
}

pub fn emit(op: u32, args: &[u32], fields: &[&str]) -> String {
    let bytes = fields.iter().map(|s| s.len() as u64).sum();
    let answer = if needs_pages(op, args, fields.len()) {
        paged(op, args, fields, PAGE)
    } else if indirect(op, bytes) {
        referenced(op, args, fields, 1024 * 1024)
    } else {
        flat(op, args, fields)
    };
    answer
}

// Only the host string grows beyond one K slice. Every page is a complete
// sequence of text and field references. Even an empty input can expand
// to billions of parameter names or schedule entries.
const PAGE: u32 = 16384;

fn stream(kind: u32, tail: &[u32], fields: &[&str], width: u32) -> String {
    let mut args = vec![kind, 0, 0, width];
    args.extend_from_slice(tail);
    let mut text = String::new();
    let mut index = 0u64;
    loop {
        args[1] = index as u32;
        args[2] = (index >> 32) as u32;
        let page = flat(72, &args, &[]);
        expand(&mut text, &page[1..], fields, false, 4);
        match page.as_bytes()[0] {
            b'.' => return text,
            b'+' => index += u64::from(width),
            _ => unreachable!(),
        }
    }
}

// The arm layout distinguishes 0, 1, 2 and more names. Preserve those
// cases and let K join the rest of each scope before the outer call.
// The slot body, property list, action list and captures stay separate.
fn grouped(op: u32, args: &[u32], fields: &[&str], width: u32) -> String {
    let (prefix, word) = if op == 10 { (7, 15) } else { (1, 9) };
    let mut compact = args.to_vec();
    let mut at = prefix;
    let mut lists = Vec::new();
    for i in word..word + 3 {
        let count = if i == 11 {
            fields.len() - at
        } else {
            args[i] as usize
        };
        let group = &fields[at..at + count];
        at += count;
        if i != 11 {
            compact[i] = count.min(3) as u32;
        }
        let rest = group.get(2..).unwrap_or_default();
        let n = rest.len() as u64;
        let names = if n > 0 {
            stream(0, &[n as u32, (n >> 32) as u32], rest, width)
        } else {
            String::new()
        };
        lists.push((group, names));
    }
    assert_eq!(at, fields.len());
    let mut refs = fields[..prefix].to_vec();
    for (group, names) in &lists {
        refs.extend(group.iter().take(2).copied());
        if group.len() > 2 {
            refs.push(names);
        }
    }
    referenced(op, &compact, &refs, 1024 * 1024)
}

pub fn paged(op: u32, args: &[u32], fields: &[&str], width: u32) -> String {
    match op {
        10 | 23 => grouped(op, args, fields, width),
        21 => stream(
            21,
            &[
                (fields.len() - 1).try_into().unwrap(),
                args[0],
                args[1],
                args[2],
            ],
            fields,
            width,
        ),
        28 => stream(28, args, &[], width),
        _ => unreachable!(),
    }
}

fn needs_pages(op: u32, args: &[u32], fields: usize) -> bool {
    match op {
        10 | 23 => fields > PAGE as usize,
        21 => fields > PAGE as usize || args[0] > PAGE,
        28 => args[1] > PAGE || args[2] > PAGE || args[4] > PAGE,
        _ => false,
    }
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
    if matches!(op, 68 | 70) {
        // Missing TestId and omitted key values are empty fields.
        for (raw, token) in fields.iter().zip(&mut refs) {
            if raw.is_empty() {
                *token = "";
            }
        }
    }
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
    assert!(!needs_pages(21, &[PAGE, 0, 0], 1));
    assert!(needs_pages(21, &[PAGE + 1, 0, 0], 1));
    assert!(needs_pages(28, &[0, 1, u32::MAX, 1, u32::MAX], 0));
    assert!(needs_pages(10, &[], 1usize << 32));
    assert!(needs_pages(23, &[], 1usize << 32));
    let large = PAGE + 1;
    let names = (0..large)
        .map(|i| format!("p{i}"))
        .collect::<Vec<_>>()
        .join(",");
    assert_eq!(
        emit(21, &[large, 1, 7], &[""]),
        format!("({names})=>{{$f[7]({names});}}")
    );
    assert_eq!(
        emit(28, &[0, 1, large, 1, 1, 1, 1, 1], &[]),
        "N".to_owned() + &"P".repeat(large as usize) + "ASE"
    );
    let f = vec!["a\0b"; large as usize];
    for (op, args) in [
        (23, vec![0, 1, 1, 1, 1, 1, 1, 1, 1, 200, 200]),
        (
            10,
            vec![
                1,
                2,
                0,
                0,
                0,
                1,
                1,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                200,
                200,
                large - 407,
                0,
                0,
                0,
                0,
                0,
            ],
        ),
    ] {
        assert_eq!(emit(op, &args, &f), flat(op, &args, &f));
    }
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
