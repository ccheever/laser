fn transform_inputs(&self, node: u64) -> (u32, [u64; 6]) {
    let mut mask = 0;
    let mut values = [0; 6];
    for (i, p) in [
        Property::Translate,
        Property::Translate,
        Property::Scale,
        Property::Rotate,
        Property::Opacity,
        Property::Height,
    ]
    .into_iter()
    .enumerate()
    {
        if let Some(v) = self.engine.value(node, p) {
            mask |= 1 << i;
            values[i] = if i == 1 { v.y } else { v.x }.to_bits();
        }
    }
    if self.engine.settle_time().is_some() {
        mask |= 64;
    }
    if Property::ALL.iter().any(|p| self.engine.is_held(node, *p)) {
        mask |= 128;
    }
    if self.runtime.height_program_nodes().contains(&node) {
        mask |= 256;
    }
    (mask, values)
}
