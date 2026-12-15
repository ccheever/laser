pub(crate) struct FieldLayout(Vec<i32>);

impl FieldLayout {
    pub(crate) fn new(value: &str, width: usize, multiline: bool, secure: bool) -> Self {
        let mut stops = vec![0; 2 * (value.len() + 1)];
        let count = crate::k::term_paint_layout(
            value.as_bytes(),
            width.try_into().unwrap_or(u32::MAX),
            multiline,
            secure,
            false,
            false,
            0,
            &[],
            &mut vec![0; value.len()],
            &mut stops,
            &mut [],
        )
        .unwrap();
        assert_ne!(count, u32::MAX);
        stops.truncate(2 * count as usize);
        Self(stops)
    }

    pub(crate) fn vertical(&self, pos: usize, up: bool) -> usize {
        crate::k::term_paint_vertical(&self.0, pos.try_into().unwrap(), up).unwrap() as usize
    }
}
