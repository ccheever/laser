/// The K row that holds this box's computed style (box_style.lsrk, in the
/// published layout of shared/style.lsrk). `BoxStyle::style` is K's answer,
/// converted after each change.
pub(crate) struct KBox(alloc::vec::Vec<u32>);
impl Default for KBox {
    fn default() -> Self {
        let mut row = alloc::vec![0; 232];
        assert!(core_k::core_computed_begin(&mut row).unwrap());
        Self(row)
    }
}
// The portable style wire's words for a value (the style group's conversion).
mod k_box_values {
    /* VALUES */
}
/// The ComputedStyle a row holds: its boxes over the default text.
fn k_style(f: &[u32]) -> ComputedStyle {
    use crate::style_ir::Display;
    let get = |p: usize| k_box_values::value(f[20 + 4 * p..24 + 4 * p].try_into().unwrap());
    let a = |p: usize| f[21 + 4 * p];
    let mut s = ComputedStyle::default();
    s.width = get(1);
    s.height = get(2);
    s.display = [Display::Block, Display::Flex, Display::None, Display::Grid][a(6) as usize];
    let V::FlexDirection(flex) = get(7) else { unreachable!() };
    s.flex_direction = flex;
    let V::Align(align) = get(8) else { unreachable!() };
    s.align = align;
    s.border = get(11);
    s.border_box = a(12) == 1;
    s.position = a(14) as u8;
    s.relative = a(14) != 0;
    s.insets = core::array::from_fn(|i| get(19 + i));
    s.wrap = a(23) as u16;
    s.gap = [get(24), get(25)];
    s.justify = a(26) as u16;
    s.align_content = a(27) as u16;
    s.padding = core::array::from_fn(|i| get(28 + i));
    s.limits = [[get(32), get(33)], [get(34), get(35)]];
    s.border_width = core::array::from_fn(|i| a(36 + i));
    s.border_style = core::array::from_fn(|i| a(40 + i) as u8);
    s.align_self = a(44) as u16;
    s.overflow = [a(45) as u16, a(46) as u16];
    s.shrink_bits = a(13);
    s.grow_bits = a(47);
    s.flex_basis = get(48);
    s.margin = core::array::from_fn(|i| get(49 + i));
    s
}
impl BoxStyle {
    /// Check declarations in wire order, before constructing the retained layout.
    pub fn inspect<'a>(
        kind: BoxKind,
        direct_child: bool,
        bindings: impl Iterator<Item = BindingUse<'a>>,
        mut gap: impl FnMut(alloc::string::String),
    ) -> Self {
/* INSPECT */
        if core_k::core_box_style_close(&mut result.k.0, kind.metadata).unwrap() {
            gap("layout.border-width-grid".into());
        }
        result.style = k_style(&result.k.0);
        result
    }

    pub fn apply(&mut self, property: P, value: V) {
        let [tag, a, b, c] = k_box_values::words(value);
        core_k::core_box_style_apply(&mut self.k.0, property.0.into(), tag, a, b, c).unwrap();
        self.style = k_style(&self.k.0);
    }

    pub fn sized_image(&self) -> bool {
        core_k::core_box_style_sized_image(&self.k.0).unwrap()
    }

    fn meta(&self) -> u32 {
        [
            self.computed_limit,
            self.computed_root_edge,
            self.computed_block_offset,
            self.captioned,
            self.directed,
            self.aligned,
            self.text,
            self.leaf,
            self.plain_text,
        ]
        .iter()
        .enumerate()
        .map(|(i, &f)| (f as u32) << i)
        .sum()
    }

    /// A zero minimum cannot enlarge a block that already fills the viewport.
    pub fn viewport_with_zero_minima(&self) -> bool {
        core_k::core_box_style_viewport(&self.k.0, self.meta()).unwrap()
    }
}

