use crate::tools_k::ffi;

fn grow<T: Default + Clone>(buf: &mut Vec<T>) {
    let n = buf.len().saturating_mul(2).clamp(128, u32::MAX as usize);
    assert!(n > buf.len());
    buf.resize(n, T::default());
}
fn schema(s: Option<&Shape>) -> (Vec<u8>, Vec<u8>) {
    let Some(s) = s else { return (vec![], vec![]) };
    let mut w = crate::data::Writer::new();
    s.encode(&mut w);
    (w.as_bytes().to_vec(), crate::tools_k::labels(s))
}
fn text(mut bytes: Vec<u8>, n: u32) -> String {
    bytes.truncate(n as _);
    String::from_utf8(bytes).unwrap()
}
fn section(s: &Section) -> u32 {
    use Section::*;
    match s {
        Identity => 1,
        Schema => 2,
        Clock => 3,
        Arguments => 4,
        ContentArguments => 5,
        Allocator => 6,
        Component(_) => 7,
        Resource(_) => 8,
        Input => 9,
        Messages => 10,
        Cues => 11,
        Emitted => 12,
        Capability(_) => 13,
    }
}

fn load_error(d: ffi::GcToolsAnswer, a: &[u8], b: &[u8]) -> LoadError {
    let at = d.lo as usize;
    let id = d.detail;
    match d.status {
        1 => LoadError::NotASave,
        2 => LoadError::Version { saved: id as u32 },
        3 | 21 => DecodeError::End { at }.into(),
        4 | 22 => {
            let what = match d.why {
                1 => "a bool",
                2 => "a length within the bytes",
                3 => "a count within the bytes",
                4 => "UTF-8",
                5 => "the end of the value",
                6 => "a shape",
                7 => "a shape nested at most 64 deep",
                8 => "unique field tags; give each field its own tag",
                9 => "a count whose entries fit in the remaining bytes",
                10 if d.status == 4 => {
                    "resources in increasing id order; write each resource once in id order"
                }
                10 => "a count the bytes that remain can hold",
                11 => "valid compact save section",
                _ => unreachable!("{d:?}"),
            };
            DecodeError::Invalid { at, what }.into()
        }
        5 => LoadError::Chance {
            saved: id,
            current: crate::CHANCE_ID,
        },
        6 => LoadError::UnknownStorage {
            id,
            storage: d.why as u8,
        },
        7 => LoadError::DuplicateResource { id },
        8 => LoadError::ContentSection { id },
        9 => {
            let bytes = if d.hi == 1 { a } else { b };
            LoadError::DuplicateCapability {
                name: std::str::from_utf8(&bytes[at..at + d.why as usize])
                    .unwrap()
                    .into(),
            }
        }
        25 => DecodeError::UnknownVariant {
            ty: id,
            tag: d.index,
        }
        .into(),
        _ => unreachable!("{d:?}"),
    }
}

fn compare(
    a: &[u8],
    b: &[u8],
    deep: bool,
    retained: Option<&dyn Fn(u64) -> Option<Difference>>,
    skipped: &[u64],
) -> Result<Option<Difference>, LoadError> {
    let (mut l, mut r, mut nodes) = (vec![0; 96], vec![0; 96], vec![0; 512]);
    let (mut left, mut right, mut opt) = (vec![0; 128], vec![0; 128], vec![0; 128]);
    let (mut x, mut y, mut path) = (vec![0; 128], vec![0; 128], vec![0; 200]);
    let (mut wire, mut names) = (vec![], vec![]);
    let mut resumed = 0;
    let d = loop {
        let d = ffi::gc_tools_explain(
            a,
            b,
            deep,
            retained.is_some(),
            resumed,
            skipped,
            &wire,
            &names,
            &mut l,
            &mut r,
            &mut nodes,
            &mut left,
            &mut right,
            &mut opt,
            &mut x,
            &mut y,
            &mut path,
        )
        .unwrap();
        match d.status {
            0 => break d,
            12 => {
                grow(&mut l);
                grow(&mut r);
            }
            13 => grow(&mut nodes),
            14 => {
                grow(&mut left);
                grow(&mut right);
            }
            15 => {
                if let Some(found) = retained.unwrap()(d.id) {
                    return Ok(Some(found));
                }
                resumed = d.index + 1;
            }
            16 => {
                let ty = match d.section {
                    9 => Pending::shape(),
                    10 => Vec::<Message>::shape(),
                    11 => Vec::<Cue>::shape(),
                    _ => unreachable!(),
                };
                (wire, names) = schema(Some(&ty));
            }
            17 => {
                let (x, y) = pointer_difference(
                    &a[d.lo as usize..d.hi as usize],
                    d.index,
                    &b[d.other as usize..d.end as usize],
                    d.generation,
                )?
                .unwrap_or_else(|| ("these bytes".into(), "other bytes".into()));
                return Ok(Some(Difference::at(Section::Input, x, y)));
            }
            18 => {
                grow(&mut x);
                grow(&mut y);
            }
            19 => grow(&mut opt),
            _ => return Err(load_error(d, a, b)),
        }
    };
    let section = match d.section {
        0 => return Ok(None),
        1 => Section::Identity,
        2 => Section::Schema,
        3 => Section::Clock,
        4 => Section::Arguments,
        5 => Section::ContentArguments,
        6 => Section::Allocator,
        7 => Section::Component(d.id),
        8 => Section::Resource(d.id),
        9 => Section::Input,
        10 => Section::Messages,
        11 => Section::Cues,
        12 => Section::Emitted,
        13 => {
            let src = if d.id == 2 { b } else { a };
            Section::Capability(
                std::str::from_utf8(&src[d.lo as usize..d.hi as usize])
                    .unwrap()
                    .into(),
            )
        }
        _ => unreachable!(),
    };
    path.truncate(d.depth as _);
    let entity = (d.entity != 0).then_some(Entity {
        index: d.index,
        generation: d.generation,
    });
    Ok(Some(Difference {
        entity,
        field: path,
        ..Difference::at(section, text(x, d.x), text(y, d.y))
    }))
}

fn pointer_difference(
    a: &[u8],
    va: u32,
    b: &[u8],
    vb: u32,
) -> Result<Option<(String, String)>, DecodeError> {
    fn pairs<T: PartialEq>(x: &[T], y: &[T]) -> Vec<u8> {
        (0..x.len().max(y.len()))
            .map(|i| u8::from(x.get(i) == y.get(i)))
            .collect()
    }
    fn show<T: std::fmt::Debug>(x: &[T], y: &[T], i: usize) -> (String, String) {
        let text = |v: &[T]| {
            v.get(i)
                .map_or_else(|| "absent".into(), |row| format!("{row:?}"))
        };
        (text(x), text(y))
    }
    let (_, x, p) = Pending::read(a, va)?;
    let (_, y, q) = Pending::read(b, vb)?;
    #[cfg(exact_game_two_contacts)]
    let slots = pairs(&p.slots, &q.slots);
    #[cfg(not(exact_game_two_contacts))]
    let slots = vec![];
    let pick =
        ffi::gc_tools_pointer(&pairs(&x, &y), &pairs(&p.primary, &q.primary), &slots).unwrap();
    let i = pick as u32 as usize;
    Ok(match pick >> 32 {
        0 => Some(show(&x, &y, i)),
        1 => Some(show(&p.primary, &q.primary, i)),
        #[cfg(exact_game_two_contacts)]
        2 => Some(show(&p.slots, &q.slots, i)),
        _ => None,
    })
}
