fn consume(r: &mut d::Reader, n: u32) -> Result<(), d::DecodeError> {
    r.take(usize::try_from(n).unwrap())?;
    if n == 40 {
        Ok(())
    } else {
        Err(d::DecodeError::End {
            at: r.position() + r.rest().len(),
        })
    }
}
