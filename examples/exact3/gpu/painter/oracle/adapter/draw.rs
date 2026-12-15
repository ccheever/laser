// Buffers lend capacity only. The K prefix is authoritative on each call.
#[derive(Default)]
struct ByteLoan {
    slab: Vec<u8>,
    end: u32,
}
impl ByteLoan {
    fn append(&mut self, data: &[u8]) {
        self.slab.resize(self.end as usize + data.len(), 0);
        let range = gp_driver::gp_bytes(&mut self.slab, self.end, data).unwrap();
        assert_ne!(range, u64::MAX);
        self.end = (range as u32) + (range >> 32) as u32;
    }
    fn bytes(&self) -> &[u8] {
        &self.slab[..self.end as usize]
    }
}
#[derive(Default)]
struct StepLoan {
    slab: Vec<u32>,
    count: u32,
}
impl StepLoan {
    fn append(&mut self, step: Step) {
        let mut row = [0; 12];
        match step {
            Step::Copy(r) => row[3..7].copy_from_slice(&[r.x, r.y, r.width, r.height]),
            Step::Draw(p, r, k, _, glyph) => {
                row[..8].copy_from_slice(&[
                    1,
                    p,
                    glyph as u32,
                    r.x,
                    r.y,
                    r.width,
                    r.height,
                    k.is_some() as u32,
                ]);
                row[8..].copy_from_slice(&k.unwrap_or_default().map(f32::to_bits));
            }
            Step::Blur(i) => {
                row[0] = 2;
                row[1] = i.try_into().unwrap();
            }
        }
        self.slab.resize(13 * (self.count as usize + 1), 0);
        assert!(gp_driver::gp_push_step(&mut self.slab, &mut self.count, &row).unwrap());
    }
    fn unpack(&self) -> Vec<Step> {
        self.slab[..13 * self.count as usize]
            .chunks_exact(13)
            .map(|p| {
                let rect = d::Rect {
                    x: p[3],
                    y: p[4],
                    width: p[5],
                    height: p[6],
                };
                match p[0] {
                    0 => Step::Copy(rect),
                    1 => Step::Draw(
                        p[1],
                        rect,
                        (p[7] != 0).then(|| std::array::from_fn(|i| f32::from_bits(p[8 + i]))),
                        p[12],
                        p[2] != 0,
                    ),
                    2 => Step::Blur(p[1] as usize),
                    _ => unreachable!(),
                }
            })
            .collect()
    }
}
