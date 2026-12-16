// Transfers are bounded independently of the size of the published result.
// The continuation, syntax, decimal rounding and emitted bytes belong to K.
const WINDOW: usize = 1 << 20;

pub(super) fn expand_parts(s: &str, window: usize) -> String {
    let mut state = [0; 9];
    let mut bytes = Vec::new();
    let mut buf = vec![0; window];
    while state[1] != 3 {
        let start = state[0] as usize;
        let part = &s.as_bytes()[start..s.len().min(start + window)];
        match k::lc_computed_expand_part(s.len() as u64, part, &mut state, &mut buf).unwrap() {
            -2 => panic!("balanced repeat()"),
            -3 => panic!("repeat(count, tracks)"),
            -4 => panic!("capacity overflow"),
            n => bytes.extend_from_slice(&buf[..usize::try_from(n).unwrap()]),
        }
    }
    String::from_utf8(bytes).unwrap()
}

fn word<'a>(s: &mut &'a str, window: usize) -> Option<&'a str> {
    let mut start = None;
    let mut pos = 0;
    while pos < s.len() {
        let limit = s.floor_char_boundary((pos + window).min(s.len()));
        let span = k::lc_computed_word_part(&s.as_bytes()[pos..limit], start.is_some()).unwrap();
        let first = pos + (span as u32) as usize;
        pos += (span >> 32) as usize;
        if first < limit && start.is_none() {
            start = Some(first);
        }
        if pos < limit {
            break;
        }
    }
    let item = start.map(|i| &s[i..pos]);
    *s = &s[pos..];
    item
}

fn reduced(s: &str, window: usize) -> Option<(Vec<u8>, &[u8])> {
    let data = s.as_bytes();
    let mut state = [0; 10];
    let mut digits = vec![0; 840];
    let mut at = 0;
    for part in data.chunks(window) {
        let n = k::lc_computed_prefix(part).unwrap() as usize;
        at += n;
        let last = n < part.len() || at == data.len();
        let size = k::lc_computed_digits_part(&part[..n], last, &mut state, &mut digits).unwrap();
        if size < 0 {
            return None;
        }
        if last {
            digits.truncate(size as usize);
            return Some((digits, &data[at..]));
        }
    }
    None
}

fn byte_equal(a: &[u8], b: &[u8], window: usize) -> bool {
    a.len() == b.len()
        && a.chunks(window)
            .zip(b.chunks(window))
            .all(|(x, y)| k::base_compare(x, y).unwrap() == 0)
}

pub(super) fn agree_parts(mut a: &str, mut b: &str, window: usize) -> bool {
    loop {
        match (word(&mut a, window), word(&mut b, window)) {
            (Some(x), Some(y)) => {
                let equal = if x.len().max(y.len()) <= window {
                    k::lc_computed_agree(x.as_bytes(), y.as_bytes()).unwrap()
                } else {
                    match (reduced(x, window), reduced(y, window)) {
                        (Some((p, u)), Some((q, v))) => {
                            byte_equal(u, v, window) && k::lc_computed_agree(&p, &q).unwrap()
                        }
                        _ => byte_equal(x.as_bytes(), y.as_bytes(), window),
                    }
                };
                if !equal {
                    return false;
                }
            }
            (None, None) => return true,
            _ => return false,
        }
    }
}

fn wide_difference(label: &str, index: usize, row: usize, a: &str, b: &str) -> String {
    if agree(a, b) {
        return String::new();
    }
    let separator = |browser| {
        text(96, |dst| {
            k::lc_observe_separator(index as u64, row as u32, browser, dst).unwrap()
        })
    };
    [label, &separator(false), a, &separator(true), b].concat()
}

fn large_page(s: &str) -> &str {
    &s[..s.floor_char_boundary(s.len().min(WINDOW))]
}

fn render_track(list: &[GridTrackSize], result: &mut String) {
    // Events expose the borrowed Rust enum shape. K writes both delimiters
    // and leaves. A pending sibling is a borrow, never a cloned subtree.
    enum Event<'a> {
        Node(&'a GridTrackSize),
        Mark(u32),
    }
    for (i, item) in list.iter().enumerate() {
        if i != 0 {
            result.push_str(&track_piece(4, &[]));
        }
        let mut todo = vec![Event::Node(item)];
        while let Some(event) = todo.pop() {
            match event {
                Event::Node(GridTrackSize::MinMax(pair)) => {
                    result.push_str(&track_piece(1, &[]));
                    todo.extend([
                        Event::Mark(3),
                        Event::Node(&pair.1),
                        Event::Mark(2),
                        Event::Node(&pair.0),
                    ]);
                }
                Event::Mark(tag) => result.push_str(&track_piece(tag, &[])),
                Event::Node(node) => {
                    let mut data = Vec::new();
                    grid_words(std::slice::from_ref(node), &mut data);
                    result.push_str(&track_piece(0, &data));
                }
            }
        }
    }
}

fn track_piece(tag: u32, data: &[u32]) -> String {
    text(128, |dst| {
        let n = k::lc_computed_track_part(tag, data, dst).unwrap();
        if n <= -1000 {
            decimal_error(&data[(-1000 - n) as usize..]);
        }
        n
    })
}

fn decimal_error(v: &[u32]) -> ! {
    panic!(
        "no decimal states the percentage AuthoredPercentage {{ coeff_lo: {}, coeff_hi: {}, exponent: {} }}",
        v[1], v[2], v[3] as i32
    );
}

fn grid_parts(list: &[GridTrackSize], repeat: Option<&GridAutoRepeat>) -> String {
    let split = repeat.map_or(list.len(), |r| {
        k::lc_computed_insert(r.at as u64, list.len() as u64).unwrap() as usize
    });
    let mut before = String::new();
    let mut after = String::new();
    // Complete explicit values first to preserve the original panic order.
    render_track(&list[..split], &mut before);
    render_track(&list[split..], &mut after);
    if let Some(r) = repeat {
        if !before.is_empty() {
            before.push_str(&track_piece(4, &[]));
        }
        before.push_str(&track_piece(if r.fit { 6 } else { 5 }, &[]));
        render_track(&r.tracks, &mut before);
        before.push_str(&track_piece(3, &[]));
        if !after.is_empty() {
            before.push_str(&track_piece(4, &[]));
        }
    }
    before.push_str(&after);
    before
}

pub(super) fn tree_parts(document: &Node) -> Vec<Vec<String>> {
    let (parent, text) =
        viewport().computed(Default::default(), &TextStyle::default(), Display::Block);
    let (b, t) = document.computed(parent.writing, &text, parent.display);
    let mut result = vec![engine(&b, &t)];
    let mut path = vec![(document, b, t, [0u64; 1])];
    while let Some((node, parent, text, cursor)) = path.last_mut() {
        let id = k::lc_observe_child(node.children.len() as u64, cursor).unwrap();
        if id == -1 {
            path.pop();
            continue;
        }
        let child = &(*node).children[usize::try_from(id).unwrap()];
        let (b, t) = child.computed(parent.writing, text, parent.display);
        result.push(engine(&b, &t));
        path.push((child, b, t, [0]));
    }
    result
}

fn merge_pages(entries: &[(&str, &Property)], left: Vec<usize>, right: Vec<usize>) -> Vec<usize> {
    let mut merged = Vec::with_capacity(left.len() + right.len());
    let (mut i, mut j) = (0, 0);
    while i < left.len() && j < right.len() {
        let (a, b) = (
            entries[left[i]].0.as_bytes(),
            entries[right[j]].0.as_bytes(),
        );
        let mut at = 0;
        let command = loop {
            let ea = a.len().min(at + WINDOW);
            let eb = b.len().min(at + WINDOW);
            let v = k::lc_observe_merge_keys(&a[at..ea], &b[at..eb], ea == a.len(), eb == b.len())
                .unwrap();
            if v != 0 {
                break v;
            }
            at += WINDOW;
        };
        merged.push(if command == 1 { left[i] } else { right[j] });
        i += (command & 1) as usize;
        j += (command >> 1) as usize;
    }
    merged.extend_from_slice(&left[i..]);
    merged.extend_from_slice(&right[j..]);
    merged
}

fn grid_source(style: &BoxStyle, axis: usize) -> (&[GridTrackSize], Option<&GridAutoRepeat>) {
    if axis < 2 {
        let list = if axis == 0 {
            &style.grid.columns
        } else {
            &style.grid.rows
        };
        (list, style.grid_container.auto_repeat[axis].as_ref())
    } else {
        (&style.grid_container.auto_tracks[axis - 2], None)
    }
}

fn large_grid(style: &BoxStyle, axis: usize) -> bool {
    let (list, repeat) = grid_source(style, axis);
    let mut left = 512;
    let mut stack = Vec::new();
    for item in list
        .iter()
        .chain(repeat.into_iter().flat_map(|r| &r.tracks))
    {
        stack.push(item);
        while let Some(node) = stack.pop() {
            if left == 0 {
                return true;
            }
            left -= 1;
            if let GridTrackSize::MinMax(pair) = node {
                stack.extend([&pair.0, &pair.1]);
            }
        }
    }
    false
}
