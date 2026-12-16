use crate::{
    captures::Expected,
    engine::Reading,
    geometry::{Frame, Frames},
    ledger::Outcome,
    ranges::Corpus,
};
pub(crate) fn details(out: &Outcome) -> (u32, [i32; 8], &str) {
    let mut row = [0; 8];
    let (tag, reason) = match out {
        Outcome::Matched => (0, ""),
        Outcome::Unpublished(n) => {
            row[5] = *n as i32;
            (1, "")
        }
        Outcome::Differs(d, n) => {
            if let Some(d) = d {
                row[0] = d.node as i32;
                row[1] = EDGES.iter().position(|&s| s == d.edge).unwrap() as i32;
                row[2] = d.expected.is_some() as i32 + 2 * d.actual.is_some() as i32;
                row[3] = d.expected.unwrap_or_default();
                row[4] = d.actual.unwrap_or_default();
            }
            row[5] = *n as i32;
            (2, "")
        }
        Outcome::Refused(s) => (3, s.as_str()),
        Outcome::Trapped(s) => (4, s.as_str()),
    };
    (tag, row, reason)
}
pub fn row(out: &Outcome) -> String {
    let (tag, row, msg) = details(out);
    text(128 + msg.len(), |dst| {
        k::lc_ledger_row(tag, &row, msg.as_bytes(), dst).unwrap()
    })
}
pub fn index(out: &Outcome) -> usize {
    k::lc_ledger_index(details(out).0).unwrap() as usize
}
type Digest = fn(Corpus, &str, &Frames) -> String;
pub fn score(
    corpus: Corpus,
    document: &str,
    expected: &Expected,
    reading: Reading,
    check: bool,
    callback: Option<Digest>,
) -> Result<Outcome, String> {
    let id = crate::ranges::CORPORA
        .iter()
        .position(|&c| c == corpus)
        .unwrap() as u32;
    let (held, want, digest) = match expected {
        Expected::Frames(f) => (false, tape(f), ""),
        Expected::Digest(s) => (true, vec![], s.as_str()),
    };
    let (tag, node, count, got, reason) = match &reading {
        Reading::Frames(f) => (0, 0, 0, tape(f), ""),
        Reading::Fragments { node, count } => (1, *node as u32, *count as u32, vec![], ""),
        Reading::Refused(s) => (2, 0, 0, vec![], s.as_str()),
        Reading::Trapped(s) => (3, 0, 0, vec![], s.as_str()),
    };
    let mut result = [0; 8];
    let mut buf = vec![0; capacity(1, 16, got.len().max(want.len()))];
    let mut scratch = vec![0; capacity(capacity(1, 1, buf.len()), 1, document.len())];
    let code = k::lc_ledger_from_reading(
        id,
        tag,
        node,
        count,
        held,
        &want,
        &got,
        document.as_bytes(),
        digest.as_bytes(),
        reason.as_bytes(),
        &mut result,
        &mut buf,
        &mut scratch,
    )
    .unwrap();
    if check && !held && tag == 0 {
        let (a, b) = match (callback, expected, &reading) {
            (Some(f), Expected::Frames(w), Reading::Frames(g)) => {
                // Only two private hooks occur at this pin. Check the original
                // callback independently so a new one cannot silently alias them.
                let mask = !std::ptr::fn_addr_eq(f, crate::captures::frames_digest as Digest);
                let mut project = |frames: &Frames, words: &[i32]| {
                    let mut digest = [0; 32];
                    assert_eq!(
                        k::lc_ledger_hook(
                            id,
                            document.as_bytes(),
                            words,
                            mask,
                            &mut vec![0; words.len() + 4],
                            &mut buf,
                            &mut scratch,
                            &mut digest
                        )
                        .unwrap(),
                        0
                    );
                    let value = String::from_utf8(digest.to_vec()).unwrap();
                    assert_eq!(value, f(corpus, document, frames));
                    value
                };
                (project(w, &want), project(g, &got))
            }
            _ => Default::default(),
        };
        let msg = text(256, |dst| {
            k::lc_ledger_scored(
                id,
                code.try_into().unwrap(),
                &result,
                &want,
                &got,
                document.as_bytes(),
                a.as_bytes(),
                b.as_bytes(),
                &mut buf,
                &mut scratch,
                dst,
            )
            .unwrap()
        });
        if !msg.is_empty() {
            return Err(msg);
        }
    }
    Ok(match code {
        0 => Outcome::Matched,
        1 => Outcome::Unpublished(result[5] as usize),
        2 => Outcome::Differs(difference_from_words(&result), result[5] as usize),
        3 => Outcome::Refused(reason[result[6] as usize..][..result[7] as usize].into()),
        4 => Outcome::Trapped(reason[result[6] as usize..][..result[7] as usize].into()),
        _ => panic!("invalid K result {code}"),
    })
}

pub(crate) fn edge_id(edge: &str) -> i64 {
    EDGES.iter().position(|&s| s == edge).unwrap() as i64
}
