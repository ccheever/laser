use gd_ffi as k;

pub fn skip<T: Data>(r: &mut Reader) -> Done {
    match k::gd_repeat(0, 1, r.fault() as u32).unwrap() {
        2 => T::decode(r).map(drop),
        1 => T::skip(r),
        other => unreachable!("K repeat answer {other}"),
    }
}
fn indices(n: usize) -> impl Iterator<Item = usize> {
    (0..).take_while(move |&i| k::gd_repeat(i as u64, n as u64, 0).unwrap() != 0)
}
pub fn fields(slots: &[Slot]) -> Vec<Field> {
    indices(slots.len())
        .map(|i| {
            let s = &slots[i];
            Field {
                tag: s.tag,
                name: s.name,
                shape: (s.shape)(),
                default: s.default,
            }
        })
        .collect()
}
pub fn variants(alts: &[Alt]) -> Vec<Variant> {
    indices(alts.len())
        .map(|i| {
            let a = &alts[i];
            Variant {
                tag: a.tag,
                name: a.name,
                fields: fields(a.slots),
                retired: Retired(a.retired.to_vec()),
                planned: Planned(a.planned),
            }
        })
        .collect()
}
// Stack marshaling for small inputs preserves the no-allocation skip contract.
fn table<T, R>(items: &[T], word: impl Fn(&T) -> u64, f: impl FnOnce(&[u64]) -> R) -> R {
    if items.len() > 64 {
        return f(&items.iter().map(word).collect::<Vec<_>>());
    }
    let mut words = [0; 64];
    for (dst, item) in words.iter_mut().zip(items) {
        *dst = word(item);
    }
    f(&words[..items.len()])
}
fn walk(r: &mut Reader, ty: u64, saved: &[WireField], slots: &[Slot], at: &mut [u64]) -> Done {
    table(
        saved,
        |s| s.tag as u64 | u64::from(s.skip.is_some()) << 32,
        |old| {
            table(
                slots,
                |s| s.tag as u64 | u64::from(s.default.is_some()) << 32,
                |now| {
                    for i in 0.. {
                        let event =
                            k::gd_slot_next(ty, old, now, at, i, r.position() as u64).unwrap();
                        crate::codec::status(event)?;
                        let index = event.reads as usize;
                        match event.written {
                            0 => return Ok(()),
                            1 => (slots[index].skip)(r)?,
                            2 => saved[index].skip.as_ref().unwrap().skip(r)?,
                            _ => unreachable!(),
                        }
                    }
                    unreachable!()
                },
            )
        },
    )
}
pub(crate) fn items(
    r: &mut Reader,
    n: fn(&mut Reader) -> Result<usize, DecodeError>,
    step: Step,
) -> Done {
    let count = n(r)?;
    repeat(r, count, step)
}
pub fn repeat(r: &mut Reader, n: usize, step: Step) -> Done {
    for _ in indices(n) {
        step(r)?;
    }
    Ok(())
}
pub fn step(r: &mut Reader, ty: u64, slots: &[Slot]) -> Done {
    if let Some(saved) = r.saved_fields(ty) {
        return walk(r, ty, &saved, slots, &mut []);
    }
    for i in indices(slots.len()) {
        (slots[i].skip)(r)?;
    }
    Ok(())
}
pub fn step_variant(r: &mut Reader, ty: u64, alts: &[Alt]) -> Done {
    let tag = r.u32()?;
    let event = table(alts, |a| a.tag as u64, |t| k::gd_alt(ty, tag, t).unwrap());
    crate::codec::status(event)?;
    let alt = &alts[event.reads as usize];
    step(r, alt.id, alt.slots)
}
#[derive(Default)]
pub struct Cursor {
    plan: Option<(u64, &'static [Slot], Box<[u64]>, u64)>,
    index: usize,
}
impl Cursor {
    pub fn plan(&mut self, r: &mut Reader, ty: u64, slots: &'static [Slot]) -> Done {
        if let Some(saved) = r.saved_fields(ty) {
            let mut offsets = vec![u64::MAX; slots.len()].into_boxed_slice();
            walk(r, ty, &saved, slots, &mut offsets)?;
            self.plan = Some((ty, slots, offsets, r.position() as u64));
        }
        Ok(())
    }
    /// The saved plan's next slot. The required and optional reads each
    /// make their own K call below, so the adapter gate tests both paths.
    fn slot(&mut self, r: &Reader) -> (u64, u32, u64, u64) {
        let pos = r.position() as u64;
        match &self.plan {
            None => (0, 0, pos, pos),
            Some((ty, slots, at, _)) => {
                let i = self.index;
                self.index += 1;
                (*ty, slots[i].tag, at[i], pos)
            }
        }
    }
    pub fn field<T: Data>(&mut self, r: &mut Reader) -> Result<T, DecodeError> {
        let (ty, tag, offset, pos) = self.slot(r);
        let event = k::gd_cursor_read(ty, tag, offset, pos, r.fault() as u32, true).unwrap();
        crate::codec::status(event)?;
        r.seek(usize::try_from(event.absolute).unwrap());
        T::decode(r)
    }
    pub fn or_default<T: Data + Default>(&mut self, r: &mut Reader) -> Result<T, DecodeError> {
        let (ty, tag, offset, pos) = self.slot(r);
        let event = k::gd_cursor_read(ty, tag, offset, pos, r.fault() as u32, false).unwrap();
        crate::codec::status(event)?;
        r.seek(usize::try_from(event.absolute).unwrap());
        match event.written {
            1 => T::decode(r),
            2 => {
                let mut w = Writer::new();
                (self.plan.as_ref().unwrap().1[self.index - 1]
                    .default
                    .unwrap())(&mut w);
                crate::decode(w.as_bytes())
            }
            3 => Ok(T::default()),
            _ => unreachable!(),
        }
    }
    pub fn finish(&self, r: &mut Reader) {
        let end = self.plan.as_ref().map_or(u64::MAX, |p| p.3);
        r.seek(k::gd_cursor_end(r.position() as u64, end, r.fault() as u32).unwrap() as usize);
    }
}
