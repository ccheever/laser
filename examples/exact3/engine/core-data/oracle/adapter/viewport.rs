impl Sample {
    fn pack(&self) -> [u32; 34] {
        let mut v = [0; 34];
        v[..2].copy_from_slice(&self.points.map(f32::to_bits));
        v[2..6].copy_from_slice(&self.safe_area.map(f32::to_bits));
        let f = self.fold;
        v[6..13].copy_from_slice(&[
            self.keyboard_height.to_bits(),
            self.preferences,
            f.posture.into(),
            f.cols.into(),
            f.rows.into(),
            self.ios_accessibility_text_size.map_or(0, |b| 1 + b as u32),
            f.segment_count.into(),
        ]);
        for (s, r) in f.segments.iter().zip(v[13..29].chunks_exact_mut(4)) {
            r.copy_from_slice(&[s.x, s.y, s.width, s.height].map(f32::to_bits));
        }
        v[29] = f.separating as u32;
        v[30..].copy_from_slice(&[f.hinge_x, f.hinge_w, f.hinge_y, f.hinge_h].map(f32::to_bits));
        v
    }
    fn unpack(v: [u32; 34]) -> Self {
        let n = v.map(f32::from_bits);
        Self {
            points: [n[0], n[1]],
            safe_area: n[2..6].try_into().unwrap(),
            keyboard_height: n[6],
            preferences: v[7],
            fold: ViewportFold {
                posture: u8::try_from(v[8]).unwrap(),
                cols: u8::try_from(v[9]).unwrap(),
                rows: u8::try_from(v[10]).unwrap(),
                segment_count: u8::try_from(v[12]).unwrap(),
                segments: core::array::from_fn(|i| {
                    let p = 13 + 4 * i;
                    SegmentRect::new(n[p], n[p + 1], n[p + 2], n[p + 3])
                }),
                separating: v[29] != 0,
                hinge_x: n[30],
                hinge_w: n[31],
                hinge_y: n[32],
                hinge_h: n[33],
            },
            ios_accessibility_text_size: (v[11] != 0).then_some(v[11] == 2),
        }
    }
    pub fn with_host_body(self, ios: bool, points: f32) -> Self {
        let mut v = self.pack();
        v[11] = crate::k::cd_viewport_with_host_body(ios, points.to_bits()).unwrap();
        Self::unpack(v)
    }
    pub fn resize(&mut self, next: Self, host: f32) -> Option<Self> {
        let mut v = self.pack();
        let mut old = [0; 34];
        if !crate::k::cd_viewport_resize(&mut v, &next.pack(), host.to_bits(), &mut old).unwrap() {
            return None;
        }
        *self = Self::unpack(v);
        Some(Self::unpack(old))
    }
    pub fn from_points(points: [f32; 2]) -> Self {
        let mut v = [0; 34];
        assert!(crate::k::cd_viewport_from_points(
            points[0].to_bits(),
            points[1].to_bits(),
            &mut v
        )
        .unwrap());
        Self::unpack(v)
    }
    pub fn from_env(env: &LayoutEnv) -> Self {
        let input = Self {
            points: env.viewport,
            safe_area: env.safe_area,
            keyboard_height: env.keyboard_height,
            fold: env.fold,
            preferences: 0,
            ios_accessibility_text_size: None,
        };
        let mut v = [0; 34];
        assert!(crate::k::cd_viewport_from_env(&input.pack(), &mut v).unwrap());
        Self::unpack(v)
    }
}

pub fn project(plan: &Plan, ty: TypesId, sample: &Sample) -> Option<Value> {
    let schema = crate::cd_shape(plan, ty);
    let mut meta = Vec::new();
    let mut shapes = Vec::new();
    for i in plan.type_(ty).fields.iter() {
        let field = plan.field(i);
        let kind = plan.type_(field.ty);
        let at = shapes.len();
        let mut item = u32::MAX;
        if let Some(t) = kind.elem {
            item = plan.type_(t).kind as u32;
            let shape = crate::cd_shape(plan, t);
            if shape.is_empty() {
                shapes.extend(0u32.to_le_bytes())
            } else {
                shapes.extend(shape)
            }
        }
        meta.extend([
            plan.list_maximum(field.ty).map_or(0, |m| m.get()),
            item,
            at.try_into().unwrap(),
            (shapes.len() - at).try_into().unwrap(),
        ]);
    }
    let mut dst = vec![0; 5 + 4 * schema.len() + 8 * shapes.len()];
    let n = crate::k::cd_viewport_dispatch(
        2,
        &sample.pack(),
        &meta,
        &schema,
        &shapes,
        cfg!(target_os = "ios"),
        &mut dst,
    )
    .unwrap();
    Value::from_bytes(&dst[..n as usize]).ok()
}
