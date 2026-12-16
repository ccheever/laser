use crate::{browser::Browser, generate::generate, ranges::CORPORA};

pub fn browser_frames(
    browser: &mut Browser,
    set: Set,
    seeds: &[u64],
) -> Result<Vec<(u64, Frames)>, String> {
    let mut cases = Vec::new();
    let mut remaining = seeds;
    while !remaining.is_empty() {
        let n = k::lc_captures_batch(remaining.len().try_into().unwrap()).unwrap() as usize;
        let (batch, rest) = remaining.split_at(n);
        let docs: Vec<_> = batch.iter().map(|seed| generate(*seed)).collect();
        let docs: Vec<_> = docs.iter().collect();
        let fresh = browser.capture(&docs).map_err(|error| {
            let mut msg = vec![0; 128 + error.len()];
            let size = k::lc_captures_batch_error(
                set as u32,
                batch[0],
                batch[n - 1],
                error.as_bytes(),
                &mut msg,
            )
            .unwrap();
            msg.truncate(usize::try_from(size).unwrap());
            String::from_utf8(msg).unwrap()
        })?;
        cases.extend(batch.iter().copied().zip(fresh));
        remaining = rest;
    }
    Ok(cases)
}

pub fn body(corpus: Corpus, set: Set, cases: &[(u64, Frames)]) -> String {
    let mut bytes = Vec::new();
    for (seed, frames) in cases {
        let doc = crate::captures::document_digest(corpus, &generate(*seed));
        let words = tape(frames);
        let size = words.len() * 13 + 128;
        let at = bytes.len();
        bytes.resize(at + size, 0);
        let n = k::lc_captures_body(
            id(corpus),
            set as u32,
            *seed,
            doc.as_bytes(),
            &words,
            &mut vec![0; size],
            &mut vec![0; size],
            &mut bytes[at..],
        )
        .unwrap();
        bytes.truncate(at + usize::try_from(n).unwrap());
    }
    String::from_utf8(bytes).unwrap()
}

pub fn record(corpus: Corpus) -> Result<(), String> {
    let mut browser = Browser::start_for(corpus)?;
    let mut bodies = Vec::new();
    for set in Set::BOTH {
        let seeds: Vec<_> = corpus.seeds(set).collect();
        let batch = browser_frames(&mut browser, set, &seeds)?;
        bodies.push(body(corpus, set, &batch));
    }
    let mut a = vec![0; 512 + bodies[0].len()];
    let mut b = vec![0; 512 + bodies[1].len()];
    let mut lengths = [0; 2];
    let mut work = vec![0; a.len() + b.len()];
    let status = k::lc_captures_record(
        id(corpus),
        bodies[0].as_bytes(),
        bodies[1].as_bytes(),
        &mut work,
        &mut a,
        &mut b,
        &mut lengths,
    )
    .unwrap();
    assert_eq!(status, 0);
    let dev = std::str::from_utf8(&a[..lengths[0] as usize]).unwrap();
    let held = std::str::from_utf8(&b[..lengths[1] as usize]).unwrap();
    parse_both(corpus, dev, held)?;
    let path = crate::captures::path(corpus, Set::Development);
    fs::create_dir_all(path.parent().unwrap())
        .map_err(|e| format!("create capture directory: {e}"))?;
    atomic_write(&path, dev)?;
    atomic_write(&crate::captures::path(corpus, Set::HeldOut), held)
}

pub fn sample_drift(
    corpus: Corpus,
    set: Set,
    stored: &[Capture],
    fresh: Vec<(u64, Frames)>,
) -> Vec<String> {
    let start = corpus.seeds(set).start;
    let mut counts = [0; 19];
    let mut failures = Vec::new();
    for (seed, frames) in fresh {
        let got = tape(&frames);
        let (want, key, document) = match &stored[(seed - start) as usize].1 {
            Expected::Frames(f) => (tape(f), "", String::new()),
            Expected::Digest(s) => (
                Vec::new(),
                s.as_str(),
                crate::captures::document_digest(corpus, &generate(seed)),
            ),
        };
        let mut msg = [0; 256];
        let cap = got.len() * 13 + 64;
        let n = k::lc_captures_sample_drift(
            id(corpus),
            set as u32,
            seed,
            &want,
            &got,
            key.as_bytes(),
            document.as_bytes(),
            &mut vec![0; cap],
            &mut vec![0; cap],
            &mut counts,
            &mut msg,
        )
        .unwrap();
        if n != 0 {
            failures.push(
                std::str::from_utf8(&msg[..usize::try_from(n).unwrap()])
                    .unwrap()
                    .to_string(),
            )
        }
    }
    let mut dst = [0; 2048];
    let n = k::lc_captures_drift_report(&counts, &mut dst).unwrap();
    failures.extend(
        std::str::from_utf8(&dst[..usize::try_from(n).unwrap()])
            .unwrap()
            .lines()
            .map(str::to_string),
    );
    failures
}

pub fn validate_sample(rotation: u64) -> Result<usize, String> {
    let mut browsers = [None, None, None];
    let mut stored = None;
    let mut failures = Vec::new();
    let mut total = 0;
    for step in 0.. {
        let mut job = [0; 3];
        let mut seeds = [0; 96];
        let n = k::lc_captures_validate_sample(step, rotation, &mut job, &mut seeds).unwrap();
        if n == 0 {
            break;
        }
        let corpus = CORPORA[job[0] as usize];
        let set = Set::BOTH[job[1] as usize];
        let browser = &mut browsers[job[2] as usize];
        if browser.is_none() {
            *browser = Some(Browser::start_for(corpus)?)
        }
        if job[1] == 0 {
            stored = Some(load_both(corpus)?)
        }
        let fresh = browser_frames(browser.as_mut().unwrap(), set, &seeds[..n as usize])?;
        total += fresh.len();
        failures.extend(sample_drift(
            corpus,
            set,
            &stored.as_ref().unwrap()[job[1] as usize],
            fresh,
        ));
    }
    if failures.is_empty() {
        Ok(total)
    } else {
        Err(failures.join("\n"))
    }
}
