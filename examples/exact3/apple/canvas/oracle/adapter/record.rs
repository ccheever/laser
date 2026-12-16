// Only K-published offsets are loaned. Record's raw field is private.
impl<'a> Record<'a> {
    pub fn canvas_loan(op:Op,raw:&'a [u8])->Self { Self{op,raw} }
}
