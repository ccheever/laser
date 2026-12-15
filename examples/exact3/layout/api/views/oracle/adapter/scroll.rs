use crate::wire::*;
use crate::*;

fn call(s: &[u32]) -> [u32; 9] {
    ScrollContent([0; 9]).query(s)
}
fn style_query(op: u32, b: &BoxStyle, extra: &[u32]) -> [u32; 9] {
    call(&styled(op, b, extra))
}
impl Overflow {
    pub fn computed_pair([a, b]: [Self; 2]) -> [Self; 2] {
        let d = call(&[1, a as u32, b as u32]);
        [overflow(d[0]), overflow(d[1])]
    }
    pub fn is_scrollable(self) -> bool {
        call(&[2, self as u32])[0] != 0
    }
}
impl BoxSizing {
    pub fn border_size(self, length: U, padding_and_border: U) -> U {
        unit(call(&[3, self as u32, raw(length), raw(padding_and_border)])[0])
    }
}
impl BoxStyle {
    pub fn is_scroll_container(&self) -> bool {
        style_query(4, self, &[])[0] != 0
    }
    pub fn padding_edge_inset(&self) -> LayoutSides {
        unsides(&style_query(5, self, &[]))
    }
    pub fn gutter_extent(&self, axis: usize) -> U {
        unit(style_query(6, self, &[axis as u32])[0])
    }
    pub fn specified_border_size(&self, length: U, axis: usize, edges: U) -> U {
        unit(style_query(7, self, &[raw(length), axis as u32, raw(edges)])[0])
    }
    pub fn transfer_sized(&self, ratio: AspectRatio, length: U, from: usize, edges: [U; 2]) -> U {
        let [w, h] = ratio.view_bits();
        unit(
            style_query(
                8,
                self,
                &[w, h, raw(length), from as u32, raw(edges[0]), raw(edges[1])],
            )[0],
        )
    }
    pub fn scrollport(&self, size: LayoutSize) -> LayoutRect {
        unrect(&style_query(9, self, &[raw(size.width), raw(size.height)]))
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ScrollGeometry {
    pub port: LayoutRect,
    pub overflow: LayoutRect,
}
impl ScrollGeometry {
    pub fn border_overflow(self, size: LayoutSize) -> LayoutRect {
        let mut s = [0; 11];
        s[0] = 10;
        s[1..5].copy_from_slice(&rect(self.port));
        s[5..9].copy_from_slice(&rect(self.overflow));
        s[9] = raw(size.width);
        s[10] = raw(size.height);
        unrect(&call(&s))
    }
}
pub fn has_scrollable_area(rect: LayoutRect) -> bool {
    call(&[
        11,
        raw(rect.x),
        raw(rect.y),
        raw(rect.width),
        raw(rect.height),
    ])[0]
        != 0
}
#[derive(Clone, Copy)]
pub struct ScrollContent([u32; 9]);
impl Default for ScrollContent {
    fn default() -> Self {
        Self(call(&[12]))
    }
}
impl ScrollContent {
    fn query(mut self, s: &[u32]) -> [u32; 9] {
        let n = views_k::la_views_scroll(s, &mut self.0).unwrap();
        if n == 1 && self.0[0] == u32::MAX && matches!(s[0], 14 | 15) {
            panic!("attempt to subtract with overflow")
        }
        self.0
    }
    fn edit(&mut self, mut s: [u32; 15]) {
        if !cfg!(debug_assertions) {
            s[0] |= 256;
        }
        assert_eq!(
            views_k::la_views_scroll(&s, &mut self.0).unwrap(),
            9,
            "attempt to add with overflow"
        );
    }
    #[cfg(debug_assertions)]
    pub fn visits(self) -> u32 {
        self.query(&[13])[0]
    }
    pub fn border_overflow(self, size: LayoutSize) -> LayoutRect {
        unrect(&self.query(&[
            if cfg!(debug_assertions) { 14 } else { 270 },
            raw(size.width),
            raw(size.height),
        ]))
    }
    pub fn include(&mut self, r: LayoutRect, p: LayoutPoint) {
        let mut s = [0; 15];
        s[..3].copy_from_slice(&[18, raw(p.x), raw(p.y)]);
        s[3..7].copy_from_slice(&rect(r));
        self.edit(s);
    }
    pub fn include_in_flow(
        &mut self,
        r: LayoutRect,
        p: LayoutPoint,
        port: LayoutRect,
        rev: [bool; 2],
    ) {
        self.placed(20, r, p, LayoutSize::default(), port, rev);
    }
    pub fn include_positioned(
        &mut self,
        r: LayoutRect,
        p: LayoutPoint,
        size: LayoutSize,
        port: LayoutRect,
        rev: [bool; 2],
    ) {
        self.placed(21, r, p, size, port, rev);
    }
    fn placed(
        &mut self,
        op: u32,
        r: LayoutRect,
        p: LayoutPoint,
        size: LayoutSize,
        port: LayoutRect,
        rev: [bool; 2],
    ) {
        let mut s = [0; 15];
        s[..7].copy_from_slice(&[
            op,
            raw(p.x),
            raw(p.y),
            rev[0] as u32,
            rev[1] as u32,
            raw(size.width),
            raw(size.height),
        ]);
        s[7..11].copy_from_slice(&rect(r));
        s[11..].copy_from_slice(&rect(port));
        self.edit(s);
    }
    pub fn include_flow(
        &mut self,
        p: LayoutPoint,
        size: LayoutSize,
        margin: LayoutSides,
        padding: LayoutSides,
        rev: [bool; 2],
    ) {
        let mut s = [0; 15];
        s[..7].copy_from_slice(&[
            19,
            raw(p.x),
            raw(p.y),
            rev[0] as u32,
            rev[1] as u32,
            raw(size.width),
            raw(size.height),
        ]);
        s[7..11].copy_from_slice(&sides(margin));
        s[11..].copy_from_slice(&sides(padding));
        self.edit(s);
    }
    pub fn include_block_flow_end(&mut self, bottom: LayoutSum) {
        let mut s = [0; 15];
        s[..3].copy_from_slice(&[16, bottom.raw() as u32, (bottom.raw() >> 32) as u32]);
        self.edit(s);
    }
    pub fn shift_block(&mut self, shift: U) {
        let mut s = [0; 15];
        s[0] = 17;
        s[1] = raw(shift);
        self.edit(s);
    }
    pub fn finish(
        self,
        style: &BoxStyle,
        size: LayoutSize,
        reverse: [bool; 2],
    ) -> Option<Box<ScrollGeometry>> {
        let d = self.query(&styled(
            if cfg!(debug_assertions) { 15 } else { 271 },
            style,
            &[
                raw(size.width),
                raw(size.height),
                reverse[0] as u32,
                reverse[1] as u32,
            ],
        ));
        (d[0] != 0).then(|| {
            Box::new(ScrollGeometry {
                port: unrect(&d[1..]),
                overflow: unrect(&d[5..]),
            })
        })
    }
}
