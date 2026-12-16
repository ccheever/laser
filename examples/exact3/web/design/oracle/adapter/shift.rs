// Expose the edits group's typed K fields to the design Value builder.
impl Shift {
    pub(crate) fn design_fields(&self) -> (String, [i64; 24]) {
        let mut text = [0; 39];
        let mut events = [0; 24];
        let n =
            design::web_edits_shift_fields(self.tag, &self.words, &mut text, &mut events).unwrap();
        (
            String::from_utf8(text[..usize::try_from(n).unwrap()].to_vec()).unwrap(),
            events,
        )
    }
}
