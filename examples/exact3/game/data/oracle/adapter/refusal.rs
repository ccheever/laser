fn send<E>(
    kind: u32,
    bits: u64,
    data: &[u8],
    put: &mut dyn FnMut(&[u8]) -> Result<(), E>,
) -> Result<(), E> {
    let mut word = [0; 8];
    let mut part = 0;
    loop {
        let r = gd_ffi::gd_chunk(kind, part, bits, data, &mut word).unwrap();
        assert_eq!(r.code, 0);
        match r.tag {
            0 => return Ok(()),
            1 => put(data)?,
            2 => put(&word[..r.written as usize])?,
            _ => unreachable!(),
        }
        part = r.pos;
    }
}
impl Refusal {
    pub fn write<E>(&self, mut put: impl FnMut(&[u8]) -> Result<(), E>) -> Result<(), E> {
        self.write_body(0, &mut put)
    }
    fn write_body<E>(
        &self,
        tag: u32,
        put: &mut dyn FnMut(&[u8]) -> Result<(), E>,
    ) -> Result<(), E> {
        use Argument::*;
        send(tag, 0, self.code.as_bytes(), put)?;
        for a in &self.arguments {
            match a {
                Unsigned(x) => send(1, *x, &[], put)?,
                Float(x) => send(2, *x as u64, &[], put)?,
                Text(x) => send(3, 0, x.as_bytes(), put)?,
                Owned(x) => send(3, 0, x.as_bytes(), put)?,
                Signed(x) => send(4, *x as u64, &[], put)?,
                Nested(x) => x.write_body(5, put)?,
                Formats(x) => send(6, 0, x, put)?,
                Float64(x) => send(7, *x, &[], put)?,
            }
        }
        Ok(())
    }
}
