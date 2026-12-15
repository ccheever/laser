impl Paragraph {
    pub(super) fn candidates(&self, base: usize, source: &Range<usize>) -> &[(Range<usize>, char)] {
        let c = self
            .controls
            .iter()
            .flat_map(|(r, c)| [r.start as u64, r.end as u64, *c as u64])
            .collect::<Vec<_>>();
        let v = crate::lc::lc_lines_legacy_window(
            &c,
            base as u64,
            source.start as u64,
            source.end as u64,
        )
        .unwrap();
        &self.controls[v as u32 as usize..(v >> 32) as usize]
    }
    pub(super) fn legacy_ranges(
        &self,
        line: &LineRecord,
        base: usize,
    ) -> Vec<(usize, LayoutPoint, i32)> {
        let [h, c, p, e, s, g] = self.lc_pack_line(line, base);
        let mut d = vec![0; self.controls.len() * 4];
        let n = crate::lc::lc_lines_legacy_ranges(
            &h,
            &c,
            &p,
            &e,
            &s,
            &g,
            &mut vec![0; p.len()],
            &mut vec![0; s.len()],
            &mut d,
        )
        .unwrap();
        let u = LayoutUnit::from_raw;
        d[..usize::try_from(n).unwrap() * 4]
            .chunks_exact(4)
            .map(|r| {
                (
                    r[0] as usize,
                    LayoutPoint {
                        x: u(r[1] as i32),
                        y: u(r[2] as i32),
                    },
                    r[3] as i32,
                )
            })
            .collect()
    }
}
