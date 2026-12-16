mod parts {
    use super::k;
    include!(concat!(env!("EXACT_ORACLE"), "/adapter/parts.rs"));
}
// Intern equal site keys using K comparison on bounded byte loans.
fn same_site(a: &str, b: &str) -> bool {
    let mut left = a.as_bytes().chunks(65536);
    let mut right = b.as_bytes().chunks(65536);
    loop {
        match (left.next(), right.next()) {
            (None, None) => return true,
            (x, y) => {
                if k::base_compare(x.unwrap_or_default(), y.unwrap_or_default()).unwrap() != 0 {
                    return false;
                }
            }
        }
    }
}
impl Outcome {
    fn message(&self, index: u32) -> Option<String> {
        let mut fields = parts::Fields::default();
        let name = fields.lend(&self.name, false);
        let awaits = fields.lend(&self.awaits, false);
        let mut fails = fields.lend(&self.fails, false);
        let mut pairs = vec![];
        for (a, b) in &self.failed {
            let site = fields.lend(a, true);
            if self.failed.len() == 1 && same_site(a, &self.fails) {
                fails = site.clone();
            }
            for s in [site, fields.lend(b, true)] {
                pairs.extend((s.len() as u32).to_le_bytes());
                pairs.extend(s.as_bytes());
            }
        }
        let mut dst = vec![0; (pairs.len() + 160).min(u32::MAX as usize)];
        loop {
            let n = k::slice_message(
                self.holds,
                name.as_bytes(),
                awaits.as_bytes(),
                fails.as_bytes(),
                &pairs,
                index,
                &mut dst,
            )
            .unwrap();
            if n == -1 {
                assert!(dst.len() < u32::MAX as usize, "K output exceeds one loan");
                dst.resize((dst.len() * 2).min(u32::MAX as usize), 0);
                continue;
            }
            assert!(n >= 0);
            if n == 0 {
                return None;
            }
            dst.truncate(n as usize);
            return Some(String::from_utf8(fields.expand(&dst)).unwrap());
        }
    }
    pub fn wrong(&self) -> Option<String> {
        self.message(0)
    }
}
pub struct Report(pub Vec<Outcome>);
impl Report {
    pub fn failures(&self) -> Vec<String> {
        self.0
            .iter()
            .enumerate()
            .filter_map(|(i, o)| {
                o.message(u32::try_from(i + 1).expect("outcome index exceeds u32"))
            })
            .collect()
    }
}
