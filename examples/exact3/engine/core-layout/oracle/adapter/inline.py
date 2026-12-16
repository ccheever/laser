"""Leave shaper calls and synthetic child ownership in the host."""
def install(source, save, substitute, adapter):
    s=substitute(source("inline.rs"), "    let italic = face.slant","/// Convert a core", """
    FontId(cl_abi::cl_face_font_id(face.family as u32,face.slant as u32).unwrap()).at_size(size)
}
""")
    s=substitute(s,"    pub(crate) lines: BTreeMap","    pub(crate) run_children:", "    pub(crate) lines: SettledLines,")
    s=substitute(s,"            lines: BTreeMap::new(),","            run_children:", "            lines: SettledLines::new(),")
    s=substitute(s,"        use exact_core::style_ir::{StylePropId, StyleValue};\n        let Some(inline)", "    // A style change", """
        use exact_core::style_ir::{StylePropId, StyleValue};
        let native = self.inline.as_ref().and_then(|i| i.native_hyphens);
        let authored = match style.extension(StylePropId::HYPHENS) {
            Some(StyleValue::Keyword(x)) => x as u32,
            _ => 65536,
        };
        cl_abi::cl_paragraph(kind as u32, self.inline.is_some(),
            cfg!(any(exact_tier2_text, test)), native.map_or(65536,u32::from), authored).unwrap()
    }
""")
    s=substitute(s, "        let changed = inline.lines.get", "    pub(crate) fn clear_inline_lines", """
        let (op, line) = lines.map_or((2,0), |value| (1,value.0));
        inline.lines.apply(op, self.txn_active, slot, line);
    }
""")
    s=s.replace("inline.lines_before = None;", "inline.lines.apply(3,false,SlotId::initial(0),0);")
    s=substitute(s,"            if let Some(before) = inline.lines_before", "            if let Some(before) = inline.run_children_before",
                 "            inline.lines.apply(4,false,SlotId::initial(0),0);")
    s=s.replace("*inline.lines.get(&id)?", "inline.lines.apply(0,false,id,0)?")
    assert "lines_before" not in s and "BTreeMap<SlotId, LinesId>" not in s
    save("inline.rs",s+"\n"+(adapter/"lines.rs").read_text())
