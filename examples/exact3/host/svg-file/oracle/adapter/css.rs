use crate::ffi;

#[derive(Default)]
pub struct Sheet {
    bounds: Bounds,
    buf: Vec<u8>,
    rules: Vec<u32>,
    decl: Vec<u32>,
    m: [u32; 10],
    names: Vec<String>,
    blocks: Vec<Vec<(usize, String)>>,
    offsets: Vec<(usize, usize)>,
}

fn limit(v: usize) -> u32 {
    // A single K loan cannot contain more than u32::MAX entries.
    u32::try_from(v).unwrap_or(u32::MAX)
}
fn status(v: u32) -> Result<(), Limit> {
    match v {
        0 => Ok(()),
        2 => Err(Limit::Bytes),
        3 => Err(Limit::Rules),
        4 => Err(Limit::Declarations),
        5 => Err(Limit::Work),
        6 => Err(Limit::Nesting),
        7 => Err(Limit::Applied),
        _ => unreachable!(),
    }
}
fn text(buf: &[u8], a: u32, b: u32) -> String {
    std::str::from_utf8(&buf[a as usize..b as usize])
        .unwrap()
        .to_owned()
}

impl Sheet {
    pub fn parse(&mut self, s: &str, dropped: &mut Vec<String>) -> Result<(), Limit> {
        let b = self.bounds;
        self.m[6..].copy_from_slice(&[
            limit(b.bytes),
            limit(b.rules),
            limit(b.declarations),
            limit(b.nesting),
        ]);
        let start = self.m[2] as usize;
        self.buf
            .resize((self.m[1] as usize + s.len()).min(u32::MAX as usize), 0);
        loop {
            self.rules
                .resize((self.rules.len() * 2).clamp(64, u32::MAX as usize), 0);
            self.decl
                .resize((self.decl.len() * 2).clamp(64, u32::MAX as usize), 0);
            let rc = ffi::svg_sheet(
                s.as_bytes(),
                &mut self.buf,
                &mut self.rules,
                &mut self.decl,
                &mut self.m,
            )
            .unwrap();
            if rc == 1 {
                continue;
            }
            status(rc)?;
            break;
        }
        self.rules.truncate(self.m[2] as usize);
        self.decl.truncate(self.m[3] as usize);
        let mut ids = vec![0; self.decl.len() / 4];
        let count = ffi::svg_ids(
            &self.buf,
            &self.decl,
            &mut vec![0; self.decl.len()],
            &mut ids,
        )
        .unwrap();
        self.names.resize(count as usize, String::new());
        for rule in self.rules[start..].chunks_exact(5) {
            if rule[0] == 0 {
                dropped.push(text(&self.buf, rule[1], rule[2]));
                continue;
            }
            if rule[3] as usize / 4 < self.offsets.len() {
                continue;
            }
            let mut block = vec![];
            for i in rule[3] as usize / 4..rule[4] as usize / 4 {
                let r = &self.decl[i * 4..];
                let key = ids[i] as usize;
                self.names[key] = text(&self.buf, r[0], r[1]);
                self.offsets.push((self.blocks.len(), block.len()));
                block.push((key, text(&self.buf, r[2], r[3])));
            }
            self.blocks.push(block);
        }
        Ok(())
    }
    pub fn matching(
        &self,
        tag: &str,
        id: Option<&str>,
        classes: &[&str],
        budget: &mut usize,
    ) -> Result<Vec<&(usize, String)>, Limit> {
        let lent = limit(*budget);
        let mut info = [lent, 0];
        let n = self.m[4] as usize;
        let mut buckets = vec![0; n * 8];
        let mut links = vec![0; self.rules.len() / 5];
        assert!(ffi::svg_index(&self.buf, &self.rules, &mut buckets, &mut links).unwrap());
        let mut hits = vec![];
        loop {
            let rc = ffi::svg_match(
                &self.buf,
                &self.rules,
                &buckets,
                &links,
                tag.as_bytes(),
                id.unwrap_or_default().as_bytes(),
                classes.join(" ").as_bytes(),
                &mut vec![0; (classes.len() * 8).min(u32::MAX as usize)],
                &mut vec![0; n],
                &mut vec![0; n],
                &mut vec![0; n],
                &mut hits,
                &mut info,
            )
            .unwrap();
            if rc == 1 {
                hits.resize(info[1] as usize, 0);
                continue;
            }
            *budget -= (lent - info[0]) as usize;
            status(rc)?;
            break;
        }
        Ok(hits
            .iter()
            .map(|&i| {
                let (b, j) = self.offsets[i as usize];
                &self.blocks[b][j]
            })
            .collect())
    }
    pub fn winners<'a>(&'a self, decls: &[&'a (usize, String)]) -> Vec<(&'a str, &'a str)> {
        let ids = decls
            .iter()
            .map(|d| u32::try_from(d.0).expect("property index exceeds u32"))
            .collect::<Vec<_>>();
        let mut picks = vec![0; ids.len()];
        let n = ffi::svg_winners(
            &ids,
            &mut vec![0; (ids.len() * 4).min(u32::MAX as usize)],
            &mut picks,
        )
        .unwrap();
        picks[..n as usize]
            .iter()
            .map(|&i| {
                let (id, v) = decls[i as usize];
                (self.names[*id].as_str(), v.as_str())
            })
            .collect()
    }
    #[cfg(test)]
    fn name(&self, i: usize) -> &str {
        &self.names[i]
    }
    #[cfg(test)]
    fn intern(&mut self, name: String) -> usize {
        let mut buf = vec![];
        let mut rows = vec![];
        for s in self.names.iter().chain([&name]) {
            let at = u32::try_from(buf.len()).expect("property name offset exceeds u32");
            buf.extend(s.as_bytes());
            rows.extend([
                at,
                u32::try_from(buf.len()).expect("property name offset exceeds u32"),
                0,
                0,
            ]);
        }
        let mut ids = vec![0; rows.len() / 4];
        let n = ffi::svg_ids(&buf, &rows, &mut vec![0; rows.len()], &mut ids).unwrap();
        if n as usize > self.names.len() {
            self.names.push(name);
        }
        *ids.last().unwrap() as usize
    }
}
pub fn declarations(s: &str) -> Vec<(String, String)> {
    let mut buf = vec![0; s.len()];
    let mut rows = vec![0; s.len() + 4];
    let n = ffi::svg_inline(s.as_bytes(), &mut buf, &mut rows).unwrap();
    rows[..n as usize]
        .chunks_exact(4)
        .map(|r| (text(&buf, r[0], r[1]), text(&buf, r[2], r[3])))
        .collect()
}
pub fn charge_applied(winners: &[(&str, &str)], budget: &mut usize) -> Result<(), Limit> {
    let lens = winners
        .iter()
        .flat_map(|(n, v)| [n.len() as u64, v.len() as u64])
        .collect::<Vec<_>>();
    let left = ffi::svg_applied(&lens, *budget as u64).unwrap();
    if left == u64::MAX {
        return Err(Limit::Applied);
    }
    *budget = left as usize;
    Ok(())
}
