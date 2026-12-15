pub fn collapses(mode: WhiteSpace) -> bool {
    engine_k::te_collapses(mode as u32).unwrap()
}

pub fn wraps(mode: WhiteSpace) -> bool {
    engine_k::te_wraps(mode as u32).unwrap()
}

pub fn phase_two(mode: WhiteSpace) -> Trailing {
    match engine_k::te_phase_two(mode as u32).unwrap() {
        0 => Trailing::Remove,
        1 => Trailing::Hang,
        2 => Trailing::Keep,
        tag => panic!("invalid trailing tag {tag}"),
    }
}

pub fn collapse_normal(text: &str) -> alloc::borrow::Cow<'_, str> {
    use alloc::borrow::Cow;
    let src = text.as_bytes();
    match engine_k::te_collapse_normal(src, &mut []).unwrap() {
        -3 => Cow::Borrowed(text),
        -2 => {
            let mut dst = vec![0; src.len()];
            let n = engine_k::te_collapse_normal(src, &mut dst).unwrap();
            dst.truncate(usize::try_from(n).expect("normal whitespace refused"));
            Cow::Owned(String::from_utf8(dst).unwrap())
        }
        e => panic!("unexpected collapse request {e}"),
    }
}
