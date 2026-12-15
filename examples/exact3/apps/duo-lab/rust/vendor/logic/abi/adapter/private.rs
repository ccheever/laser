// Only the Rust unit tests call these private helpers directly.
use super::*;
pub(super) fn header(op: u8) -> Writer {
    let mut a = Fields::default();
    a.word(op.into());
    let mut w = Writer::default();
    w.bytes(&encode(11, a).unwrap());
    w
}
pub(super) fn bytes(w: &mut Writer, b: &[u8]) {
    let mut a = Fields::default();
    a.bytes(b);
    w.bytes(&encode(12, a).unwrap())
}
pub(super) fn pairs(w: &mut Writer, pairs: &[(String, String)]) {
    let mut a = Fields::default();
    a.pairs(pairs);
    w.bytes(&encode(13, a).unwrap())
}
pub(super) fn finish(w: Writer) -> Result<Vec<u8>, String> {
    let data = w.into_vec();
    if k::labi_export(
        2,
        0,
        0,
        u32::try_from(data.len()).map_err(|_| projection::message(20))?,
    )
    .unwrap()
        == 0
    {
        return Err(projection::message(20));
    }
    Ok(data)
}
pub(super) fn reader(b: &[u8]) -> Result<Reader<'_>, String> {
    let mut r = Reader::new(b);
    decode(9, b, Fields::default(), Some(&mut r))?;
    Ok(r)
}
pub(super) fn end(r: &Reader<'_>) -> Result<(), String> {
    if k::labi_end(u32::try_from(r.remaining()).map_err(|_| projection::message(55))?).unwrap() {
        Ok(())
    } else {
        Err(projection::message(55))
    }
}
pub(super) fn encode_result(w: &mut Writer, r: Result<Answer, DataError>) {
    let mut a = Fields::default();
    a.answer(&r);
    w.bytes(&encode(7, a).unwrap())
}
pub(super) fn encode_outcome(w: &mut Writer, o: &Outcome) {
    let mut a = Fields::default();
    a.outcome(o);
    w.bytes(&encode(8, a).unwrap())
}
pub(super) fn read_result(r: &mut Reader<'_>) -> Result<Result<Answer, DataError>, String> {
    let b = r.clone().bytes(r.remaining()).unwrap();
    Ok(decode(7, b, Fields::default(), Some(r))?.answer())
}
pub(super) fn read_outcome(r: &mut Reader<'_>) -> Result<Outcome, String> {
    let b = r.clone().bytes(r.remaining()).unwrap();
    Ok(decode(8, b, Fields::default(), Some(r))?.outcome())
}
