impl RootFont {
    fn send(&self, op: u32, a: u64, b: u64) -> [u64; 10] {
        let mut words = [0; 10];
        words[0] = a;
        words[1] = b;
        assert_eq!(self.port.call(op, &mut words), 0);
        words
    }
    fn host(&self) -> BodyFont {
        BodyFont::from_points(f32::from_bits(self.send(205, 0, 0)[2] as u32)).unwrap()
    }
    fn preference(&self) -> Size {
        let words = self.send(205, 0, 0);
        match words[0] {
            0 => Size::Host,
            1 => Size::Fixed(BodyFont::from_points(f32::from_bits(words[1] as u32)).unwrap()),
            2 => Size::Share(f64::from_bits(words[1])),
            code => panic!("unknown font tag {code}"),
        }
    }
    pub(super) fn publish(&self, next: Size) {
        let (tag, payload) = match next {
            Size::Host => (0, 0),
            Size::Fixed(body) => (1, body.points().to_bits().into()),
            Size::Share(share) => (2, share.to_bits()),
        };
        self.send(204, tag, payload);
    }
    fn effective(&self, host: BodyFont) -> Result<BodyFont, CoreFault> {
        match self.send(207, host.points().to_bits().into(), 0)[0] {
            0x100000000 => Err(CoreFault::InvalidPlan),
            0x200000000 => Err(CoreFault::LayoutRefused(exact_core::layout_seam::LayoutRefusalKey::FontRange)),
            bits => Ok(BodyFont::from_points(f32::from_bits(bits as u32)).unwrap()),
        }
    }
}
