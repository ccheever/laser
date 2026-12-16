const LIMIT: u128 = u32::MAX as u128 - 1;
pub(crate) fn checked_pack<T: Value>(v: &T) -> Result<Vec<u8>, String> {
    if v.extra() + 8 > LIMIT {
        return Err("manifest arena exceeds portable slice limit".into());
    }
    crate::bridge::run(31, T::ID, &arena(v))
}
pub(crate) fn checked_list<T: Value>(values: &[T]) -> Result<Vec<u8>, String> {
    if T::list_bytes(values) + 8 > LIMIT {
        return Err("manifest arena exceeds portable slice limit".into());
    }
    let mut a = vec![0; 8];
    let x = T::list(values, &mut a);
    set(&mut a, 0, x);
    crate::bridge::run(31, 64 + T::ID, &a)
}
pub(crate) fn checked_unpack<T: Value>(wire: &[u8]) -> Result<T, String> {
    let a = crate::bridge::run(32, T::ID, wire)?;
    Ok(T::get_value(&a, slot(&a, 0)))
}
pub(crate) fn pack<T: Value>(v: &T) -> Vec<u8> {
    crate::bridge::run(31, T::ID, &arena(v)).unwrap()
}

pub(crate) fn unpack<T: Value>(wire: &[u8]) -> T {
    let a = crate::bridge::run(32, T::ID, wire).unwrap();
    T::get_value(&a, slot(&a, 0))
}

// Interface required by the unmodified private corruption fixtures.
#[cfg(test)]
#[derive(Default)]
struct Writer {
    bytes: Vec<u8>,
    spans: Vec<std::ops::Range<usize>>,
    counts: Vec<(usize, usize)>,
}
#[cfg(test)]
trait Fixture {
    fn put(&self, w: &mut Writer);
}
#[cfg(test)]
impl<T: Value> Fixture for T {
    fn put(&self, w: &mut Writer) {
        w.bytes.extend(pack(self));
    }
}
#[cfg(test)]
impl Fixture for [u8; 8] {
    fn put(&self, w: &mut Writer) {
        w.bytes.extend(self);
    }
}
#[cfg(test)]
impl Writer {
    fn elements(&mut self, entries: &[BakedMetalVariant]) {
        entries.to_vec().put(self)
    }
}
#[cfg(test)]
fn write(entries: &[BakedMetalVariant], w: &mut Writer) -> Result<(), String> {
    w.bytes = encode_metal_manifest(entries)?;
    w.spans.extend([
        0..MAGIC.len(),
        MAGIC.len()..MAGIC.len() + size_of_val(&FILE_VERSION),
    ]);
    let mut p = w.spans.last().unwrap().end;
    let spans = crate::bridge::run(33, Vec::<BakedMetalVariant>::ID, &arena(&entries.to_vec()))?;
    for item in spans.chunks_exact(8) {
        let value = slot(item, 0);
        let end = p + value as u32 as usize;
        if value >> 32 != 0 {
            w.counts.push((p, (value >> 32) as usize));
        }
        w.spans.push(p..end);
        p = end;
    }
    assert_eq!(p, w.bytes.len());
    Ok(())
}
