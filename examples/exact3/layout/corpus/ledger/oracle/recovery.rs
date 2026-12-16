pub fn recoverable(corpus: Corpus, stored: &[Vec<crate::captures::Capture>; 2]) -> Vec<u64> {
    let id = crate::ranges::CORPORA
        .iter()
        .position(|&c| c == corpus)
        .unwrap() as u32;
    let mut frames = vec![];
    let mut ends = vec![];
    let mut size = 1;
    for (_, expected) in &stored[0] {
        if let Expected::Frames(f) = expected {
            let words = tape(f);
            size = size.max(words.len() * 16);
            frames.extend(words);
            ends.push(frames.len().try_into().unwrap());
        }
    }
    let mut buf = vec![0; size];
    let mut scratch = vec![0; size + 33];
    let mut hits = vec![];
    for (seed, expected) in &stored[1] {
        if let Expected::Digest(digest) = expected {
            let doc = crate::generate::generate(*seed);
            let key = crate::captures::document_digest(corpus, &doc);
            match k::lc_ledger_recoverable(
                id,
                doc.count().try_into().unwrap(),
                key.as_bytes(),
                digest.as_bytes(),
                &frames,
                &ends,
                &mut buf,
                &mut scratch,
            )
            .unwrap()
            {
                1 => hits.push(*seed),
                0 => (),
                n => panic!("invalid recovery {n}"),
            }
        }
    }
    hits
}
