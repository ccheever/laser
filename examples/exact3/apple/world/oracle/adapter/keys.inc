// The K cursor indexes a pair of adjacent rows. Buffers only hold the
// requested bytes and have no independent membership or ordering policy.
#[derive(Default)]
struct AwKeyLoans {
    keys: crate::k::AwKeys,
    rows: Vec<crate::k::AwKeyRow>,
    bytes: Vec<Vec<u8>>,
}

impl AwKeyLoans {
    fn step(&mut self, cursor:&mut crate::k::AwKeyCursor, name:&str, down:bool, drain:bool) -> Option<InputKind> {
        let capacity = self.keys.count as usize + 1;
        self.rows.resize(capacity, Default::default());
        self.bytes.resize_with(capacity, Vec::new);
        let mut same = false;
        loop {
            let at = cursor.at as usize;
            let rows = &mut self.rows[at..capacity.min(at+2)];
            match crate::k::aw_keys(&mut self.keys,cursor,rows,name.len() as u64,down,drain,same).unwrap() {
                0 => { self.bytes.clear(); self.rows.clear(); return None; }
                1 => {
                    let mut a = &self.bytes[at][..];
                    let mut b = name.as_bytes();
                    same = true;
                    loop {
                        match crate::k::aw_compare(a.len() as u64,b.len() as u64,same).unwrap() {
                            0 => { same=false; break; }
                            1 => break,
                            2 => {
                                let n=crate::k::aw_chunk(a.len() as u64).unwrap() as usize;
                                same=!crate::k::aw_keep_key(&a[..n],&b[..n]).unwrap();
                                a=&a[n..];
                                b=&b[n..];
                            }
                            _ => unreachable!(),
                        }
                    }
                }
                2 => self.bytes[at] = std::mem::take(&mut self.bytes[at+1]),
                3 => {
                    crate::aw_stash_bytes(&mut self.bytes[at], rows[0].size, name);
                    return Some(InputKind::Pressed(name.to_owned()));
                }
                4 => {
                    self.bytes.truncate(self.keys.count as usize);
                    return Some(InputKind::Released(name.to_owned()));
                }
                5 => {
                    let data = std::mem::take(&mut self.bytes[at]);
                    return Some(InputKind::Released(String::from_utf8(data).unwrap()));
                }
                6 => (),
                _ => unreachable!(),
            }
        }
    }
}
