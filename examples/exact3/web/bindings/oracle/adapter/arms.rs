#[derive(Default)]
pub(super) struct ArmLoans {
    names: String,
    ends: Vec<u32>,
    codes: Vec<u32>,
}

impl Membership {
    pub(super) fn take_arms(&mut self) -> Vec<(String, Vec<Code>)> {
        let ArmLoans { names, ends, codes } = std::mem::take(&mut self.arms);
        let mut dst = vec![0; ends.len() / 2 * 3 + codes.len()];
        let n = crate::web_k::web_bindings_arms(names.as_bytes(), &ends, &codes, &mut dst).unwrap();
        dst.truncate(n.try_into().unwrap());
        let mut arms = Vec::new();
        let mut rest = dst.as_slice();
        while !rest.is_empty() {
            let (header, next) = rest.split_at(3);
            let name = names[header[0] as usize..header[1] as usize].to_string();
            let (codes, next) = next.split_at(header[2] as usize);
            arms.push((
                name,
                codes
                    .chunks_exact(2)
                    .map(|row| Code {
                        offset: row[0],
                        len: row[1],
                    })
                    .collect(),
            ));
            rest = next;
        }
        arms
    }
}
