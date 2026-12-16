impl PropValue {
    fn read(&self, want: u32) -> laser_style::KsPropValue {
        let (tag, bits) = match self {
            Self::Str(s) => (0, s.len() as u64),
            Self::Bool(b) => (1, *b as u64),
            Self::Int(i) => (2, *i as u64),
            Self::Float(n) => (3, n.to_bits()),
        };
        laser_style::ks_pt_read_value(tag, bits, 0, want).unwrap()
    }
    pub fn kind(&self) -> PropKind {
        PropKind::from_wire(self.read(u32::MAX).tag as u8).unwrap()
    }
    pub fn as_str(&self) -> Option<&str> {
        if self.read(0).tag == u32::MAX {
            return None;
        }
        let Self::Str(s) = self else { unreachable!() };
        Some(s)
    }
    pub fn as_bool(&self) -> Option<bool> {
        let v = self.read(1);
        (v.tag != u32::MAX).then_some(v.bits != 0)
    }
    pub fn as_int(&self) -> Option<i64> {
        let v = self.read(2);
        (v.tag != u32::MAX).then_some(v.bits as i64)
    }
    pub fn as_float(&self) -> Option<f64> {
        let v = self.read(3);
        (v.tag != u32::MAX).then_some(f64::from_bits(v.bits))
    }
}
impl From<&str> for PropValue {
    fn from(s: &str) -> Self {
        let n = laser_style::ks_pt_shared_capacity(s.len().try_into().unwrap()).unwrap();
        let mut inline = [0; 23];
        let mut shared = vec![0; n as usize];
        let text = laser_style::ks_pt_string(s.as_bytes(), &mut inline, &mut shared).unwrap();
        assert_eq!(text.refs, 1);
        let bytes = if n == 0 {
            &inline[..text.count as usize]
        } else {
            &shared[..text.count as usize]
        };
        Self::Str(std::str::from_utf8(bytes).unwrap().into())
    }
}
impl From<String> for PropValue {
    fn from(s: String) -> Self {
        Self::from(s.as_str())
    }
}
impl From<bool> for PropValue {
    fn from(b: bool) -> Self {
        Self::Bool(
            laser_style::ks_pt_read_value(1, b as u64, 0, 1)
                .unwrap()
                .bits
                != 0,
        )
    }
}
impl From<i64> for PropValue {
    fn from(i: i64) -> Self {
        Self::Int(
            laser_style::ks_pt_read_value(2, i as u64, 0, 2)
                .unwrap()
                .bits as i64,
        )
    }
}
impl From<f64> for PropValue {
    fn from(f: f64) -> Self {
        Self::Float(f64::from_bits(
            laser_style::ks_pt_read_value(3, f.to_bits(), 0, 3)
                .unwrap()
                .bits,
        ))
    }
}
