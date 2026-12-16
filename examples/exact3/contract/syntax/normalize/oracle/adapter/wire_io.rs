impl Input {
    fn packed(&self) -> Vec<u8> {
        let mut b = Vec::new();
        for n in [
            self.ops.len(),
            self.words.len(),
            self.items.len(),
            self.bytes.len(),
        ] {
            b.extend(u32::try_from(n).unwrap().to_le_bytes());
        }
        for &v in &self.ops {
            b.extend(v.to_le_bytes());
        }
        for &v in &self.words {
            b.extend(v.to_le_bytes());
        }
        for &v in &self.items {
            b.extend(v.to_le_bytes());
        }
        b.extend(&self.bytes);
        b
    }
    fn unpack(b: &mut &[u8]) -> Self {
        fn word(b: &mut &[u8]) -> u32 {
            u32::from_le_bytes(b.split_off(..4).unwrap().try_into().unwrap())
        }
        let [n, m, l, h] = [(); 4].map(|_| word(b));
        let ops = (0..n).map(|_| word(b)).collect::<Vec<_>>();
        let words = (0..m)
            .map(|_| u64::from_le_bytes(b.split_off(..8).unwrap().try_into().unwrap()))
            .collect();
        let items = (0..l).map(|_| word(b)).collect();
        let bytes = b.split_off(..h as usize).unwrap().to_vec();
        let nr = u32::try_from(ops.chunks_exact(3).filter(|p| p[0] >= 2).count()).unwrap();
        Self {
            ops,
            words,
            items,
            bytes,
            nr,
            np: n / 3 - nr,
        }
    }
    fn document(&self) -> Output {
        let mut d = Output {
            cells: self.words.clone(),
            edges: self.items.clone(),
            bytes: self.bytes.clone(),
            ..Output::default()
        };
        let mut ends = [0u32; 3];
        for op in self.ops.chunks_exact(3) {
            let i = op[0].min(2) as usize;
            let start = ends[i];
            ends[i] = ends[i]
                .checked_add(op[2])
                .expect("document exceeds u32 offsets");
            if i == 2 {
                d.rows.extend([op[0], op[1], start, ends[i]]);
            } else {
                d.ranges.extend([start, ends[i]]);
            }
        }
        d
    }
}
