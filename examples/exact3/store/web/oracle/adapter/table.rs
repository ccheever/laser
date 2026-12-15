use crate::k;

fn sums_from(s: &[u64]) -> Sums {
    Sums {
        bytes: s[0],
        rows: s[1],
        deletes: s[2],
        stretch: s[3],
        leading_deletes: s[4],
        trailing_deletes: s[5],
        values: s[6],
    }
}

fn fields(first: &[u8], last: &[u8], at: Ref, sums: Sums, named: u64) -> [u64; 15] {
    let mut f = [0; 15];
    f[1] = first.len() as u64;
    f[3] = last.len() as u64;
    f[4] = at.file as u64;
    f[5] = at.offset;
    f[6] = at.checksum.into();
    f[7..14].copy_from_slice(&sums.words());
    f[14] = named;
    f
}

fn decode(page: &[u8], sum: u32) -> Result<Decoded, Refusal> {
    let mut h = [0; 10];
    let mut entries = [[0; 15]; 54];
    if !k::sw_table_decode(page, &mut h, entries.as_flattened_mut()).unwrap() {
        return Err(damage("a part table page is malformed"));
    }
    let used = &entries[..h[1] as usize];
    let key = |s: &[u64]| page[s[0] as usize..][..s[1] as usize].to_vec();
    let node = if h[0] == 0 {
        Node::Leaf(
            used.iter()
                .map(|f| Part {
                    first: key(f),
                    last: key(&f[2..]),
                    file: f[4] as u32,
                    offset: f[5],
                    checksum: f[6] as u32,
                    length: f[7] as u32,
                    rows: f[8],
                    deletes: f[9],
                    stretch: f[10],
                    leading_deletes: f[11],
                    trailing_deletes: f[12],
                    values: f[13],
                    named: f[14],
                })
                .collect(),
        )
    } else {
        Node::Inner(
            used.iter()
                .map(|f| Child {
                    key: key(f),
                    at: Ref {
                        file: f[4] as u32,
                        offset: f[5],
                        checksum: f[6] as u32,
                    },
                    sums: sums_from(&f[7..]),
                })
                .collect(),
        )
    };
    Ok(Decoded {
        level: h[0] as u8,
        sum,
        sums: sums_from(&h[2..]),
        node,
    })
}

fn search<'a>(n: usize, key: &[u8], inclusive: bool, get: impl Fn(usize) -> &'a [u8]) -> usize {
    let mut c = [0; 3];
    let mut found = &[][..];
    loop {
        let at = k::sw_table_search(&mut c, n as u32, key, found, inclusive).unwrap();
        if at == u32::MAX {
            return c[1] as usize;
        }
        found = get(at as usize);
    }
}

fn start<'a>(
    n: usize,
    bound: Bound<&[u8]>,
    reverse: bool,
    inner: bool,
    get: impl Fn(usize) -> &'a [u8],
) -> usize {
    let (key, included) = match bound {
        Bound::Unbounded => return 0,
        Bound::Included(k) => (k, true),
        Bound::Excluded(k) => (k, false),
    };
    let inclusive = k::sw_tree_inclusive(inner, reverse, included).unwrap();
    let below = search(n, key, inclusive, get);
    k::sw_table_start(n as u32, below as u32, inner, reverse).unwrap() as usize
}

impl<P: Pages> Table<P> {
    fn flush_page(
        &mut self,
        h: &[u64; 10],
        page: &mut [u8],
        key: Vec<u8>,
    ) -> Result<Child, Refusal> {
        let checksum = k::sw_table_seal(h, page).unwrap();
        let (file, offset) = self.pages.write(page)?;
        Ok(Child {
            at: Ref {
                file,
                offset,
                checksum,
            },
            key,
            sums: sums_from(&h[2..]),
        })
    }

    fn emit<'a>(
        &mut self,
        level: u8,
        loans: impl Iterator<Item = (&'a [u8], &'a [u8], [u64; 15])> + Clone,
    ) -> Result<Vec<Child>, Refusal> {
        let total = loans.clone().fold(0u64, |total, (first, last, _)| {
            k::sw_table_total(total, level != 0, first.len() as u32, last.len() as u32).unwrap()
        });
        let target = k::sw_table_target(total).unwrap();
        #[cfg(any(test, feature = "observe"))]
        let within = self.seed == Seed::PartStretchOnly;
        #[cfg(not(any(test, feature = "observe")))]
        let within = false;
        let mut out = Vec::new();
        let mut page = [0; PAGE];
        let mut h = [0; 10];
        h[0] = level as u64;
        let mut head = None;
        for (first, last, f) in loans {
            loop {
                match k::sw_table_push(&mut h, &mut page, first, last, &f, target, within).unwrap()
                {
                    0 => {
                        if k::sw_table_head(&h, false).unwrap() {
                            head = Some(first.to_vec());
                        }
                        break;
                    }
                    1 => {
                        out.push(self.flush_page(&h, &mut page, head.take().unwrap())?);
                        h = [0; 10];
                        h[0] = level as u64;
                    }
                    _ => unreachable!(),
                }
            }
        }
        if k::sw_table_head(&h, true).unwrap() {
            let key = head.unwrap();
            out.push(self.flush_page(&h, &mut page, key)?);
        }
        Ok(out)
    }
}
