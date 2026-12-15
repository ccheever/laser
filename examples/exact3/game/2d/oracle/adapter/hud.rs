impl HudAnchor {
    pub fn place(self, view_size: Size, safe_area: Insets, box_size: Vec2, offset: Vec2) -> Vec2 {
        let v = crate::g2::g2_anchor(crate::last_zero(),
            self as u32,
            view_size.width.to_bits(),
            view_size.height.to_bits(),
            safe_area.left.to_bits(),
            safe_area.top.to_bits(),
            safe_area.right.to_bits(),
            safe_area.bottom.to_bits(),
            box_size.x.to_bits(),
            box_size.y.to_bits(),
            offset.x.to_bits(),
            offset.y.to_bits(),
        )
        .unwrap();
        Vec2::new(f32::from_bits(v as u32), f32::from_bits((v >> 32) as u32))
    }
}

impl ScreenHud {
    fn sort_key(layer: i16, order: i32) -> u64 {
        crate::g2::g2_hud_sort(layer as u16 as u32, order as u32).unwrap()
    }
    fn validate_rect(name: &str, p: Vec2, s: Vec2) {
        assert!(
            crate::g2::g2_hud_rect(p.x.to_bits(), p.y.to_bits(), s.x.to_bits(), s.y.to_bits())
                .unwrap(),
            "{name} requires finite position and finite non-negative size"
        );
    }
    fn validate_text_look(name: &str, p: Vec2, size: f32, invalid: fn(f32) -> !) {
        match crate::g2::g2_hud_text(p.x.to_bits(), p.y.to_bits(), size.to_bits()).unwrap() {
            0 => (),
            1 => panic!("{name} requires finite position"),
            2 => invalid(size),
            _ => unreachable!(),
        }
    }
    fn validate_clip(clip: Option<[f32; 4]>) {
        if let Some([x, y, w, h]) = clip {
            assert!(
                crate::g2::g2_hud_rect(x.to_bits(), y.to_bits(), w.to_bits(), h.to_bits()).unwrap(),
                "HUD clip rectangle requires finite coordinates and non-negative extents"
            );
        }
    }
}
