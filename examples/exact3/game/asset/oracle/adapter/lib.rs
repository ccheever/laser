extern crate ga_ffi as k;
fn result(code: u32) -> Result<(), Refused> {
    use Refused::*;
    if code == 840 {
        panic!("a seeded reader indexed outside its record");
    }
    if code == 0 {
        return Ok(());
    }
    Err([
        Short,
        Magic,
        Kind,
        Version,
        Field,
        Empty,
        Overflow,
        Length,
        Grid,
        Rect,
        Samples,
        Order,
        Place,
        Palette,
        Index,
        Digest,
        Unlike,
        Absent,
        Bound,
        UnsupportedEncoding,
    ][(code - 820) as usize])
}
fn output(mut write: impl FnMut(&mut [u8], &mut [u32]) -> u32) -> Result<Vec<u8>, Refused> {
    let mut size = [0];
    result(write(&mut [], &mut size))?;
    let mut out = Vec::new();
    out.try_reserve_exact(size[0] as usize)
        .map_err(|_| Refused::Bound)?;
    out.resize(size[0] as usize, 0);
    result(write(&mut out, &mut size))?;
    Ok(out)
}
