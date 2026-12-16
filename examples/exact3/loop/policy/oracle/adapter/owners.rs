use crate::pieces::{entered, k, pack};

fn unpack(data: &[u8], span: u64) -> String {
    let start = (span >> 32) as usize;
    let len = span as u32 as usize;
    String::from_utf8(data[start..start + len].to_vec()).unwrap()
}

fn grow(n: usize) -> usize {
    assert!(n < u32::MAX as usize);
    (n * 2).min(u32::MAX as usize)
}

impl Owners {
    pub fn parse(text: &str) -> Result<Self, String> {
        entered("parse");
        let mut n = 1024;
        loop {
            let mut raw = vec![0; n];
            let mut dst = vec![0; n];
            let mut t = vec![0; n];
            let code = k::lo_policy_parse(
                text.as_bytes(),
                &mut vec![0; n],
                &mut raw,
                &mut vec![0; n],
                &mut vec![0; n],
                &mut t,
                &mut dst,
            )
            .unwrap();
            if code == u64::MAX {
                n = grow(n);
                continue;
            }
            if code != 0 {
                return Err(unpack(&dst, code as u32 as u64));
            }
            let count = t[0] as usize;
            let owner = (0..count)
                .map(|i| Owner {
                    path: unpack(&raw, t[2 + i]),
                    owner: unpack(&raw, t[2 + count + i]),
                    prose: t[2 + 2 * count + i] != 0,
                })
                .collect();
            let shared = t[2 + count * 3..]
                .chunks_exact(3)
                .take(t[1] as usize)
                .map(|v| Shared {
                    file: unpack(&raw, v[0]),
                    array: unpack(&raw, v[1]),
                    key: unpack(&raw, v[2]),
                })
                .collect();
            return Ok(Self { owner, shared });
        }
    }

    fn columns(&self, text: &mut Vec<u8>) -> Vec<u64> {
        let mut t = vec![self.owner.len() as u64, self.shared.len() as u64];
        t.extend(self.owner.iter().map(|o| pack(text, o.path.as_bytes())));
        t.extend(self.owner.iter().map(|o| pack(text, o.owner.as_bytes())));
        t.extend(self.owner.iter().map(|o| o.prose as u64));
        for s in &self.shared {
            for field in [&s.file, &s.array, &s.key] {
                t.push(pack(text, field.as_bytes()));
            }
        }
        t
    }

    pub fn row(&self, path: &str) -> Result<&Owner, String> {
        entered("row");
        let mut pool = vec![];
        let t = self.columns(&mut pool);
        let id = k::lo_policy_row(&t[2..2 + self.owner.len()], &pool, path.as_bytes()).unwrap();
        self.owner
            .get(id as usize)
            .ok_or_else(|| self.coverage([path]).pop().unwrap())
    }

    pub fn coverage<'a>(&self, paths: impl IntoIterator<Item = &'a str>) -> Vec<String> {
        entered("coverage");
        let mut pool = vec![];
        let t = self.columns(&mut pool);
        let mut data = vec![];
        let names: Vec<_> = paths
            .into_iter()
            .map(|s| pack(&mut data, s.as_bytes()))
            .collect();
        let mut ends = vec![0; names.len()];
        let mut n = 1024;
        loop {
            let mut dst = vec![0; n];
            let count = k::lo_policy_coverage(
                &t[2..2 + self.owner.len()],
                &pool,
                &names,
                &data,
                &mut ends,
                &mut dst,
            )
            .unwrap();
            if count == u64::MAX {
                n = grow(n);
                continue;
            }
            let mut start = 0;
            return ends[..count as usize]
                .iter()
                .map(|&end| {
                    let s = String::from_utf8(dst[start..end as usize].to_vec()).unwrap();
                    start = end as usize;
                    s
                })
                .collect();
        }
    }

    pub(crate) fn shared_file(&self, file: &str) -> bool {
        entered("shared");
        let mut pool = vec![];
        let t = self.columns(&mut pool);
        k::lo_policy_shared(&t[2 + 3 * self.owner.len()..], &pool, file.as_bytes()).unwrap()
            != u32::MAX
    }

    pub(crate) fn authorize(
        &self,
        file: &str,
        reads: [Result<String, String>; 2],
        merged: Option<&Self>,
        submission: impl FnOnce() -> Result<String, String>,
        package: impl Fn(&str, bool) -> Option<String>,
    ) -> Vec<Result<Row, String>> {
        entered("authorize");
        let mut text = vec![];
        let main = self.columns(&mut text);
        let new = merged.map(|o| o.columns(&mut text)).unwrap_or_default();
        let mut submit = Some(submission);
        let mut args = [2, 0, 2, 0, 2, 0, 2, 0, 2, 0];
        let mut data = vec![];
        let fill = |args: &mut [u64], data: &mut Vec<u8>, i: usize, v: Result<String, String>| {
            assert_eq!(args[2 * i], 2);
            args[2 * i] = v.is_err() as u64;
            args[2 * i + 1] = pack(data, v.unwrap_or_else(|e| e).as_bytes());
        };
        for (i, v) in reads.into_iter().enumerate() {
            fill(&mut args, &mut data, i, v);
        }
        let mut n = 1024;
        loop {
            let mut dst = vec![0; n];
            let mut records = vec![0; n];
            let r = k::lo_policy_authorize(
                &main,
                &new,
                &text,
                file.as_bytes(),
                &args,
                &data,
                &mut vec![0; n],
                &mut vec![0; n],
                &mut vec![0; n],
                &mut vec![0; n],
                &mut vec![0; n],
                &mut vec![0; n],
                &mut records,
                &mut dst,
            )
            .unwrap();
            if r == u64::MAX {
                n = grow(n);
                continue;
            }
            let op = (r >> 32) as usize;
            if op != 0 {
                let v = match op {
                    2 => submit.take().unwrap()(),
                    3 | 4 => {
                        package(&unpack(&dst, r as u32 as u64), op == 3).ok_or_else(String::new)
                    }
                    _ => panic!("invalid projection"),
                };
                fill(&mut args, &mut data, op, v);
                continue;
            }
            let mut bytes = dst.as_slice();
            let mut take = |size: u32| {
                let (s, rest) = bytes.split_at(size as usize);
                bytes = rest;
                String::from_utf8(s.to_vec()).unwrap()
            };
            return records
                .chunks_exact(3)
                .take(r as usize)
                .map(|v| {
                    let label = take(v[1]);
                    if v[0] == 1 {
                        Err(label)
                    } else {
                        Ok((label, take(v[2])))
                    }
                })
                .collect();
        }
    }
}
