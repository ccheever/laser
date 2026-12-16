pub fn recoverable(corpus: Corpus, stored: &[Vec<crate::captures::Capture>; 2]) -> Vec<u64> {
    let id = crate::ranges::CORPORA
        .iter()
        .position(|&c| c == corpus)
        .unwrap() as u32;
    let (mut seeds, mut frames, mut ends) = (vec![], vec![], vec![]);
    let mut size = 1;
    for (seed, expected) in &stored[0] {
        if let Expected::Frames(f) = expected {
            let words = tape(f);
            size = size.max(capacity(0, 16, words.len()));
            seeds.push(*seed);
            frames.extend(words);
            ends.push(frames.len().try_into().unwrap());
        }
    }
    let (mut held, mut spans, mut data) = (vec![], vec![], vec![]);
    for (seed, expected) in &stored[1] {
        if let Expected::Digest(digest) = expected {
            let doc = crate::generate::generate(*seed);
            let key = crate::captures::document_digest(corpus, &doc);
            held.push(*seed);
            spans.push(u32::try_from(doc.count()).unwrap());
            for bytes in [key.as_bytes(), digest.as_bytes()] {
                data.extend_from_slice(bytes);
                spans.push(data.len().try_into().unwrap());
            }
        }
    }
    let mut hits = vec![0; held.len()];
    let n = k::lc_ledger_recoverable(
        id,
        &seeds,
        &frames,
        &ends,
        &held,
        &spans,
        &data,
        &mut vec![0; size],
        &mut vec![0; capacity(33, 1, size)],
        &mut hits,
    )
    .unwrap();
    hits.truncate(usize::try_from(n).unwrap());
    hits
}
