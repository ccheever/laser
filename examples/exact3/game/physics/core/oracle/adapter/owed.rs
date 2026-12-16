// Typed reflection and the generic game/data migration cursor stay at the
// Rust boundary. Canonical records go through the same K reader as saves.
use exact_game_core::data as d;
use d::{DecodeError, Named, Reader};
impl Named for Owed {
    const NAME: &'static str = "exact.physics.owed";
}
impl d::SavedField for Owed {
    const INLINE: bool = false;
}
const OWED_ID: u64 = d::fnv1a(Owed::NAME.as_bytes());
static OWED_FIELDS: &[d::Slot] = &[
    d::Slot { tag: 0, name: "fresh", shape: bool::shape, skip: d::skip::<bool>, default: None },
    d::Slot { tag: 1, name: "edited", shape: Vec::<u32>::shape, skip: d::skip::<Vec<u32>>, default: None },
    d::Slot { tag: 2, name: "targeted", shape: Vec::<u32>::shape, skip: d::skip::<Vec<u32>>, default: None },
];
impl Clone for Owed {
    fn clone(&self) -> Self {
        let mut edited = vec![0; self.edited.len()];
        let mut targeted = vec![0; self.targeted.len()];
        let v = crate::ffi::pc_owed_copy(self.fresh, &self.edited, &self.targeted, &mut edited, &mut targeted).unwrap();
        assert_eq!(v.code, 0);
        Self { fresh: v.fresh, edited, targeted }
    }
}
impl Data for Owed {
    fn shape() -> d::Shape {
        d::Shape::Record(d::Record {
            id: OWED_ID, name: d::shown(Self::NAME),
            fields: d::fields(OWED_FIELDS), retired: d::Retired(vec![]),
        })
    }
    fn about() -> d::About {
        d::About::Record("Owed", d::Fields {
            form: d::Form::Named, marked: &d::DESCRIBED,
            fields: &[
                d::Told { default: None, unit: "", about: bool::about },
                d::Told { default: None, unit: "", about: Vec::<u32>::about },
                d::Told { default: None, unit: "", about: Vec::<u32>::about },
            ],
        })
    }
    fn encode(&self, w: &mut d::Writer) {
        let size = crate::ffi::pc_retained(9, self.edited.len().try_into().unwrap(),
                                          self.targeted.len().try_into().unwrap()).unwrap();
        let mut bytes = vec![0; size.try_into().unwrap()];
        let n = crate::ffi::pc_owed_encode(self.fresh, &self.edited, &self.targeted, &mut bytes).unwrap();
        assert_eq!(u64::from(n), size);
        w.raw(&bytes);
    }
    fn decode(r: &mut Reader) -> Result<Self, DecodeError> {
        pc_record(r, false)
    }
    fn skip(r: &mut Reader) -> Result<(), DecodeError> {
        if pc_plan(r, false) {
            return d::step(r, OWED_ID, OWED_FIELDS);
        }
        let v = crate::ffi::pc_owed_decode(&r.rest()[..r.rest().len().min(u32::MAX as usize)], &mut []).unwrap();
        pc_advance(r, &v)
    }
}
fn pc_plan(r: &Reader, saved: bool) -> bool {
    crate::ffi::pc_owed_evolved(r.saved_fields(OWED_ID).is_some(), saved, &r.rest()[..r.rest().len().min(u32::MAX as usize)]).unwrap()
}
fn pc_record(r: &mut Reader, saved: bool) -> Result<Owed, DecodeError> {
    if pc_plan(r, saved) {
        let mut c = d::Cursor::default();
        c.plan(r, OWED_ID, OWED_FIELDS)?;
        let value = Owed { fresh: c.field(r)?, edited: c.field(r)?, targeted: c.field(r)? };
        c.finish(r);
        return Ok(value);
    }
    let read = if saved { crate::ffi::pc_read_saved } else { crate::ffi::pc_owed_decode };
    let mut edited = vec![];
    let mut v = read(&r.rest()[..r.rest().len().min(u32::MAX as usize)], &mut edited).unwrap();
    if v.code == 5 {
        edited.resize((v.edited + v.targeted) as usize, 0);
        v = read(&r.rest()[..r.rest().len().min(u32::MAX as usize)], &mut edited).unwrap();
        assert_ne!(v.code, 5);
    }
    pc_advance(r, &v)?;
    let targeted = edited.split_off(v.edited as usize);
    Ok(Owed { fresh: v.fresh, edited, targeted })
}
fn pc_advance(r: &mut Reader, v: &crate::ffi::PcOwed) -> Result<(), DecodeError> {
    let at = r.position() + v.at as usize;
    r.take(v.pos as usize)?;
    match v.code {
        0 | 5 => Ok(()), // A validated preflight is sufficient to skip a record.
        1 => Err(DecodeError::End { at }),
        n => Err(DecodeError::Invalid { at, what: ["", "", "a bool", "a count within the bytes",
            "a physics layout version this reader knows"][n as usize] }),
    }
}
