use crate::captures::{Capture, Expected};
use crate::ranges::{Corpus, Set};
const V2: &[u8] = include_bytes!("browser-v2.mjs");
const V4: &[u8] = include_bytes!("browser.mjs");
const V5: &[u8] = include_bytes!("browser-columns.mjs");
const OBS: &[u8] = crate::scroll_hosts::OBSERVATION.as_bytes();

pub fn document_digest(corpus: Corpus, html: &str) -> String {
    let mut dst = [0; 32];
    let mut work = vec![0; V2.len() + V4.len() + V5.len() + OBS.len() + html.len() + 2];
    assert!(
        k::lc_captures_document_digest(
            id(corpus),
            V2,
            V4,
            V5,
            OBS,
            html.as_bytes(),
            &mut work,
            &mut dst
        )
        .unwrap()
    );
    String::from_utf8(dst.to_vec()).unwrap()
}

pub fn frames_digest(corpus: Corpus, document: &str, frames: &Frames) -> String {
    let rows = tape(frames);
    let mut rendered = vec![0; rows.len() * 13];
    let mut work = vec![0; document.len() + 1 + rendered.len()];
    let mut dst = [0; 32];
    assert!(
        k::lc_captures_frames_digest(
            id(corpus),
            document.as_bytes(),
            &rows,
            &mut rendered,
            &mut work,
            &mut dst
        )
        .unwrap()
    );
    String::from_utf8(dst.to_vec()).unwrap()
}

pub fn parse_both(corpus: Corpus, dev: &str, held: &str) -> Result<[Vec<Capture>; 2], String> {
    let mut work = vec![
        0;
        (dev.len() + held.len())
            .max(65536 + V2.len() + V4.len() + V5.len() + OBS.len() + 2)
    ];
    let count = corpus.len() as usize;
    let mut index = vec![0; 8 * count];
    let mut frames = vec![0; dev.len() + count];
    let mut msg = vec![0; dev.len() + 256];
    loop {
        let n = k::lc_captures_parse_both(
            id(corpus),
            dev.as_bytes(),
            held.as_bytes(),
            V2,
            V4,
            V5,
            OBS,
            &mut work,
            &mut index,
            &mut frames,
            &mut msg,
        )
        .unwrap();
        if n == -1 {
            let cap = frames.len().saturating_mul(2).min(u32::MAX as usize);
            if cap == frames.len() {
                return Err("capture exceeds tape capacity".into());
            }
            frames.resize(cap, 0);
            continue;
        }
        if n != 0 {
            msg.truncate(usize::try_from(n).unwrap());
            return Err(String::from_utf8(msg).unwrap());
        }
        break;
    }
    Ok(std::array::from_fn(|set| {
        index[4 * count * set..4 * count * (set + 1)]
            .chunks_exact(4)
            .map(|row| {
                let first = row[2] as usize;
                let end = first + row[3] as usize;
                let item = match row[1] {
                    0 => Expected::Frames(unpack(&frames[first..end])),
                    1 => Expected::Digest(held[first..end].to_owned()),
                    _ => unreachable!(),
                };
                (row[0], item)
            })
            .collect()
    }))
}
