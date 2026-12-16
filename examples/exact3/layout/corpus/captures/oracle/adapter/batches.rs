use crate::{browser::Browser, ranges::CORPORA};

fn grow<T: Clone + Default>(v: &mut Vec<T>) -> Result<(), String> {
    let n = v.len().saturating_mul(2).clamp(1, u32::MAX as usize);
    if n <= v.len() {
        return Err("capture exceeds tape capacity".into());
    }
    v.resize(n, T::default());
    Ok(())
}

#[derive(Default)]
struct Store {
    index: Vec<u64>,
    frames: Vec<i32>,
    files: [Vec<u8>; 2],
}

impl Store {
    fn parse(&mut self, corpus: Corpus, input: Option<&[Vec<u8>; 2]>) -> Result<(), String> {
        let n = corpus.len() as usize;
        let [a, b] = input.unwrap_or(&self.files);
        let mut work = vec![0; (a.len() + b.len() + 1024).max(65536)];
        let mut msg = vec![0; a.len() + 768];
        self.index.resize(n * 8, 0);
        self.frames.resize(a.len() + n + 512, 0);
        if let Some(bodies) = input {
            self.files = std::array::from_fn(|i| vec![0; bodies[i].len() + 512]);
        }
        let [dev, held] = &mut self.files;
        let mut len = [0; 2];
        loop {
            let code = match input {
                Some([a, b]) => k::lc_captures_seal(
                    id(corpus),
                    a,
                    b,
                    V2,
                    V4,
                    V5,
                    OBS,
                    &mut work,
                    dev,
                    held,
                    &mut self.index,
                    &mut self.frames,
                    &mut msg,
                    &mut len,
                ),
                None => k::lc_captures_parse_both(
                    id(corpus),
                    dev,
                    held,
                    V2,
                    V4,
                    V5,
                    OBS,
                    &mut work,
                    &mut self.index,
                    &mut self.frames,
                    &mut msg,
                ),
            }
            .unwrap();
            match code {
                -1 => grow(&mut self.frames)?,
                0 => {
                    if input.is_some() {
                        dev.truncate(len[0] as usize);
                        held.truncate(len[1] as usize);
                    }
                    return Ok(());
                }
                _ => {
                    return Err(
                        String::from_utf8(msg[..usize::try_from(code).unwrap()].to_vec()).unwrap(),
                    );
                }
            }
        }
    }
}

fn accept(
    corpus: Corpus,
    set: Set,
    mode: bool,
    last: bool,
    seeds: &[u64],
    keys: &[u8],
    index: &[u32],
    words: &[i32],
    stored: &[u64],
    frames: &[i32],
    held: &[u8],
    counts: &mut [u32],
    output: &mut Vec<u8>,
) -> Result<(), String> {
    let mut rendered = vec![
        0;
        words
            .len()
            .saturating_mul(13)
            .saturating_add(128)
            .min(u32::MAX as usize)
    ];
    let mut work = vec![0; rendered.len()];
    let at = output.len();
    let mut buf = vec![0; rendered.len().saturating_add(16384).min(u32::MAX as usize)];
    loop {
        let n = k::lc_captures_apply(
            id(corpus),
            set as u32,
            mode,
            last,
            seeds,
            keys,
            index,
            words,
            stored,
            frames,
            held,
            &mut rendered,
            &mut work,
            counts,
            &mut buf,
        )
        .unwrap();
        if n == -1 {
            grow(&mut buf)?;
            continue;
        }
        output.extend_from_slice(&buf[..usize::try_from(n).unwrap()]);
        debug_assert!(output.len() >= at);
        return Ok(());
    }
}

fn exchange(
    browser: &mut Browser,
    corpus: Corpus,
    set: Set,
    seeds: &[u64],
    validate: bool,
    last: bool,
    store: &Store,
    counts: &mut [u32],
    output: &mut Vec<u8>,
) -> Result<(), String> {
    let mut input = vec![0; seeds.len() * 8192 + 64];
    let mut boxes = vec![0; seeds.len()];
    let mut keys = vec![0; seeds.len() * 32];
    loop {
        let n = k::lc_captures_issue(
            id(corpus),
            seeds,
            V2,
            V4,
            V5,
            OBS,
            &mut keys,
            &mut boxes,
            &mut vec![0; 65536],
            &mut input,
        )
        .unwrap();
        if n == -1 {
            grow(&mut input)?;
            continue;
        }
        input.truncate(usize::try_from(n).unwrap());
        break;
    }
    let raw = browser
        .exchange(&input)
        .and_then(|line| decode(&line, &boxes, true))
        .map_err(|error| {
            let mut msg = vec![0; 128 + error.len()];
            let n = k::lc_captures_batch_error(
                set as u32,
                seeds[0],
                *seeds.last().unwrap(),
                error.as_bytes(),
                &mut msg,
            )
            .unwrap();
            msg.truncate(usize::try_from(n).unwrap());
            String::from_utf8(msg).unwrap()
        })?;
    let width = store.index.len() / 2;
    let base = width * (set as usize);
    accept(
        corpus,
        set,
        validate,
        last,
        seeds,
        &keys,
        &raw.0,
        &raw.1,
        &store.index[base..base + width],
        &store.frames,
        &store.files[1],
        counts,
        output,
    )
}

// The host retains only process handles, borrowed byte buffers and the
// raw continuation. K chooses which operation consumes each reply.
fn drive(first: Corpus, validate: bool, rotation: u64) -> Result<usize, String> {
    let mut browsers = [None, None, None];
    let mut store = Store::default();
    let mut bodies = [Vec::new(), Vec::new()];
    let mut errors = Vec::new();
    let mut state = [0; 16];
    let mut seeds = [0; 64];
    let mut counts = [0; 19];
    let mut phase = 0;
    let mut reply: Result<(), String> = Ok(());
    loop {
        phase = k::lc_captures_step(
            id(first),
            validate,
            rotation,
            phase,
            reply.is_err() as u32,
            &mut state,
            &mut seeds,
        )
        .unwrap();
        if phase == 8 {
            return Err(reply.unwrap_err());
        }
        if phase == 7 {
            if errors.is_empty() {
                return Ok(state[14] as usize);
            }
            errors.pop();
            return Err(String::from_utf8(errors).unwrap());
        }
        let corpus = CORPORA[state[3] as usize];
        let i = state[8] as usize;
        let set = Set::BOTH[i];
        let handle = &mut browsers[state[9] as usize];
        reply = match phase {
            1 => Browser::start_for(corpus).map(|child| *handle = Some(child)),
            2 => read_files(corpus).and_then(|files| {
                store.files = files;
                store.parse(corpus, None)
            }),
            3 => exchange(
                handle.as_mut().unwrap(),
                corpus,
                set,
                &seeds[..state[12] as usize],
                validate,
                state[11] + state[12] == state[13],
                &store,
                &mut counts,
                if validate {
                    &mut errors
                } else {
                    &mut bodies[i]
                },
            ),
            4 => store.parse(corpus, Some(&bodies)),
            5 => fs::create_dir_all(crate::captures::path(corpus, set).parent().unwrap())
                .map_err(|e| format!("create capture directory: {e}")),
            6 => atomic_write(
                &crate::captures::path(corpus, set),
                std::str::from_utf8(&store.files[i]).unwrap(),
            ),
            _ => unreachable!(),
        };
    }
}

pub fn record(corpus: Corpus) -> Result<(), String> {
    drive(corpus, false, 0).map(|_| ())
}
pub fn validate_sample(rotation: u64) -> Result<usize, String> {
    drive(CORPORA[0], true, rotation)
}

pub fn sample_drift(
    corpus: Corpus,
    set: Set,
    stored: &[Capture],
    fresh: Vec<(u64, Frames)>,
) -> Vec<String> {
    let mut saved = Vec::new();
    let mut frames = Vec::new();
    let mut held = Vec::new();
    for (seed, value) in stored {
        let (tag, start, n) = match value {
            Expected::Frames(f) => {
                let at = frames.len();
                frames.extend(tape(f));
                (0, at, frames.len() - at)
            }
            Expected::Digest(s) => {
                let at = held.len();
                held.extend_from_slice(s.as_bytes());
                (1, at, s.len())
            }
        };
        saved.extend([*seed, tag, start as u64, n as u64]);
    }
    let mut result = Vec::new();
    let mut counts = [0; 19];
    for (j, chunk) in fresh.chunks(64).enumerate() {
        let mut seeds = Vec::new();
        let mut index = Vec::new();
        let mut words = Vec::new();
        let mut keys = Vec::new();
        for (seed, f) in chunk {
            seeds.push(*seed);
            let row = tape(f);
            index.extend([0, words.len() as u32, row.len() as u32]);
            words.extend(row);
            keys.extend_from_slice(
                crate::captures::document_digest(corpus, &crate::generate::generate(*seed))
                    .as_bytes(),
            );
        }
        accept(
            corpus,
            set,
            true,
            (j + 1) * 64 >= fresh.len(),
            &seeds,
            &keys,
            &index,
            &words,
            &saved,
            &frames,
            &held,
            &mut counts,
            &mut result,
        )
        .unwrap();
    }
    std::str::from_utf8(&result)
        .unwrap()
        .lines()
        .map(str::to_string)
        .collect()
}
