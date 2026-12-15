use super::k;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Margin(pub(super) [u64; 4]);
impl Margin {
    pub fn resolve(self, port: f64) -> [f64; 2] {
        let mut dst = [0; 2];
        assert_eq!(
            k::cp_margin_resolve(&self.0, port.to_bits(), &mut dst),
            Ok(0)
        );
        dst.map(f64::from_bits)
    }
}
impl Default for Margin {
    fn default() -> Self {
        let mut dst = [0; 4];
        assert_eq!(k::cp_lists_default(&mut dst), Ok(0));
        Self(dst)
    }
}
impl Margin {
    #[allow(dead_code)]
    pub fn parse(text: &str) -> Option<Self> {
        let mut dst = [0; 4];
        (k::cp_margin_parse(text.as_bytes(), &mut dst).unwrap() == 0).then_some(Self(dst))
    }
}
