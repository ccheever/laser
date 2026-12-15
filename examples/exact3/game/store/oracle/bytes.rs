// Use the actual private sentence table and the public game/data receipt writer.
// Some byte loans deliberately fall outside Rust's str domain.
use super::{k, Stream};
use exact_game_data::{refusal::Refusal, Hasher};

include!(env!("STORE_SENTENCES"));

static TAGS: [u8; 256] = {
    let mut bytes = [0; 256];
    let mut i = 0;
    while i < 256 {
        bytes[i] = i as u8;
        i += 1;
    }
    bytes
};

fn loan(n: u32) -> &'static [u8] {
    const PARTS: &[&[u8]] = &[
        b"",
        b"\n",
        b"\x00\x01\x02\x03\x04",
        b"\r\n",
        b"`{read}`",
        "café".as_bytes(),
        "位置".as_bytes(),
        "🌙".as_bytes(),
        b"\xf4\x8f\xbf\xbf",
        b"\xf4\x90\x80\x80",
        b"\xc0\x80",
        b"\xe2\x82",
        b"\xed\xa0\x80",
        b"ab\x80",
        b"\xf0\x80\x80\x80",
        b"here",
        b"there",
        b"Place",
        b"Speed",
        &[b'x'; 257],
    ];
    if n & 3 == 0 {
        let i = (n >> 2) as u8 as usize;
        &TAGS[i..=i]
    } else {
        PARTS[(n >> 2) as usize % PARTS.len()]
    }
}

pub fn compare(case: u32, random: &mut Stream, data: &[u8]) -> (bool, bool) {
    let index = random.next();
    let generation = random.next();
    let mut h = Hasher::new();
    h.u64(index as u64);
    h.raw(data);
    assert_eq!(
        h.finish(),
        k::gs_row_hash(index, data, false).unwrap(),
        "hash case={case} index={index} bytes={data:?}"
    );

    let door = random.next() % 5;
    let reading = random.next() & 1 != 0;
    let row = match (door, reading) {
        (0, true) => Row::read_through,
        (0, false) => Row::held_through,
        (1, _) => Row::queries_through,
        (2, _) => Row::read_whole,
        (3, _) => Row::own_query,
        _ => Row::own_without,
    };
    let flags = random.next() & 7;
    let a = if case < 256 {
        loan(case << 2)
    } else {
        loan(random.next())
    };
    let b = loan(random.next());
    let here = loan(random.next());
    let prior = if door >= 3 {
        &b""[..]
    } else {
        loan(random.next())
    };
    let mut text = [0; 4096];
    let mut receipt = [0; 1024];
    let n = k::gs_through_text(
        &mut text, door, reading, a, b, index, generation, here, prior, flags,
    )
    .unwrap();
    let m =
        k::gs_through_bytes(&mut receipt, door, reading, 7, a, 31, b, index, generation).unwrap();
    let names = std::str::from_utf8(a).ok().zip(std::str::from_utf8(b).ok());
    let sites = std::str::from_utf8(here)
        .ok()
        .zip(std::str::from_utf8(prior).ok());
    assert_eq!(
        m != u32::MAX,
        names.is_some(),
        "names case={case} a={a:?} b={b:?}"
    );
    assert_eq!(
        n != u32::MAX,
        names.is_some() && sites.is_some(),
        "text case={case} a={a:?} b={b:?} here={here:?} prior={prior:?}"
    );
    if let Some((read, held)) = names {
        let r = Refusal {
            code: CODES[row as usize],
            arguments: vec![
                7u64.into(),
                read.into(),
                31u64.into(),
                held.into(),
                index.into(),
                generation.into(),
            ],
        };
        let mut want = Vec::new();
        r.write(|part| {
            want.extend_from_slice(part);
            Ok::<_, ()>(())
        })
        .unwrap();
        assert_eq!(
            &receipt[..m as usize],
            want,
            "receipt case={case} a={a:?} b={b:?} door={door}"
        );
        if let Some((at, prev)) = sites {
            let said = SAY[row as usize](7, read, 31, held, index, generation);
            let full = if prev.is_empty() {
                format!("{said} (the query at {at})")
            } else {
                let kind = match (flags & 1, flags & 2, flags & 4) {
                    (0, ..) => "borrow",
                    (_, 0, _) => "query",
                    (_, _, 0) => "read of every row",
                    _ => "query that writes every row",
                };
                format!("{said} (the {kind} at {prev} holds `{held}`, and this is at {at})")
            };
            assert_eq!(&text[..n as usize],full.as_bytes(),
                "advice case={case} read={read:?} held={held:?} at={at:?} prior={prev:?} door={door}");
        }
    }
    (n != u32::MAX, m != u32::MAX)
}
