//! @ref LLP 0007#q2-lexer-native--2026-10-23 — P46: immutable Number and recursive JSON shapes
//! Prelude records and enums use the same nominal shapes as user declarations.
use super::*;

impl Lower<'_> {
    pub(super) fn prelude_shapes(&mut self, names: &[&str]) -> Vec<(Span, DefId)> {
        let mut shapes = vec![];
        for (i, info) in self.tables.defs.iter().enumerate() {
            if !matches!(info.kind, DefKind::Record | DefKind::Enum)
                || info.span.is_some()
                || !names.contains(&info.name.as_str())
            {
                continue;
            }
            let def = DefId(i as u32);
            if self.tables.variants.contains_key(&def) {
                self.enums.insert(def, self.program.enums.len());
                self.program.enums.push(ir::EnumDef {
                    name: format!("prelude_{}", info.name),
                    variants: vec![],
                });
            } else {
                self.records.insert(def, self.program.records.len());
                self.program.records.push(ir::RecordDef {
                    name: format!("prelude_{}", info.name),
                    fields: vec![],
                    object: false,
                });
            }
            shapes.push((Span::new(laser_core::FileId(0), 0, 0), def));
        }
        shapes
    }
}
