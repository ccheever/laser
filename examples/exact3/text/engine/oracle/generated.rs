// Compare fresh bytes with the stock crate. Fail on the first differing case.
use super::breaks::Names;
use engine_k as k;
use exact_text::{
    grapheme,
    items::{ItemKind, Items},
    linebreak, whitespace,
};
use std::borrow::Cow;

// A virtual byte origin crosses both signed and unsigned 32-bit limits
// without allocating a multi-GiB fixture. The output loan can hold only
// one opportunity. Vary the input loan independently of scalar boundaries.
fn windows(b: &[u8], mode: u32, query: usize) -> Result<Vec<u64>, i32> {
    let origin = if mode == 1 { 0 } else { u32::MAX as u64 };
    let mut job = k::te_window_open(origin + b.len() as u64, mode).unwrap();
    job.at = origin;
    let mut g = k::te_grapheme_new().unwrap();
    let mut state = k::te_break_new().unwrap();
    let mut work = k::TeWork::default();
    let mut result = vec![];
    let mut page = [0u64; 8];
    for _ in 0..(3 * b.len() + 8) {
        let start = (job.at - origin) as usize;
        let bytes = &b[start..b.len().min(start + 4 + query % 17)];
        let code = k::te_window_step(
            &mut job, &mut g, &mut state, &mut work, bytes, true, &mut page,
        )
        .unwrap();
        if code < 0 {
            return Err(code);
        }
        assert!(job.at <= job.total);
        assert_eq!(job.written % job.stride, 0);
        for row in page[..job.written as usize].chunks_exact(job.stride as usize) {
            result.push(row[0].checked_sub(origin).unwrap());
            result.extend_from_slice(&row[1..]);
        }
        if code == 0 {
            assert_eq!(job.at, job.total);
            return Ok(result);
        }
        assert!(code == 3 || (code == 2 && mode == 4));
    }
    panic!("scan made no progress");
}

fn valid(text: &str, names: &mut Names, query: usize) {
    let b = text.as_bytes();
    let mut words = vec![0; (b.len() + 1) * 8];
    for (mode, (want, scan)) in [
        (
            grapheme::boundaries(text),
            k::te_grapheme_boundaries as fn(&[u8], &mut [u32]) -> _,
        ),
        (linebreak::boundaries(text), k::te_linebreak_boundaries),
    ]
    .into_iter()
    .enumerate()
    {
        assert!(windows(b, mode as u32 + 1, query)
            .unwrap()
            .into_iter()
            .eq(want.iter().map(|&x| x as u64)));
        let n = want.len();
        assert_eq!(scan(b, &mut words[..n]).unwrap(), n as i64);
        assert!(words[..n].iter().map(|&i| i as usize).eq(want));
        assert_eq!(scan(b, &mut words[..n - 1]).unwrap(), -2);
    }

    let mut encoded = Vec::new();
    names.record(text, Default::default(), &mut encoded);
    let history = &encoded[20 + b.len()..];
    assert!(windows(b, 3, query)
        .unwrap()
        .into_iter()
        .map(|x| u32::try_from(x).unwrap())
        .flat_map(u32::to_le_bytes)
        .eq(history.iter().copied()));
    let seed = k::te_break_new().unwrap();
    let n = k::te_opportunities(b, &seed, &mut words).unwrap();
    assert_eq!(n * 32, history.len() as i64);
    assert!(words[..n as usize * 8]
        .iter()
        .flat_map(|x| x.to_le_bytes())
        .eq(history.iter().copied()));

    let mut dest = vec![0xcc; b.len()];
    let expected = whitespace::collapse_normal(text);
    let owned = matches!(expected, Cow::Owned(_));
    assert_eq!(k::te_needs_normal(b).unwrap(), i32::from(owned));
    let n = k::te_collapse_normal(b, &mut dest).unwrap();
    if owned {
        assert_eq!(n, expected.len() as i64);
        assert_eq!(&dest[..n as usize], expected.as_bytes());
        let short = &mut dest[..b.len() - 1];
        short.fill(0xcc);
        assert_eq!(k::te_collapse_normal(b, short).unwrap(), -2);
        assert!(short.iter().all(|&x| x == 0xcc));
    } else {
        assert_eq!(n, -3);
        assert!(dest.iter().all(|&x| x == 0xcc));
    }

    let mut items = Items::default();
    items.push_text(text, 7, 11);
    let mut start = 0;
    for item in items.items() {
        let row = k::te_items_push_text(b, start, 7, 11).unwrap();
        let kind = match item.kind {
            ItemKind::Text => 0,
            ItemKind::ForcedBreak => 5,
            ItemKind::Tab => 6,
            ItemKind::SoftHyphen => 7,
            ItemKind::BidiControl(c) => {
                assert_eq!(row.payload, c as u32);
                8
            }
            _ => unreachable!(),
        };
        assert_eq!((row.kind, row.style), (kind, item.style as u32));
        assert_eq!(row.start as usize..row.end as usize, item.bytes);
        assert_eq!(
            row.source_start as usize..row.source_end as usize,
            item.source
        );
        start = row.end;
    }
    assert_eq!(start as usize, b.len());
    assert_eq!(
        k::te_items_push_text(b, start, 7, 11).unwrap().kind,
        u32::MAX
    );

    let count = text.chars().count();
    let mut pairs = vec![0; count + 1];
    assert_eq!(
        k::te_items_utf16_map(b, &mut pairs).unwrap(),
        count as i64 + 1
    );
    for (pair, byte) in pairs
        .iter()
        .zip(text.char_indices().map(|(i, _)| i).chain([b.len()]))
    {
        assert_eq!(*pair >> 32, byte as u64);
        assert_eq!(*pair as u32 as usize, items.utf16_offset(byte).unwrap());
    }
    let byte = query % (b.len() + 2);
    assert_eq!(
        k::te_items_utf16_offset(&pairs, byte as u32).unwrap(),
        items.utf16_offset(byte).map_or(-1, |n| n as i64)
    );
    // Project the identity-run predicate from whitespace::phase_one.
    let clean =
        !b.iter().any(|c| matches!(c, b'\r' | b'\n' | b'\t')) && !b.windows(2).any(|w| w == b"  ");
    let len = b.len() as u32;
    assert_eq!(k::te_flow_clean(b, 0, 0, 0, len, 0, len).unwrap(), clean);
    assert!(!k::te_flow_clean(b, 0, 1, 0, len, 0, len).unwrap());
    let n = k::te_flow_plain_page(b, 0, &mut words).unwrap();
    assert_eq!(n, (count as i64) << 32 | b.len() as i64);
    assert!(words[..count * 2]
        .iter()
        .copied()
        .eq(text.char_indices().flat_map(|(i, c)| [i as u32, c as u32])));
    let n = k::te_flow_finish_indices(b, count as u32, &mut words).unwrap();
    assert_eq!(
        n,
        if count > 1024 && count != b.len() {
            b.len() as i64
        } else {
            0
        }
    );
    let index = &words[..usize::try_from(n).unwrap()];
    for (offset, &entry) in index.iter().enumerate() {
        assert_eq!(
            entry as usize,
            pairs.partition_point(|p| (*p >> 32) < offset as u64)
        );
    }
    let want = text.char_indices().take_while(|&(i, _)| i < byte).count();
    assert_eq!(
        k::te_flow_index(b, count as u32, byte as u32, index).unwrap() as usize,
        want
    );

    let end = (query >> 10) % (b.len() + 2);
    let epoch = query as u64 % 3;
    let want = if epoch <= 1 {
        1
    } else if byte > end || !text.is_char_boundary(byte) || !text.is_char_boundary(end) {
        2
    } else {
        0
    };
    assert_eq!(
        k::te_edit_admit(b, byte as u64, end as u64, 1, epoch).unwrap(),
        want
    );
}

fn invalid(b: &[u8]) {
    let at = std::str::from_utf8(b).unwrap_err().valid_up_to();
    for mode in 1..=4 {
        assert_eq!(windows(b, mode, at), Err(-1));
    }
    assert_eq!(
        k::te_items_push_text(b, at as u32, 7, 11).unwrap().kind,
        u32::MAX
    );
    let mut words = vec![0; 8 * (b.len() + 1)];
    assert_eq!(k::te_grapheme_boundaries(b, &mut words).unwrap(), -1);
    assert_eq!(k::te_linebreak_boundaries(b, &mut words).unwrap(), -1);
    assert_eq!(
        k::te_opportunities(b, &k::te_break_new().unwrap(), &mut words).unwrap(),
        -1
    );
    assert_eq!(k::te_needs_normal(b).unwrap(), -1);
    let mut dst = vec![0xcc; b.len()];
    assert_eq!(k::te_collapse_normal(b, &mut dst).unwrap(), -1);
    assert!(dst.iter().all(|&x| x == 0xcc));
    assert_eq!(
        k::te_items_utf16_map(b, &mut vec![0; b.len() + 1]).unwrap(),
        -1
    );
    assert_eq!(k::te_flow_plain_page(b, 0, &mut words).unwrap(), -1);
}

pub fn compare() {
    let alphabet:Vec<_>="aaz\0\r\n\t \u{b}\u{c}\u{85}\u{ad}\u{a0}\u{200b}\u{200c}\u{200d}\u{2028}\u{2029}\u{2060}\u{2066}\u{2067}\u{2069}\u{202e}\u{202c}\u{61c}\u{200e}\u{200f}🇧🇷👩🏽🚀각क्ा\u{301}\u{600}0./%€(“‘”)-אب漢ゃ。!".chars().collect();
    let seed = 0x53a7bd81u32;
    let mut state = seed;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state as usize
    };
    let mut names = Names::new();
    let (mut good, mut bad) = (0, 0);
    let mut check = |b: &[u8], query: usize| {
        let result = std::str::from_utf8(b);
        let saved = b.to_vec();
        std::panic::set_hook(Box::new(move |msg| {
            eprintln!("case {good}/{bad} query {query} input {saved:?} {msg}")
        }));
        match result {
            Ok(text) => {
                valid(text, &mut names, query);
                good += 1;
            }
            Err(_) => {
                invalid(b);
                bad += 1;
            }
        }
    };
    for byte in 0..=255 {
        check(&[byte], byte as usize);
    }
    for n in [0, 1, 255, 256, 257, 1023, 1024, 1025, 4096] {
        check("字".repeat(n).as_bytes(), next());
    }
    for i in 0..1_000_000 {
        let mut text = String::new();
        let depth = if i % 61 == 0 { next() % 9 } else { 0 };
        for _ in 0..depth {
            text.push('\u{2067}');
        }
        for _ in 0..next() % 19 {
            let j = next();
            text.push(if j % 16 == 0 {
                char::from_u32((j >> 4) as u32 % 0x110000).unwrap_or('\u{fffd}')
            } else {
                alphabet[j % alphabet.len()]
            });
        }
        for _ in 0..depth {
            text.push('\u{2069}');
        }
        check(text.as_bytes(), next());
        if i % 32 == 0 {
            let mut bytes = text.into_bytes();
            let at = next() % (bytes.len() + 1);
            bytes.insert(at, 0xff);
            check(&bytes, next());
        }
    }
    println!("{{\"seed\":{seed},\"valid\":{good},\"invalid\":{bad}}}");
}
