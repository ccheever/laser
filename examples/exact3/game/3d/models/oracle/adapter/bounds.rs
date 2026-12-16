impl PartBounds for Vec<exact_game_render_core::BoundId> {
    fn arrive(&self, r: &mut exact_game_render_core::Renderer, state: &State, models: &[usize]) {
        let mut edits = Vec::new();
        for &i in models {
            for (part, p) in state.models[i].parts.iter().enumerate() {
                let req = mk::g3_model_bounds(&state.plan, i as u32, part as u32, true).unwrap();
                assert_eq!(req.op, 2);
                let [lo, hi] = p.bounds.map(|[x, y, z]| Vec3::new(x, y, z));
                edits.push((self[req.target as usize], lo, hi));
            }
        }
        r.set_bounds(&edits);
    }
}
pub(super) fn register_bounds(state: &mut State, r: &mut Registrar<'_>) {
    let mut bounds = Vec::new();
    for (i, m) in state.models.iter().enumerate() {
        for part in 0..m.kinds.len() {
            let req = mk::g3_model_bounds(&state.plan, i as u32, part as u32, false).unwrap();
            assert_eq!(req.op, 1);
            assert_eq!(req.target as usize, bounds.len());
            bounds.push(r.bound(
                Vec3::splat(f32::from_bits(req.first)),
                Vec3::splat(f32::from_bits(req.count)),
            ));
        }
    }
    state.culling = Some(Box::new(bounds));
}
impl<M: Mode> Solids<M> {
    pub fn anisotropy(&mut self, max: u8) {
        let q = mk::g3_solids_anisotropy(self.drawn.is_some(), max as u32).unwrap();
        if q.status == 1 {
            self.unregistered("anisotropy", 0);
        }
        assert!(q.status == 0, "anisotropy must be in 1..=16, got {max}");
        self.anisotropy = q.detail as u8;
    }
}
// The native slice length is a u32. Try the last representable size
// before refusing a shader that still needs more output space.
#[cfg(not(exact_baked_shaders))]
const fn next_mip_capacity(len: u32) -> u32 {
    match len {
        0 => 2,
        n => n.saturating_mul(2),
    }
}
#[cfg(not(exact_baked_shaders))]
const _: () = {
    assert!(next_mip_capacity(0) == 2);
    assert!(next_mip_capacity(0x7fff_ffff) == 0xffff_fffe);
    assert!(next_mip_capacity(0x8000_0000) == u32::MAX);
    assert!(next_mip_capacity(u32::MAX) == u32::MAX);
};
#[cfg(not(exact_baked_shaders))]
pub(super) fn patch_mip_bias(text: &mut String) {
    for second in [false, true] {
        let mut buf = vec![0; text.len()];
        let n = loop {
            let n = mk::g3_model_patch_mip_bias(text.as_bytes(), second, &mut buf).unwrap();
            if n != u32::MAX {
                break n;
            }
            let next = next_mip_capacity(u32::try_from(buf.len()).unwrap()) as usize;
            assert!(next > buf.len(), "model shader exceeds the K output range");
            buf.resize(next, 0);
        };
        buf.truncate(n as usize);
        *text = String::from_utf8(buf).unwrap();
    }
}
