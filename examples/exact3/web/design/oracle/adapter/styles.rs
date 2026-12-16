use design_styles::host::Session as StyleSession;

struct Styles(RefCell<StyleSession>);

impl Default for Styles {
    fn default() -> Self {
        let mut owner = StyleSession::new(1).unwrap();
        owner.create(0).unwrap();
        Styles(RefCell::new(owner))
    }
}

impl Styles {
    fn add(&mut self, tag: u8, key: &[u8], text: &str) {
        assert!(self.0.get_mut().add(0, tag, key, text.as_bytes()).unwrap());
    }

    fn loan(&self) -> (Vec<u8>, Vec<u32>) {
        let mut s = self.0.borrow_mut();
        let size = s.size(0).unwrap();
        let mut text = vec![0; (size >> 32) as usize];
        let mut spans = vec![0; 2 * (size as u32 as usize)];
        assert!(s.dump(0, &mut text, &mut spans).unwrap());
        (text, spans)
    }

    fn assess(&self, other: &Self, same: bool, omitted: bool, shadow: bool) -> (u32, u32) {
        let (text, spans) = other.loan();
        let w = self
            .0
            .borrow_mut()
            .assess(0, &text, &spans, same, omitted, shadow)
            .unwrap();
        let w = u32::try_from(w).unwrap();
        (w & 255, w >> 8)
    }

    fn pair(&self, scheme: &str) -> Result<Option<Self>, i32> {
        let (text, spans) = self.loan();
        let mut next = Self::default();
        match next
            .0
            .get_mut()
            .fork(0, &text, &spans, scheme.as_bytes())
            .unwrap()
        {
            0 => Ok(None),
            1 => Ok(Some(next)),
            -10 => Err(-10),
            other => panic!("invalid style snapshot {other}"),
        }
    }

    fn document(&self) -> String {
        let mut s = self.0.borrow_mut();
        let mut css = vec![0; 256];
        let mut n = s.document(0, &mut css).unwrap();
        if n <= -2 {
            css.resize((-2 - n) as usize, 0);
            n = s.document(0, &mut css).unwrap();
        }
        css.truncate(usize::try_from(n).unwrap());
        String::from_utf8(css).unwrap()
    }
}
