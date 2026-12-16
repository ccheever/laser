impl ItemKind {
    fn te_fields(&self) -> (u32, u32, u32, u32, bool) {
        match *self {
            Self::Text => (0, 0, 0, 0, false),
            Self::InlineBoxStart {
                node, paint_only, ..
            } => (1, 0, node.index, node.generation, paint_only),
            Self::InlineBoxEnd { node, .. } => (2, 0, node.index, node.generation, false),
            Self::EmptyInline { .. } => (3, 0, 0, 0, false),
            Self::AtomicInline { out_of_flow, .. } => (4, 0, 0, 0, out_of_flow),
            Self::ForcedBreak => (5, 0, 0, 0, false),
            Self::Tab => (6, 0, 0, 0, false),
            Self::SoftHyphen => (7, 0, 0, 0, false),
            Self::BidiControl(c) => (8, c as u32, 0, 0, false),
        }
    }

    pub fn glyphless_interval(&self) -> bool {
        let (tag, scalar, ..) = self.te_fields();
        engine_k::te_item_kind_glyphless_interval(tag, scalar).unwrap()
    }

    pub(crate) fn place(&self) -> bool {
        let (tag, _, _, _, outside) = self.te_fields();
        engine_k::te_inline_place(tag, outside).unwrap()
    }
}
