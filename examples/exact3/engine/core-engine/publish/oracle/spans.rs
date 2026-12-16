// Compare only the byte range and UTF-8 stages of the scene decoder.
// Entry field validation and full scene application are separate stages.
type Refused<T> = Result<T, String>;
include!(concat!(env!("TMPDIR"), "/range.rs"));

fn main() {
    let mut q = publish_k::host::Session::new(1).unwrap();
    q.create(0).unwrap();
    let mut seed = 0x2f63_7691u32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed
    };
    let mut packet = [0u64; 20];
    packet[9] = 1;
    packet[10] = 7;
    let mut bytes = Vec::new();
    let mut dst = Vec::new();
    let mut words = Vec::new();
    let mut outcomes = [[0usize; 2]; 2];
    let atoms: &[&[u8]] = &[
        b"", b"\0", b"\r\n", b"{[", b"]}", b"\x1f", b"\x7f", b"\x80", b"\xc0\x80",
        b"\xe0\x80", b"\xed\xa0\x80", b"\xf4\x90\x80\x80", b"\xf0\x90\x80",
        "δ".as_bytes(), "雪".as_bytes(), "🌍".as_bytes(), "\u{10ffff}".as_bytes(),
    ];
    for i in 0..1_000_000 {
        bytes.clear();
        if i < 256 {
            bytes.push(i as u8);
        } else if i % 4096 == 0 {
            bytes.resize(4096, b'x');
        } else {
            for _ in 0..next() % 10 {
                match next() % 4 {
                    0 => bytes.push(next() as u8),
                    1 => bytes.extend_from_slice(b"/(a?b=\n)"),
                    _ => bytes.extend_from_slice(atoms[next() as usize % atoms.len()]),
                }
            }
        }
        let len = bytes.len() as u32;
        let (at, n) = if i < 256 || i % 4096 == 0 { (0, len) } else {
            match next() % 12 {
                0 => (u32::MAX, 0),
                1 => (len, u32::MAX),
                2 => (len + 1, 0),
                3 => (len, 0),
                4..=6 => (next() % (len + 1), next() % (len + 1)),
                _ => (0, len),
            }
        };
        let reference = range(&bytes, at, n)
            .ok()
            .and_then(|raw| String::from_utf8(raw.to_vec()).ok());
        let capacity = if i >= 256 && i % 13 == 0 { len.saturating_sub(1) } else { len };
        dst.clear();
        dst.resize(capacity as usize, 0xa5);
        let wanted = reference.as_ref().filter(|s| s.len() <= dst.len());
        let copied = publish_k::ce_publish_text(&bytes, at, n, &mut dst).unwrap();
        let used = wanted.map_or(0, String::len);
        if copied != wanted.is_some() || wanted.is_some_and(|s| s.as_bytes() != &dst[..used])
            || !dst[used..].iter().all(|&b| b == 0xa5) {
            panic!("copy case {i} at {at} count {n} bytes {bytes:?} wanted {wanted:?} got {copied} {dst:?}");
        }
        outcomes[0][copied as usize] += 1;
        packet[18] = at.into();
        packet[19] = n.into();
        let kept = q.retain(0, &packet, &[], &bytes).unwrap();
        if !kept || q.pending(0).unwrap()!=1 || q.raw(0,0).unwrap()!=reference.is_none() {
            panic!("retain case {i} at {at} count {n} bytes {bytes:?} wanted {reference:?} got {kept}");
        }
        if let Some(ref text) = reference {
            words.resize(19 + text.len(), u64::MAX);
            if q.extent(0, 0).unwrap() as usize != words.len() || !q.read(0, 0, &mut words).unwrap()
                || words[..18] != packet[..18] || words[18] != u64::from(n)
                || !words[19..].iter().copied().eq(text.bytes().map(u64::from)) {
                panic!("packet case {i} at {at} count {n} bytes {bytes:?} wanted {text:?} got {words:?}");
            }
        } else {
            words.resize(21 + bytes.len(), u64::MAX);
            if q.extent(0,0).unwrap() as usize != words.len() || !q.read(0,0,&mut words).unwrap()
                || words[..20] != packet || words[20]!=0
                || !words[21..].iter().copied().eq(bytes.iter().copied().map(u64::from)) {
                panic!("deferred case {i} at {at} count {n} bytes {bytes:?} got {words:?}");
            }
        }
        assert!(q.retain(0,&[0;10],&[],&[]).unwrap());
        let folded=q.prepare(0,0,6).unwrap()!=0;
        assert_eq!(folded,reference.is_some(),"fold case {i} at {at} count {n} bytes {bytes:?}");
        assert_eq!(q.discard(0).unwrap(), 2, "case {i} at {at} count {n} bytes {bytes:?}");
        outcomes[1][folded as usize] += 1;
    }
    for [refused, accepted] in outcomes { println!("{refused} {accepted}"); }
}
