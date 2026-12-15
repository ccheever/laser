
impl Strings {
    pub(crate) fn from_k(pool: Cow<'static, [u8]>, at: Vec<u32>) -> Self {
        Self { pool, at, extra: Vec::new() }
    }
}
