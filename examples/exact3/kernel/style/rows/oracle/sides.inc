use laser_style as k;
impl StyleProps {
    pub fn inset_rows(
        &self,
        direction: impl FnOnce() -> super::Direction,
    ) -> [(StyleId, &Dimension); 4] {
        use StyleId::*;
        let r = &self.rare;
        let all = [
            (Top, &self.top),
            (Right, &self.right),
            (Bottom, &self.bottom),
            (Left, &self.left),
            (InsetBlockStart, &r.inset_block_start),
            (InsetBlockEnd, &r.inset_block_end),
            (InsetInlineStart, &r.inset_inline_start),
            (InsetInlineEnd, &r.inset_inline_end),
        ];
        let mut m = 0;
        let mut w = 0;
        for (i, (id, _)) in all.iter().enumerate() {
            m |= u32::from(self.mask.has(*id)) << i;
            w |= u32::from(self.written.has(*id)) << i;
        }
        let rtl = k::ks_rows_direction(m, w).unwrap() && direction() == super::Direction::Rtl;
        std::array::from_fn(|side| all[k::ks_rows_inset(m, w, side as u32, rtl).unwrap() as usize])
    }
    pub fn hit_slop(&self, env: &super::Env) -> [f32; 4] {
        let r = &self.rare;
        let x = self.overflow_x == crate::Overflow::Visible;
        let y = self.overflow_y == crate::Overflow::Visible;
        [
            &r.hit_slop_top,
            &r.hit_slop_right,
            &r.hit_slop_bottom,
            &r.hit_slop_left,
        ]
        .map(|d| {
            let value = match k::ks_rows_slop(x, y, false, 0).unwrap() {
                4294967296 => k::ks_rows_slop(x, y, true, d.at_basis(env, 0.).to_bits()).unwrap(),
                v => v,
            };
            f32::from_bits(value as u32)
        })
    }
}
fn scan(text: &str, slash: bool, mut emit: impl FnMut(usize, usize)) -> bool {
    let mut state = [0u64; 5];
    loop {
        let i = state[0] as usize;
        let end = text.len().min(i.saturating_add(65536));
        match k::ks_rows_scan(
            &text.as_bytes()[i..end],
            end == text.len(),
            slash,
            &mut state,
        )
        .unwrap()
        {
            0 => assert!(state[0] > i as u64),
            1 => emit(state[3] as usize, state[4] as usize),
            2 => return true,
            3 => return false,
            _ => unreachable!(),
        }
    }
}
pub fn values(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    scan(text, false, |a, b| out.push(&text[a..b]));
    out
}
pub fn pick(count: usize, index: usize) -> usize {
    k::ks_rows_pick(count as u64, index as u64).unwrap() as usize
}
pub fn elliptical(text: &str) -> bool {
    scan(text, true, |_, _| unreachable!())
}
impl Dimension {
    pub fn directionless(&self) -> bool {
        k::ks_rows_directionless(crate::row_json::dim(self).0).unwrap()
    }
}
