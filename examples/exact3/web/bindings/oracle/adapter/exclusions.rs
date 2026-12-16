// Preserve provider order. Each group ends at an exclusive string index.
#[derive(Default)]
struct VisitLoans {
    text: Vec<u8>,
    ends: Vec<u32>,
    groups: Vec<u32>,
}

impl VisitLoans {
    fn group(&mut self, values: impl IntoIterator<Item = String>) {
        for s in values {
            self.text.extend(s.as_bytes());
            self.ends.push(self.text.len().try_into().unwrap());
        }
        self.groups.push(self.ends.len().try_into().unwrap());
    }

    fn apply(self, item: &str, deps: &mut [String]) -> bool {
        let mut marks = vec![0; deps.len() + 1];
        let mut dst = vec![0; self.text.len() + 64];
        loop {
            let n = crate::web_k::web_bindings_exclusions(
                item.as_bytes(),
                &self.text,
                &self.ends,
                &self.groups,
                &mut marks,
                &mut dst,
            )
            .unwrap();
            if n == -1 {
                dst.resize(crate::web_k::next_capacity(dst.len()).expect("binding output exceeds K slice length"), 0);
                continue;
            }
            dst.truncate(n.try_into().unwrap());
            let mut start = 0;
            for (dep, &end) in deps.iter_mut().zip(&marks[1..]) {
                *dep = String::from_utf8(dst[start..end as usize].to_vec()).unwrap();
                start = end as usize;
            }
            assert_eq!(start, dst.len());
            return marks[0] != 0;
        }
    }
}
