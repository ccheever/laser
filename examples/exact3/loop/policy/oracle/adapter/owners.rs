use crate::pieces::{entered, k, pack};

const PAGE: usize = 65536;

type Row = (String, String);

#[derive(Debug)]
pub struct Owners {
    table: Box<[u64]>,
    text: Box<[u8]>,
}

#[derive(Debug)]
pub struct Owner<'a> {
    pub path: &'a str,
    pub owner: &'a str,
    pub prose: bool,
}

fn field(data: &[u8], span: u64) -> &str {
    let start = (span >> 32) as usize;
    std::str::from_utf8(&data[start..start + span as u32 as usize]).unwrap()
}

fn reply(data: &mut Vec<u8>, v: Result<String, String>) -> (u32, u64) {
    (
        v.is_err() as u32,
        pack(data, v.unwrap_or_else(|e| e).as_bytes()),
    )
}

fn grow(n: usize) -> usize {
    assert!(n < u32::MAX as usize);
    n.saturating_mul(2).min(u32::MAX as usize)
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
                return Err(field(&dst, code as u32 as u64).into());
            }

            let sizes = k::lo_policy_freeze(&t, &raw).unwrap();
            t.truncate((sizes >> 32) as usize);
            raw.truncate(sizes as u32 as usize);
            return Ok(Self {
                table: t.into(),
                text: raw.into(),
            });
        }
    }

    pub fn row(&self, path: &str) -> Result<Owner<'_>, String> {
        entered("row");
        if path.len() >= PAGE {
            return self.paged(path);
        }
        let mut fields = [0; 3];
        let mut n = 128;
        loop {
            let mut dst = vec![0; n];
            let result = k::lo_policy_view(
                &self.table,
                &self.text,
                path.as_bytes(),
                &mut fields,
                &mut dst,
            )
            .unwrap();
            if result == u64::MAX {
                n = grow(n);
                continue;
            }
            if result != 0 {
                return Err(field(&dst, result as u32 as u64).into());
            }
            return Ok(Owner {
                path: field(&self.text, fields[0]),
                owner: field(&self.text, fields[1]),
                prose: fields[2] != 0,
            });
        }
    }

    fn paged(&self, path: &str) -> Result<Owner<'_>, String> {
        let bytes = path.as_bytes();
        let head = &bytes[..bytes.len().min(self.text.len())];
        let mut fields = [0; 3];
        let mut message = Vec::new();
        let mut dst = vec![0; PAGE + 128];
        let mut parts = bytes.chunks(PAGE).peekable();
        while let Some(part) = parts.next() {
            let code = k::lo_policy_page(
                &self.table,
                &self.text,
                head,
                part,
                message.is_empty(),
                parts.peek().is_none(),
                &mut fields,
                &mut dst,
            )
            .unwrap();
            if code == 0 {
                return Ok(Owner {
                    path: field(&self.text, fields[0]),
                    owner: field(&self.text, fields[1]),
                    prose: fields[2] != 0,
                });
            }
            message.extend_from_slice(&dst[..code as u32 as usize]);
        }
        Err(String::from_utf8(message).unwrap())
    }

    pub fn coverage<'a>(&self, paths: impl IntoIterator<Item = &'a str>) -> Vec<String> {
        entered("coverage");
        let mut misses = Vec::new();
        let mut dst = vec![0; 1024];
        for path in paths {
            if path.len() >= PAGE {
                if let Err(message) = self.paged(path) {
                    misses.push(message);
                }
                continue;
            }
            let mut end = [0];
            loop {
                let count = k::lo_policy_coverage(
                    &self.table[2..2 + self.table[0] as usize],
                    &self.text,
                    &[path.len() as u64],
                    path.as_bytes(),
                    &mut end,
                    &mut dst,
                )
                .unwrap();
                if count == u64::MAX {
                    dst.resize(grow(dst.len()), 0);
                    continue;
                }
                if count != 0 {
                    misses.push(String::from_utf8(dst[..end[0] as usize].to_vec()).unwrap());
                }
                break;
            }
        }
        misses
    }

    pub(crate) fn shared_file(&self, file: &str) -> bool {
        entered("shared");
        k::lo_policy_shared(
            &self.table[2 + 3 * self.table[0] as usize..],
            &self.text,
            file.as_bytes(),
        )
        .unwrap()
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

        let mut text = self.text.to_vec();
        let other = merged.map_or(&[][..], |o| &o.table);
        if let Some(o) = merged {
            text.extend_from_slice(&o.text);
        }
        let mut new = vec![0; other.len()];
        assert!(k::lo_policy_join(other, &text, self.text.len() as u32, &mut new).unwrap());
        let mut submit = Some(submission);
        let mut data = vec![];
        let [(a, x), (b, y)] = reads.map(|v| reply(&mut data, v));
        let reads = [a as u64, x, b as u64, y];
        let mut state = [0; 11];
        let (mut action, mut status, mut value) = (0, 0, 0);
        let mut n = 1024;
        loop {
            let mut dst = vec![0; n];
            let mut records = vec![0; n];
            let r = k::lo_policy_resume(
                action,
                status,
                value,
                &reads,
                &mut state,
                &self.table,
                &new,
                &text,
                file.as_bytes(),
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
                action = 5;
                n = grow(n);
                continue;
            }
            let op = (r >> 32) as u32;
            if op != 0 {
                let v = match op {
                    2 => submit.take().unwrap()(),
                    3 | 4 => package(field(&dst, r as u32 as u64), op == 3).ok_or_else(String::new),
                    _ => panic!("invalid projection"),
                };
                action = op;
                (status, value) = reply(&mut data, v);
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
