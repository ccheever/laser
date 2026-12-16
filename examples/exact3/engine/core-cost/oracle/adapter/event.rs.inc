fn event(&mut self, kind: u32, id: &str, text: &str) {
    let (mut step, mut node) = (0, None);
    let (mut posted, mut ran, mut idle) = (None, None, None);
    loop {
        step = crate::k::cc_event(kind, step, node.is_some()).unwrap();
        match step {
            1 => node = self.node(id),
            2 => {
                posted = Some(self.e.post(match kind {
                    2 => Event::Press {
                        node: node.unwrap(),
                    },
                    3 => Event::Back,
                    _ => Event::Text {
                        node: node.unwrap(),
                        text: text.into(),
                    },
                }))
            }
            3 => ran = Some(self.e.run()),
            4 => idle = Some(self.e.run()),
            5 => self.note(Self::line(
                kind + 6,
                id,
                &format!("{:?}", posted.unwrap()),
                &format!("{:?}", ran.unwrap()),
                &format!("{:?}", idle.unwrap()),
                0,
            )),
            6 => self.settle(),
            7 => self.note(Self::line(
                if kind == 2 { 11 } else { 12 },
                id,
                "",
                "",
                "",
                0,
            )),
            _ => break,
        }
    }
}
pub fn press(&mut self, id: &str) {
    self.event(2, id, "")
}
pub fn type_into(&mut self, id: &str, text: &str) {
    self.event(4, id, text)
}
pub fn back(&mut self) {
    self.event(3, "", "")
}
