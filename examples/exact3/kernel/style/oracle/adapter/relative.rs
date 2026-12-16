// The provider keeps the Unit and Comparison owners. K selects retained
// slots, moves old values and requests a clone only for each source loan.
impl Relative {
    #[doc(hidden)]
    pub fn copy(&mut self, from: &Self, mask: crate::StyleMask) {
        let mut old = [0; 256];
        let mut source = [0; 256];
        for (key, entry) in old.iter_mut().zip(&self.0) {
            *key = entry.0.bit();
        }
        for (key, entry) in source.iter_mut().zip(&from.0) {
            *key = entry.0.bit();
        }
        let mut plan = [0; 256];
        let n = laser_style::ks_relative_copy(
            &old[..self.0.len()],
            &source[..from.0.len()],
            &mask.words,
            &mut plan,
        )
        .unwrap();
        let mut previous: [Option<_>; 256] = [const { None }; 256];
        for (dst, row) in previous.iter_mut().zip(self.0.drain(..)) {
            *dst = Some(row);
        }
        self.0.reserve(n as usize);
        for &slot in &plan[..n as usize] {
            self.0.push(if slot < 256 {
                previous[slot as usize].take().unwrap()
            } else {
                from.0[slot as usize - 256].clone()
            });
        }
    }
}

pub(crate) fn k_relative_same(
    id: StyleId,
    left: Option<(Unit, f32)>,
    right: &Option<(Unit, f32)>,
) -> bool {
    let entry = |v: &Option<(Unit, f32)>| {
        let (unit, argument) = match v.as_ref().map(|r| &r.0) {
            Some(Unit::Rem) => (0, 0),
            Some(Unit::Viewport(i)) => (1, *i as u32),
            Some(Unit::Em) => (2, 0),
            Some(Unit::TextStyle(i)) => (3, u32::from(*i)),
            Some(Unit::Hairline) => (4, 0),
            Some(Unit::Ramp(i)) => (5, u32::from(*i)),
            Some(Unit::TextStyleAtMost(i)) => (6, u32::from(*i)),
            Some(Unit::FontMath(_)) => (7, 0),
            None => (8, 0),
        };
        laser_style::KsRelativeEntry {
            row: id.bit(),
            unit,
            argument,
            valueBits: v.as_ref().map_or(0, |r| r.1.to_bits()),
        }
    };
    let same = match (&left, right) {
        (Some((Unit::FontMath(a), _)), Some((Unit::FontMath(b), _))) => a == b,
        _ => false,
    };
    laser_style::ks_relative_equal(entry(&left), entry(right), same).unwrap()
}

fn pixels(id: StyleId, px: f32) -> StyleValue<'static> {
    let mut bytes = [0; 96];
    let size = laser_style::ks_style_props_pixels(id.bit(), px.to_bits(), &mut bytes).unwrap();
    match size {
        0 => StyleValue::Number(f64::from(px)),
        n => StyleValue::Text(
            std::str::from_utf8(&bytes[..n as usize])
                .unwrap()
                .to_owned()
                .into(),
        ),
    }
}

impl StyleProps {
    #[doc(hidden)]
    pub fn set_resolved(&mut self, id: StyleId, px: f32) -> bool {
        let mut patch = StyleProps::default();
        let mut selected = crate::StyleMask::EMPTY;
        let mut result = u32::from(patch.set_dynamic(id, &pixels(id, px)).is_ok());
        loop {
            match laser_style::ks_style_props_set_resolved(
                id.bit(),
                &self.mask.words,
                result,
                &mut selected.words,
            )
            .unwrap()
            {
                0 => return false,
                1 => result = if self.get(id) == patch.get(id) { 2 } else { 3 },
                2 => {
                    self.k_copy_values(&patch, selected);
                    return true;
                }
                _ => unreachable!(),
            }
        }
    }
}
