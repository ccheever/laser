"""Substitute only the covered driver decisions in a scratch Rust crate."""


def install(source, save, substitute, digest):
    text = source("lib.rs")
    for action, pending in [("drop(item)", "false"), ("self.undo_one(item)", "None")]:
        body = """
        let mut drain = [0; 3];
        assert!(cl_abi::cl_drain_undo(self.undo.len().try_into().unwrap(),
            budget.remaining, budget.spent, &mut drain).unwrap());
        budget.remaining = drain[1];
        budget.spent = drain[2];
        for _ in 0..drain[0] {
            let item = self.undo.pop().unwrap();
            ACTION;
        }
        if !self.undo.is_empty() { return PENDING; }
"""
        text = substitute(text, "        while !self.undo.is_empty()", "        self.txn_active = false;",
                          body.replace("ACTION", action).replace("PENDING", pending))
    save("lib.rs", text+f"\n// K implementation {digest}\n")

    text = substitute(source("undo.rs"), "    pub(super) fn len(", "    pub(super) fn push(", """
    fn cursor(&self, op: u32) -> (u32, usize) {
        let mut result = [0; 3];
        let action = cl_abi::cl_undo_cursor(self.full.len().try_into().unwrap(),
            self.last.len().try_into().unwrap(), op, &mut result).unwrap();
        assert!(action < 4);
        (action, result[2] as usize)
    }
    pub(super) fn len(&self) -> usize { self.cursor(0).1 }
    pub(super) fn is_empty(&self) -> bool { self.len() == 0 }
""")
    text = text.replace("if self.last.len() == CHUNK {", "if self.cursor(1).0 == 1 {")
    save("undo.rs", text.replace("if self.last.is_empty() {", """
        let action = self.cursor(2).0;
        if action == 3 { return None; }
        if action == 2 {"""))

    text = substitute(source("unmount.rs"), "/// The children made roots", "/// A box out", "")
    save("unmount.rs", text.replace("for child_key in unmounting.orphans.by_ref().take(ORPHANS_A_CALL)", """
        let quota = cl_abi::cl_orphans(unmounting.removed,
            unmounting.orphans.len().try_into().unwrap()).unwrap();
        for child_key in unmounting.orphans.by_ref().take(quota as usize)"""))

    save("state.rs", substitute(source("state.rs"), "        (space.is_some() || viewport.is_some())",
                                 "\n    }", """
        let mut words = [0; 4];
        let mask = cl_abi::cl_root_meta(space.is_some(), viewport.is_some(),
            space.map_or(0, |s| s.width as u32), space.map_or(0, |s| s.height as u32),
            viewport.map_or(0, |k| k.index), viewport.map_or(0, |k| k.generation),
            &mut words).unwrap();
        assert!(mask < 4);
        (mask != 0).then(|| alloc::boxed::Box::new(RootMeta {
            space: (mask & 1 != 0).then(|| exact_core::layout_seam::Constraints::new(
                words[0] as i32, words[1] as i32)),
            viewport: (mask & 2 != 0).then(|| exact_layout::NodeKey {
                index: words[2], generation: words[3] }),
        }))"""))

    text = substitute(source("convert.rs"), "        let mut ov = style.overflow;",
                      "        let overflow_axis", """
        let bits = cl_abi::cl_overflow(kind as u32, style.overflow[0] as u32,
            style.overflow[1] as u32, style.written(StylePropId::OVERFLOW_Y)).unwrap();
        let ov = [(bits & 15) as u16, (bits >> 4) as u16];""")
    save("convert.rs", substitute(text, "        let leaf_sizing = match kind",
                                  "        let mut flex_item_keywords", """
        let leaf_sizing = match cl_abi::cl_leaf_sizing(kind as u32, style.position as u32,
            style.content_sized_field(), ar_auto, aspect_ratio.is_some()).unwrap() {
            0 => LeafSizing::Intrinsic,
            1 => LeafSizing::BlockText,
            v @ (2 | 3) => LeafSizing::Replaced { ratio_from_host: v == 3 },
            _ => unreachable!(),
        };"""))

    save("flush.rs", substitute(source("flush.rs"), "            let delta = if meta.participates",
                                "            if meta.last_delta", """
            let mut frame = [offset.x.raw(), offset.y.raw(), meta.size.width.raw(),
                meta.size.height.raw(), meta.baseline.raw(), meta.first_baseline].map(|x| x as u32);
            assert!(cl_abi::cl_delta_frame(meta.participates, &mut frame).unwrap());
            let [x, y, width, height, baseline, first_line] = frame.map(|x| x as i32);
            let delta = LayoutDelta {
                id: slot, rect: Rect { x, y, width, height }, baseline, first_line,
                participates: meta.participates,
                interior: if meta.participates { meta.interior.as_deref().copied() } else { None },
            };"""))

    text = substitute(source("observations.rs"), "        if self.policy & 32 != 0 {", "\n    }",
                      "        cl_abi::cl_shift(self.policy as u32, self.by[2]).unwrap()")
    text = substitute(text, "            let gap = (i64::from(owner.size.height)", "            let keyboard", "")
    save("observations.rs", substitute(text, "            local[4] = (i64::from(units)", "\n        }",
         "            local[4] = cl_abi::cl_keyboard_depth(owner.size.height, y, h as i32, units).unwrap();"))

    text = substitute(source("leaf/reservation.rs"), "        let popup = cfg!", "        if self.txn_active", """
        let action = cl_abi::cl_reserve_action(kind as u32, cfg!(exact_select_control),
            meta.style.content_sized_field(),
            self.reservations.get(&id).map(|s| s.as_ref()) == reservation,
            meta.is_caption, meta.key.is_some(), self.is_tier2_text(kind, &meta.style)).unwrap();
        if action == 0 { return Ok(()); }
        if action == 4 { return Err(CoreFault::StaleSlot); }
        let key = meta.key;""")
    save("leaf/reservation.rs", substitute(text, "        if popup ||", "        Ok(())", """
        match action {
            1 => (),
            2 => self.mark_button_dirty(id),
            3 => self.refresh_leaf(id, key.unwrap()),
            _ => unreachable!(),
        }"""))
    save("leaf/select.rs", source("leaf/select.rs").replace("default.max(widest.saturating_add(40 * 64))",
         "cl_abi::cl_select_width(default, widest).unwrap()"))
