// Rust owns the callback and its error. One call marshals one enum value.
// K writes the bytes and marks the chunk boundaries.
impl Refusal {
    pub fn write<E>(&self, mut put: impl FnMut(&[u8]) -> Result<(), E>) -> Result<(), E> {
        self.emit(false, &mut put)
    }
    fn emit<E>(&self, nested: bool, put: &mut dyn FnMut(&[u8]) -> Result<(), E>) -> Result<(), E> {
        fn part<E>(
            put: &mut dyn FnMut(&[u8]) -> Result<(), E>,
            tag: u32,
            bits: u64,
            bytes: &[u8],
        ) -> Result<(), E> {
            let mut buf = [0; 9];
            let info =
                crate::rc_native::rc_receipt_part(tag, bits, bytes.len() as u64, &mut buf).unwrap();
            assert_ne!(info, 0);
            let n = (info & 255) as usize;
            put(&buf[..1])?;
            if n > 1 {
                put(&buf[1..n])?;
            }
            if info & 256 != 0 {
                put(bytes)?;
            }
            Ok(())
        }
        part(put, if nested { 5 } else { 0 }, 0, self.code.as_bytes())?;
        for arg in &self.arguments {
            match arg {
                Argument::Unsigned(n) => part(put, 1, *n, &[]),
                Argument::Float(n) => part(put, 2, (*n).into(), &[]),
                Argument::Text(t) => part(put, 3, 0, t.as_bytes()),
                Argument::Owned(t) => part(put, 3, 0, t.as_bytes()),
                Argument::Signed(n) => part(put, 4, *n as u64, &[]),
                Argument::Nested(inner) => inner.emit(true, put),
                Argument::Formats(fs) => part(put, 6, 0, fs),
                Argument::Float64(n) => part(put, 7, *n, &[]),
            }?;
        }
        Ok(())
    }
}
