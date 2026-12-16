// The two map codecs belong to the web lead. Producers that yield a
// sequence instead of a map use the same framing without sorting it.
use crate::publication;
use crate::publication_map::{flat, unflat, Files};
use std::collections::{BTreeMap, BTreeSet};

pub fn frame(dst: &mut Vec<u8>, key: &str, value: &[u8]) {
    for field in [key.as_bytes(), value] {
        dst.extend(u32::try_from(field.len()).unwrap().to_le_bytes());
        dst.extend_from_slice(field);
    }
}

fn transfer(size: usize, mut call: impl FnMut(&mut [u8]) -> i64) -> Vec<u8> {
    let mut bytes = vec![0; size.clamp(256, u32::MAX as usize)];
    loop {
        let n = call(&mut bytes);
        if n == -5 {
            panic!("a published document exists");
        }
        if n != -1 {
            assert!(n >= 0 && n as usize <= bytes.len(), "K file map refused {n}");
            bytes.truncate(n as usize);
            return bytes;
        }
        let next = bytes.len().saturating_mul(2).min(u32::MAX as usize);
        assert!(next > bytes.len(), "publication map exceeds the K byte loan");
        bytes.resize(next, 0);
    }
}

fn pair(bytes: &[u8], cut: u32) -> (Files, BTreeSet<String>) {
    let (files, keys) = bytes.split_at(cut as usize);
    (unflat(files), unflat(keys).into_keys().collect())
}

pub fn collect(assets: &Files, table: Option<&[u8]>, routes: &[(String,String)], pages: &[u8],
               snapshot: bool, embedded: bool) -> (Files, BTreeSet<String>) {
    let input = flat(assets);
    let mut route_bytes = Vec::new();
    for (url, path) in routes {
        frame(&mut route_bytes, url, path.as_bytes());
    }
    let mut cut = [0];
    let bytes = transfer(input.len() + pages.len() + 256, |dst|
        publication::web_publication_collect(&input, table.unwrap_or_default(), &route_bytes,
            pages, table.is_some(), snapshot, embedded, &mut cut, dst).unwrap());
    pair(&bytes, cut[0])
}

pub fn seal(files: &Files, documents: &BTreeSet<String>, tabs: &BTreeMap<String,bool>,
            root: Option<&str>) -> (Files, BTreeSet<String>) {
    let input = flat(files);
    let mut names = Vec::new();
    let mut keys = Vec::new();
    for path in documents {
        frame(&mut names, path, &[]);
    }
    for (path, authored) in tabs {
        frame(&mut keys, path, &[u8::from(*authored)]);
    }
    let mut cut = [0];
    let bytes = transfer(input.len() + 4096, |dst|
        publication::web_publication_seal(&input, &names, &keys, root.unwrap_or_default().as_bytes(),
            root.is_some(), &mut cut, dst).unwrap());
    pair(&bytes, cut[0])
}

pub fn missing(files: &Files, lang: &str, edit_only: bool, embedded: bool) -> Files {
    let input = flat(files);
    unflat(&transfer(input.len() + 512, |dst|
        publication::web_publication_missing(&input, lang.as_bytes(), edit_only, embedded, dst).unwrap()))
}

#[derive(Default)]
pub struct Elements {
    fields: Vec<u8>,
    ranges: Vec<u64>,
}

impl Elements {
    pub fn push(&mut self, url: &str, path: &str, file: &str, range: [usize; 4]) {
        for text in [url, path, file] {
            self.fields.extend_from_slice(text.as_bytes());
            self.ranges.push(self.fields.len() as u64);
        }
        self.ranges.extend(range.map(|n| n as u64));
    }

    pub fn provenance(&self, files: &Files, hash: &str, development: bool, edit_only: bool) -> Files {
        let input = flat(files);
        unflat(&transfer(input.len() + self.fields.len() + 256, |dst|
            publication::web_publication_provenance(&input, hash.as_bytes(), &self.fields,
                &self.ranges, development, edit_only, dst).unwrap()))
    }
}
