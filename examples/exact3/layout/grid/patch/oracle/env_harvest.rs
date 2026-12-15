pub(super) fn rect_fits_in_box(ov: LayoutRect, off: LayoutPoint, size: LayoutSize) -> bool {
    let ans = stock_rect_fits_in_box(ov, off, size);
    super::patch::emit(2, &rect_input(ov, off, size), &[ans as i64]);
    ans
}
impl PatchEnv<'_, '_> {
    pub(super) fn item_eligible(&self, ch: NodeKey, info: &NodeInfo<'_>) -> Option<(bool, bool)> {
        let ans = self.stock_item_eligible(ch, info);
        let tag = match ans {
            Some((true, _)) => 1,
            Some((_, true)) => 2,
            Some(_) => 3,
            _ => 0,
        };
        super::patch::emit(3, &self.eligible_input(ch, info), &[tag]);
        ans
    }
    pub(super) fn recover_col_w(&self, ch: NodeKey, sp: &ConstraintSpace) -> Option<LayoutUnit> {
        let ans = self.stock_recover_col_w(ch, sp);
        super::patch::emit(
            4,
            &recover_input(self.s, self.ctx.tree.style(ch), sp, None, self.calc),
            &[ans.map(raw).unwrap_or(2147483648)],
        );
        ans
    }
    pub(super) fn recover_row_h(
        &self,
        ch: NodeKey,
        sp: &ConstraintSpace,
        col: LayoutUnit,
    ) -> Option<LayoutUnit> {
        let ans = self.stock_recover_row_h(ch, sp, col);
        super::patch::emit(
            4,
            &recover_input(self.s, self.ctx.tree.style(ch), sp, Some(col), self.calc),
            &[ans.map(raw).unwrap_or(2147483648)],
        );
        ans
    }
    pub(super) fn col_area_x(&self, l: usize, r: usize) -> (i64, LayoutUnit) {
        let ans = self.stock_col_area_x(l, r);
        let last = &self.cols[r - 1];
        super::patch::emit(
            5,
            &[
                self.cols[l].start,
                last.start,
                raw(last.base),
                raw(self.geom.start[0]),
            ],
            &[ans.0, raw(ans.1)],
        );
        ans
    }
}
pub(super) fn extra() {
    let u = LayoutUnit::from_raw;
    let mut seed = 781u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed as i32
    };
    for i in 0..64 {
        let ov = LayoutRect {
            x: u(next()),
            y: u(next()),
            width: u(next() >> 1),
            height: u(next() >> 1),
        };
        let off = LayoutPoint {
            x: u(next()),
            y: u(next()),
        };
        let size = LayoutSize {
            width: u(next()),
            height: u(next()),
        };
        rect_fits_in_box(ov, off, size);
        let ov = LayoutRect {
            x: u(-10),
            y: u(-2),
            width: u(120),
            height: u(100),
        };
        let off = LayoutPoint {
            x: u(10 + (i % 3) - 1),
            y: u(2 + (i / 3 % 3) - 1),
        };
        rect_fits_in_box(
            ov,
            off,
            LayoutSize {
                width: u(120 + (i / 9 % 3)),
                height: u(100 + (i / 27 % 3)),
            },
        );
        let a = u(next());
        let b = u(next());
        let c = u(next());
        super::patch::emit(6, &[raw(a), raw(b), raw(c)], &[raw(a + (b + c))]);
    }
}
