use crate::{k::*, Reply, Request};
use std::collections::BTreeMap;
pub const DEFAULT_CACHE_BYTES: usize = 8388608;
type Headers = Vec<(String, String)>;

pub(crate) fn flatten(headers: &Headers) -> (Vec<u8>, Vec<u32>) {
    let mut blob = vec![];
    let mut fields = vec![];
    for (a, b) in headers {
        for s in [a, b] {
            fields.push(blob.len() as u32);
            blob.extend(s.as_bytes());
            fields.push(blob.len() as u32);
        }
    }
    (blob, fields)
}
pub(crate) fn merge(old: Reply, new: &Headers, seed: u32) -> Reply {
    let (s, f) = flatten(new);
    let Reply::Response {
        status,
        mut headers,
        body,
    } = old
    else {
        unreachable!()
    };
    headers.retain(|(n, _)| loader_keep_header(n.as_bytes(), &s, &f, seed == 18).unwrap());
    headers.extend(new.iter().cloned());
    Reply::Response {
        status,
        headers,
        body,
    }
}
#[derive(Default)]
pub(crate) struct Store {
    pub book: Vec<u64>,
    keys: Vec<u8>,
    replies: BTreeMap<u32, Reply>,
}
impl Store {
    pub fn key(&mut self, req: &Request, seed: u32) -> (u32, u32) {
        let (s, f) = flatten(&req.headers);
        let mut order = vec![0; req.headers.len()];
        let mut key = vec![0; req.url.len() + req.method.len() + s.len() + order.len() * 10 + 48];
        let mut meta = [0];
        let n = loader_key(
            req.method.as_bytes(),
            req.url.as_bytes(),
            &s,
            &req.body,
            &f,
            req.cacheable,
            seed,
            &mut order,
            &mut key,
            &mut meta,
        )
        .unwrap();
        assert_ne!(n, 0);
        key.truncate(n as usize);
        let mut p = loader_intern(&mut self.book, &mut self.keys, &key).unwrap();
        if p == 0 {
            self.keys.resize(self.book[7] as usize + key.len(), 0);
            self.book.resize(20 + self.book[0] as usize * 12, 0);
            p = loader_intern(&mut self.book, &mut self.keys, &key).unwrap();
            assert_ne!(p, 0);
        }
        (p, meta[0])
    }
    pub fn release_key(&mut self, g: &[u64], key: u32) {
        loader_release_key(g, &mut self.book, &mut self.keys, key).unwrap();
    }
    pub fn borrow(&self, key: u32) -> Reply {
        self.replies[&key].clone()
    }
    pub fn conditional(&self, key: u32, req: &mut Request) -> Reply {
        let r = self.borrow(key);
        if let Reply::Response { headers, .. } = &r {
            let (s, f) = flatten(headers);
            let mut d = [0; 9];
            assert!(loader_headers(&s, &f, &mut d).unwrap());
            for (name, i) in [("If-None-Match", 5), ("If-Modified-Since", 7)] {
                if d[i + 1] != 0 {
                    req.headers.push((
                        name.into(),
                        String::from_utf8(s[d[i] as usize..d[i + 1] as usize].to_vec()).unwrap(),
                    ));
                }
            }
        }
        r
    }
    fn release(&mut self, ids: &[u32]) {
        for k in ids.iter().skip(1).take(ids[0] as usize) {
            self.replies.remove(k);
        }
    }
    pub fn store(&mut self, key: u32, id: u64, at: u64, post: bool, r: &Reply, seed: u32) {
        let Reply::Response {
            status,
            headers,
            body,
        } = r
        else {
            unreachable!()
        };
        let (s, f) = flatten(headers);
        let mut d = [0; 9];
        assert!(loader_headers(&s, &f, &mut d).unwrap());
        let mut ids = vec![0; self.book[3] as usize + 1];
        let op = loader_store(
            &mut self.book,
            key,
            id,
            at,
            body.len() as u64,
            *status as u32,
            post,
            &d,
            seed,
            &mut ids,
        )
        .unwrap();
        assert_ne!(op, 3);
        self.release(&ids);
        if op == 2 {
            self.replies.insert(key, r.clone());
        }
    }
    pub fn invalidate(&mut self, url: &str, headers: &Headers) {
        let mut scratch = vec![0; self.keys.len() + 16];
        let mut ids = vec![0; self.book[3] as usize + 1];
        let base = url.as_bytes();
        let mut norm = vec![0; base.len() + 16];
        let n = loader_url(base, b"", &mut norm).unwrap() as usize;
        assert_eq!(
            loader_invalidate(
                &mut self.book,
                &self.keys,
                base,
                &norm[..n],
                &mut scratch,
                &mut ids
            )
            .unwrap(),
            1
        );
        self.release(&ids);
        for (k, v) in headers {
            if !loader_related(k.as_bytes()).unwrap() {
                continue;
            }
            norm.resize(base.len() + v.len() + 16, 0);
            let n = loader_url(base, v.as_bytes(), &mut norm).unwrap() as usize;
            if n > 0 {
                assert_eq!(
                    loader_invalidate(
                        &mut self.book,
                        &self.keys,
                        &norm[..n],
                        &norm[..n],
                        &mut scratch,
                        &mut ids
                    )
                    .unwrap(),
                    1
                );
                self.release(&ids);
            }
        }
    }
}
