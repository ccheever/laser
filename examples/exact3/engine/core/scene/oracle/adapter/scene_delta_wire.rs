//! A published revision's bytes: each record, its layout and what follows it.
use super::*;

impl SceneDelta {
    pub fn encode(&self) -> Result<Vec<u8>, CoreFault> {
        let mut bytes = Vec::new();
        bytes.try_reserve_exact(self.pending.k[2] as usize)?;
        for (edit, splice) in self.records() {
            let id = edit.id();
            let fields = match &edit {
                NodeEdit::Created(n) | NodeEdit::Updated(n) if n.properties.present() => 0x80,
                _ => 0,
            };
            bytes.push(
                fields
                    | match &edit {
                        NodeEdit::Created(n) | NodeEdit::Updated(n)
                            if n.layout.is_some_and(|l| l.precise.is_some()) =>
                        {
                            0x20
                        }
                        _ => 0,
                    }
                    | match &edit {
                        NodeEdit::Created(n) | NodeEdit::Updated(n)
                            if n.layout.is_some_and(|l| l.has_presentation()) =>
                        {
                            0x40
                        }
                        _ => 0,
                    }
                    | match &edit {
                        NodeEdit::Created(n) | NodeEdit::Updated(n)
                            if n.layout.is_some() && self.extended(n.id).0 != 0 =>
                        {
                            0x10
                        }
                        _ => 0,
                    }
                    | match edit {
                        NodeEdit::Created(ref n) if splice.is_none() => {
                            if n.layout.is_some() {
                                7
                            } else {
                                6
                            }
                        }
                        NodeEdit::Removed(_) if splice.is_none() => 8,
                        NodeEdit::Updated(_) if splice.is_some() => 10,
                        NodeEdit::Created(ref n) if n.layout.is_some() => 4,
                        NodeEdit::Updated(ref n) if n.layout.is_some() => 5,
                        NodeEdit::Created(_) => 1,
                        NodeEdit::Updated(_) => 2,
                        NodeEdit::Removed(_) => 3,
                    },
            );
            bytes.extend_from_slice(&id.slot.to_le_bytes());
            bytes.extend_from_slice(&id.generation.to_le_bytes());
            if let NodeEdit::Created(n) | NodeEdit::Updated(n) = edit {
                bytes.extend_from_slice(
                    &u32::try_from(n.text.len())
                        .map_err(|_| CoreFault::OutOfBounds)?
                        .to_le_bytes(),
                );
                n.text.0.read(|v| bytes.extend_from_slice(v.as_bytes()));
                if let Some(layout) = n.layout {
                    let parent = layout.parent.unwrap_or(SlotId {
                        slot: u32::MAX,
                        generation: 0,
                    });
                    bytes.extend_from_slice(&parent.slot.to_le_bytes());
                    bytes.extend_from_slice(&parent.generation.to_le_bytes());
                    for v in [
                        layout.rect.x,
                        layout.rect.y,
                        layout.rect.width,
                        layout.rect.height,
                        layout.baseline,
                        if layout.text.precise_size == 0 {
                            layout.font_size
                        } else {
                            layout.text.precise_size as i32
                        },
                    ] {
                        bytes.extend_from_slice(&v.to_le_bytes());
                    }
                    bytes.extend_from_slice(&layout.color.to_le_bytes());
                    bytes.extend_from_slice(&[layout.direction as u8, layout.display as u8]);
                    if layout.has_presentation() {
                        bytes.extend_from_slice(&[
                            layout.text.flags(),
                            layout.text.alignment,
                            layout.appearance | u8::from(layout.relative) << 2,
                        ]);
                        bytes.extend_from_slice(&layout.text.weight.to_le_bytes());
                        let start = layout.text.start;
                        if start != Default::default() {
                            bytes.push(u8::from(start.weight_said) | start.leading_flags());
                            bytes.extend_from_slice(&start.weight.to_le_bytes());
                            bytes.extend_from_slice(&start.leading.to_le_bytes());
                        }
                        layout
                            .text
                            .face
                            .encode(layout.text.ink_flags(), layout.dark, &mut bytes);
                    }
                    if let Some(frame) = layout.precise {
                        for v in frame.bits() {
                            bytes.extend_from_slice(&v.to_le_bytes());
                        }
                    }
                    #[cfg(exact_typography)]
                    bytes.extend_from_slice(&layout.content_baseline.to_le_bytes());
                    let (extended, beside) = self.extended(n.id);
                    let beside = beside.unwrap_or_default();
                    if extended != 0 {
                        bytes.push(extended);
                    }
                    if extended & 1 != 0 {
                        let border = beside.border;
                        for w in border.widths {
                            bytes.extend_from_slice(&w.to_le_bytes());
                        }
                        for (light, dark) in border.colours {
                            bytes.extend_from_slice(&light.to_le_bytes());
                            bytes.extend_from_slice(&dark.to_le_bytes());
                        }
                        bytes.push(border.roles);
                    }
                    if let Some(s) = beside.scroll.filter(|_| extended & 2 != 0) {
                        for v in [
                            s.left,
                            s.top,
                            s.width,
                            s.height,
                            s.overflow_width,
                            s.overflow_height,
                            s.overflow_bottom,
                        ] {
                            bytes.extend_from_slice(&v.to_le_bytes());
                        }
                    }
                    if extended & 4 != 0 {
                        let t = beside.typography;
                        bytes.extend_from_slice(&t.spacing.to_le_bytes());
                        bytes.extend_from_slice(&t.clamp.to_le_bytes());
                        bytes.extend_from_slice(&[t.whitespace, t.overflow, t.decoration]);
                    }
                    if let Some(interactive) = beside.interactive {
                        bytes.push(interactive.into());
                    }
                }
                n.properties.encode(&mut bytes);
            }
            if let Some(s) = splice {
                bytes.extend_from_slice(&s.index.to_le_bytes());
            }
        }
        for s in self.child_splices() {
            bytes.push(9);
            for v in [
                s.parent.slot,
                s.parent.generation,
                s.index,
                s.remove_count,
                s.inserted_slice.len() as u32,
            ] {
                bytes.extend_from_slice(&v.to_le_bytes())
            }
            for id in s.inserted_slice {
                bytes.extend_from_slice(&id.slot.to_le_bytes());
                bytes.extend_from_slice(&id.generation.to_le_bytes())
            }
        }
        #[cfg(test)]
        if self.unwritten_border {
            return Ok(bytes);
        }
        debug_assert_eq!(bytes.len() as u64, self.pending.k[2]);
        Ok(bytes)
    }
    /// What follows a node's layout, bit 0 its border and bit 1 its scroll bounds, and the
    /// values the head holds.
    fn extended(&self, id: SlotId) -> (u8, Option<Extended>) {
        let e = self.head.extended(id);
        let bits = e.map_or(0, |e| e.bits());
        #[cfg(test)]
        if self.unwritten_border {
            return (bits & !1, e);
        }
        (bits, e)
    }
}
