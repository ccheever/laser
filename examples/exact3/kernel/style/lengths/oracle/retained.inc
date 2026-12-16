#[derive(Clone, Default)]
pub struct Relative(Vec<laser_style::KsRelativeEntry>, Vec<super::Comparison>);

impl PartialEq for Relative {
    fn eq(&self, rhs: &Self) -> bool {
        let keys = |r: &Self| r.1.iter().map(|v| v.identity() as u64).collect::<Vec<_>>();
        laser_style::ks_len_same(&self.0, &rhs.0, &keys(self), &keys(rhs)).unwrap()
    }
}

impl std::fmt::Debug for Relative {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Relative")
            .field(&self.iter().collect::<Vec<_>>())
            .finish()
    }
}

impl Relative {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    fn unpack(&self, row: &laser_style::KsRelativeEntry) -> (Unit, f32) {
        let i = row.argument;
        let unit = match row.unit {
            0 => Unit::Rem,
            1 => Unit::Viewport(crate::ViewportUnit::ALL[i as usize]),
            2 => Unit::Em,
            3 => Unit::TextStyle(i as u8),
            4 => Unit::Hairline,
            5 => Unit::Ramp(i as u8),
            6 => Unit::TextStyleAtMost(i as u8),
            7 => Unit::FontMath(self.1[i as usize].clone()),
            _ => unreachable!(),
        };
        (unit, f32::from_bits(row.valueBits))
    }

    pub fn get(&self, id: StyleId) -> Option<(Unit, f32)> {
        let index = laser_style::ks_len_position(&self.0, id.bit()).unwrap();
        self.0.get(index as usize).map(|row| self.unpack(row))
    }

    pub fn iter(&self) -> impl Iterator<Item = (StyleId, Unit, f32)> + '_ {
        self.0.iter().map(|entry| {
            let (unit, n) = self.unpack(entry);
            (StyleId::from_bit(entry.row).unwrap(), unit, n)
        })
    }

    #[doc(hidden)]
    pub fn put(&mut self, id: StyleId, value: Option<(Unit, f32)>) {
        let mut loan = None;
        let row = value.map(|(unit, n)| {
            let (unit, argument) = match unit {
                Unit::Rem => (0, 0),
                Unit::Viewport(i) => (1, i as u32),
                Unit::Em => (2, 0),
                Unit::TextStyle(i) => (3, u32::from(i)),
                Unit::Hairline => (4, 0),
                Unit::Ramp(i) => (5, u32::from(i)),
                Unit::TextStyleAtMost(i) => (6, u32::from(i)),
                Unit::FontMath(expr) => {
                    loan = Some(expr);
                    (7, 0)
                }
            };
            laser_style::KsRelativeEntry {
                row: id.bit(),
                unit,
                argument,
                valueBits: n.to_bits(),
            }
        });
        self.transfer(row.as_slice(), loan.as_slice(), crate::StyleMask::of(id))
    }

    fn transfer(
        &mut self,
        source: &[laser_style::KsRelativeEntry],
        loans: &[super::Comparison],
        mask: crate::StyleMask,
    ) {
        let mut rows =
            vec![laser_style::KsRelativeEntry::default(); (self.0.len() + source.len()).min(256)];
        let mut holds = [0; 256];
        let result =
            laser_style::ks_len_transfer(&self.0, source, &mask.words, &mut rows, &mut holds)
                .unwrap();
        assert_ne!(result, u64::MAX);
        rows.truncate((result >> 32) as usize);
        let acquired = holds[..result as u32 as usize]
            .iter()
            .map(|&slot| {
                if slot < 256 {
                    self.1[slot as usize].clone()
                } else {
                    loans[slot as usize - 256].clone()
                }
            })
            .collect();
        *self = Self(rows, acquired);
    }

    #[doc(hidden)]
    pub fn copy(&mut self, from: &Self, mask: crate::StyleMask) {
        self.transfer(&from.0, &from.1, mask)
    }

    #[doc(hidden)]
    pub fn encode(&self, out: &mut Vec<u8>) {
        for (row, unit, n) in self.iter() {
            let (tag, index) = crate::ln::components(&unit);
            out.extend(crate::ln::prefix(row.bit(), tag, index, n));
            if let Unit::FontMath(expr) = unit {
                let mut w = crate::wire::codec::Writer::new();
                expr.encode(&mut w);
                out.extend_from_slice(w.as_slice());
            }
        }
    }
}
