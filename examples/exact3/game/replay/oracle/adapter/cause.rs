// Transport the external enums in declaration order. K selects the code,
// the requested nested conversion, argument positions and version.
enum Child<'a> {
    Empty,
    Content(&'a Fragment),
    Registration(&'a SimError),
    Codec(&'a DecodeError),
    Link(&'a LinkRule),
}
type Fields<'a> = (u32, Vec<Argument>, Child<'a>);
macro_rules! fields {
    ($k:expr $(,$arg:expr)*) => { ($k,vec![$(Argument::from($arg)),*],Child::Empty) }
}
fn project(
    family: u32,
    (kind, fields, source): Fields<'_>,
    saved: bool,
    text: impl FnOnce() -> String,
) -> Fragment {
    let d = grbindings::ffi::gr_cause(family, kind, saved).unwrap();
    let mut child = match (d.child, source) {
        (0, Child::Empty) => None,
        (1, Child::Content(f)) => Some(f.clone()),
        (2, Child::Registration(e)) => Some(sim(e.clone())),
        (3, Child::Codec(e)) => Some(decode(e.clone())),
        (4, Child::Link(e)) => Some(link(e)),
        _ => unreachable!(),
    };
    if d.code == 0 {
        return child.unwrap();
    }
    let mut args = vec![];
    let mut slots = d.slots;
    while slots != 0 {
        args.push(match slots & 15 {
            index @ 1..=4 => fields[index as usize - 1].clone(),
            5 => d.version.into(),
            6 => child.take().unwrap().into(),
            _ => unreachable!(),
        });
        slots >>= 4;
    }
    nested(cause_literal(d.code), args, text)
}
pub(crate) fn decode(e: DecodeError) -> Fragment {
    use DecodeError::*;
    let f = match &e {
        End { at } => fields!(0, *at),
        Invalid { at, what } => fields!(1, *at, *what),
        UnknownField { ty, tag } => fields!(2, *ty, *tag),
        MissingField { ty, tag } => fields!(3, *ty, *tag),
        UnknownVariant { ty, tag } => fields!(4, *ty, *tag),
        TooLong { capacity, len } => fields!(5, *capacity, *len),
        Reshaped { ty } => fields!(6, *ty),
    };
    project(0, f, false, || e.to_string())
}
pub(crate) fn sim(e: SimError) -> Fragment {
    use SimError::*;
    let f = match &e {
        InitialContent(t) => (0, vec![], Child::Content(t)),
        DuplicateId { name, other } => fields!(1, *name, *other),
        DuplicateList { name } => fields!(2, *name),
        DerivedReadsNothing { name } => fields!(3, *name),
        DerivedReadsUnknown { name, id } => fields!(4, *name, *id),
        Shape { what } => fields!(5, *what),
        Pause { field, why } => fields!(6, *field, *why),
        DuplicateCapability {
            name,
            first,
            second,
        } => fields!(7, *name, *first, *second),
        Content { id, why } => fields!(8, *id, *why),
    };
    project(1, f, false, || e.to_string())
}
fn link(rule: &LinkRule) -> Fragment {
    use LinkRule::*;
    let f = match rule {
        Dead(e) => fields!(0, e.index, e.generation),
        NotReciprocal => fields!(1),
        NotAnEnd => fields!(2),
        NotInItsParentsList => fields!(3),
        Cycle => fields!(4),
        _ => fields!(5),
    };
    project(2, f, false, || rule.to_string())
}
pub(crate) fn load(e: LoadError) -> Fragment {
    use LoadError::*;
    let mut saved = false;
    let f = match &e {
        Content(t) => (0, vec![], Child::Content(t)),
        NotASave => fields!(1),
        Version { saved } => fields!(2, *saved),
        Chance { saved, current } => fields!(3, *saved, *current),
        UnknownComponent { id } => fields!(4, *id),
        UnknownResource { id } => fields!(5, *id),
        DuplicateResource { id } => fields!(6, *id),
        ContentSection { id } => fields!(7, *id),
        UnknownCapability { name } => fields!(8, name.clone()),
        DuplicateCapability { name } => fields!(9, name.clone()),
        UnknownStorage { id, storage } => fields!(10, *id, *storage),
        ResourceClass {
            id,
            name,
            saved_content,
        } => {
            saved = *saved_content;
            fields!(11, *id, *name)
        }
        Mismatch {
            what,
            saved,
            current,
        } => fields!(12, *what, *saved, *current),
        ContentMismatch {
            id,
            name,
            saved,
            current,
        } => fields!(13, *id, *name, *saved, *current),
        Registration(t) => (14, vec![], Child::Registration(t)),
        Decode(t) => (15, vec![], Child::Codec(t)),
        Links { entity, rule } => (
            16,
            vec![entity.index.into(), entity.generation.into()],
            Child::Link(rule),
        ),
    };
    project(3, f, saved, || e.to_string())
}
pub(crate) fn refused(e: Refused) -> Fragment {
    use Refused::*;
    let f = match &e {
        Content(t) => (0, vec![], Child::Content(t)),
        PressLimit { player, action } => fields!(1, player.0, action.clone()),
        InputBeforeNow { at, now } => fields!(2, at.0, now.0),
        RestoreConfirmed {
            checkpoint,
            confirmed,
        } => fields!(3, checkpoint.0, confirmed.0),
        RestoreOtherHistory => fields!(4),
        RestoreOtherRecording => fields!(5),
        ConfirmAhead { through, now } => fields!(6, through.0, now.0),
        DeliveryOtherHistory => fields!(7),
        Arguments(t) => (8, vec![], Child::Codec(t)),
    };
    project(4, f, false, || e.to_string())
}
