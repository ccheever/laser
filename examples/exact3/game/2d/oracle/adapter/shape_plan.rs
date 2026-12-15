impl SyncState<'_> {
    fn sync_shape(
        &mut self,
        out: &mut Records<'_>,
        owner: &Owner,
        shape: Option<&Shape>,
        pixel: Option<&dyn Kind2d>,
        y: f32,
    ) {
        let mut info = [0; 12];
        let row = shape.map(Shape::words);
        let action = crate::g2::g2_shape_plan(
            row.as_ref().map_or(&[][..], |v| &v[..]),
            self.fault(Fault2d::SkipRefusals),
            self.fault(Fault2d::CircleAsBox),
            self.fault(Fault2d::RimWritesDepth),
            &mut info,
        )
        .unwrap();
        if action == 0 {
            out.remove(owner, PART_RIM);
            return Self::remove_part(out, owner, PART_SHAPE);
        }
        let s = shape.unwrap();
        let [_, a, b, c, d] = shape_kind(s.kind).map(f32::from_bits);
        match action {
            1 => {
                out.remove(owner, PART_RIM);
            }
            2 => {}
            204 => refusal::alpha("Shape fill"),
            304 => refusal::alpha("Shape outline"),
            205 => refusal::circle(a),
            206 => refusal::ring(a, b),
            207 => refusal::arc(a, b, c, d),
            208 => refusal::box_corner(a, b, c),
            209 => refusal::line(a, b, c),
            210 => refusal::capsule(a, b, c),
            211 => refusal::outline(s.outline.unwrap().width),
            _ => unreachable!(),
        }
        let f = info.map(f32::from_bits);
        let bytes = encode_payload(
            f[..4].try_into().unwrap(),
            f[4..8].try_into().unwrap(),
            [f[8], 0.0],
            info[9],
            self.parallax_bits(pixel, s.layer),
        );
        let held = out.record(owner, PART_SHAPE).and_then(|r| r.payload);
        let payload = Self::upsert(out, held, &bytes);
        let sort = self.sort_key(s.blend, s.layer, s.order, y);
        self.set_part(out, owner, PART_SHAPE, sort, payload, [info[10], info[11]]);
        if action == 2 {
            self.set_part(
                out,
                owner,
                PART_RIM,
                self.sort_key(Blend::Alpha, s.layer, s.order, y),
                payload,
                [info[10], info[11] | FLAG_RIM],
            );
        }
        self.note_y(s.order, owner);
    }
}
