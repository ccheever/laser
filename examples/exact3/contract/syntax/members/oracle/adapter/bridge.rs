use crate::{anatomy::Mark, projection::project, *};
use members_ffi as k;
use std::collections::VecDeque;

pub(crate) fn text(
    cap: usize,
    f: impl FnOnce(&mut [u8]) -> Result<u32, k::LaserError>,
) -> Option<String> {
    // The escape bound may exceed a loan even when the output fits.
    // Cap only this allocation estimate. Actual slice lengths stay checked.
    let cap = cap.min((u32::MAX - 1) as usize);
    let mut buf = vec![0; cap];
    let n = f(&mut buf).unwrap();
    if n == u32::MAX {
        return None;
    }
    assert!((n as usize) <= cap);
    buf.truncate(n as usize);
    Some(String::from_utf8(buf).unwrap())
}

pub(crate) fn word(f: impl FnOnce(&mut [u8]) -> Result<u32, k::LaserError>) -> &'static str {
    let value = text(64, f).unwrap();
    crate::static_words::WORDS
        .iter()
        .copied()
        .find(|s| *s == value)
        .unwrap()
}

pub(crate) fn lookup<'a, T: 'a>(
    name: &str,
    entries: impl Iterator<Item = (&'a str, &'a T)>,
    query: fn(&[u8], &[u8], &[u32]) -> Result<u32, k::LaserError>,
) -> Option<&'a T> {
    // Fall back to aligned scalar chunks before either packed loan fills.
    // Let K compare each pair of chunks, including unequal tails.
    let entries: Vec<_> = entries.collect();
    let page = crate::loans::PAGE;
    if name.len() > page
        || entries.len() > page
        || entries.iter().map(|(s, _)| s.len()).sum::<usize>() > page
    {
        for (mut value, item) in entries {
            let mut key = name;
            loop {
                let i = key.floor_char_boundary(page.min(key.len()));
                let j = value.floor_char_boundary(page.min(value.len()));
                let id = query(
                    &key.as_bytes()[..i],
                    &value.as_bytes()[..j],
                    &[0, j as u32, 0],
                )
                .unwrap();
                if id == u32::MAX {
                    break;
                }
                assert_eq!(id, 0);
                key = &key[i..];
                value = &value[j..];
                if key.is_empty() && value.is_empty() {
                    return Some(item);
                }
            }
        }
        return None;
    }
    let mut data = vec![];
    let mut pairs = vec![];
    let mut values = vec![];
    for (s, v) in entries {
        let start = data.len();
        data.extend(s.as_bytes());
        pairs.extend([
            u32::try_from(start).unwrap(),
            u32::try_from(data.len()).unwrap(),
            u32::try_from(values.len()).unwrap(),
        ]);
        values.push(v);
    }
    let id = query(name.as_bytes(), &data, &pairs).unwrap();
    values.get(id as usize).copied()
}

pub(crate) fn marks(view: &mut [Node]) -> Vec<Mark> {
    let v = project(view);
    let mut stack = vec![0; v.spans.len()];
    let mut keep = vec![0; v.original.len()];
    let size = u32::try_from(v.original.len())
        .unwrap()
        .checked_mul(4)
        .unwrap();
    let mut output = vec![0; size as usize];
    let count = k::cs_take_marks(
        view.len().try_into().unwrap(),
        &v.nodes,
        &v.attrs,
        &v.text,
        &mut stack,
        &mut keep,
        &mut output,
    )
    .unwrap();
    let marks = output[..4 * count as usize]
        .chunks_exact(4)
        .map(|m| {
            let part = match m[0] {
                u32::MAX => String::new(),
                id => match &v.original[id as usize].value {
                    Expr::Str(s, _) => s.clone(),
                    _ => unreachable!(),
                },
            };
            Mark {
                part,
                span: v.original[m[1] as usize].span,
                node: v.spans[m[2] as usize],
                own: m[3] != 0,
            }
        })
        .collect();
    drop(v);
    let mut mask = keep.into_iter();
    let mut q: VecDeque<_> = view.iter_mut().collect();
    while let Some(n) = q.pop_front() {
        if let Node::Element { attrs, .. } = n {
            attrs.retain(|_| mask.next().unwrap() != 0);
        }
        for list in n.child_lists_mut() {
            q.extend(list);
        }
    }
    assert!(mask.next().is_none());
    marks
}

pub(crate) fn names(c: &Component) -> impl Iterator<Item = (&str, bool, Span)> {
    let mut refs = Vec::new();
    let mut ends = Vec::new();
    macro_rules! fields {
        ($($field:ident),*)=>{$(
            refs.extend(c.$field.iter().map(|v|(v.name.as_str(),v.span)));
            ends.push(u32::try_from(refs.len()).unwrap());
        )*};
    }
    fields!(
        props, injects, provides, states, persist, derives, resources, mutations, actions, tasks,
        sequences
    );
    let ids = (0..u32::try_from(refs.len()).unwrap()).collect::<Vec<_>>();
    let size = u32::try_from(refs.len()).unwrap().checked_mul(2).unwrap();
    let mut dst = vec![0; size as usize];
    let count = k::cs_members_declared(&ends, &ids, &mut dst).unwrap();
    (0..count as usize).map(move |i| {
        let (name, span) = refs[dst[2 * i] as usize];
        (name, dst[2 * i + 1] != 0, span)
    })
}

fn ranges(c: &Component) -> [u32; 16] {
    let mut res = [0; 16];
    let mut n = 0u32;
    for (i, len) in [
        c.states.len(),
        c.persist.len(),
        c.derives.len(),
        c.resources.len(),
        c.mutations.len(),
        c.actions.len(),
        c.tasks.len(),
        c.sequences.len(),
    ]
    .into_iter()
    .enumerate()
    {
        res[i * 2] = n;
        n = n.checked_add(u32::try_from(len).unwrap()).unwrap();
        res[i * 2 + 1] = n;
    }
    res
}

pub(crate) fn after(c: &Component) -> members::Splice {
    let mut a = [0; 8];
    assert!(k::cs_splice_after(&ranges(c), &mut a).unwrap());
    let [
        states,
        persist,
        derives,
        resources,
        mutations,
        actions,
        tasks,
        sequences,
    ] = a.map(|x| x as usize);
    members::Splice {
        states,
        persist,
        derives,
        resources,
        mutations,
        actions,
        tasks,
        sequences,
    }
}

pub(crate) fn splice(host: &mut Component, at: members::Splice, block: Component) {
    let h = ranges(host);
    let b = ranges(&block);
    let cuts = [
        at.states,
        at.persist,
        at.derives,
        at.resources,
        at.mutations,
        at.actions,
        at.tasks,
        at.sequences,
    ]
    .map(|n| u32::try_from(n).unwrap_or(u32::MAX));
    let he = h.iter().skip(1).step_by(2).copied().collect::<Vec<_>>();
    let be = b.iter().skip(1).step_by(2).copied().collect::<Vec<_>>();
    let total = h[15].checked_add(b[15]).unwrap();
    let ids = (0..h[15]).collect::<Vec<_>>();
    let insert = (h[15]..total).collect::<Vec<_>>();
    let mut dst = vec![0; ids.len() + insert.len()];
    // Vec::splice publishes each list before attempting the next cut.
    // K writes an end only after completing that list. Preserve this prefix
    // for callers that catch a later out-of-range panic.
    let mut ends = [u32::MAX; 8];
    let valid = k::cs_splice(&ids, &he, &cuts, &insert, &be, &mut dst, &mut ends).unwrap();
    fn unpack<T>(old: &mut Vec<T>, new: Vec<T>, order: &[u32], left: u32, right: u32, bound: u32) {
        let mut host = std::mem::take(old)
            .into_iter()
            .map(Some)
            .collect::<Vec<_>>();
        let mut block = new.into_iter().map(Some).collect::<Vec<_>>();
        *old = order
            .iter()
            .map(|&id| {
                if id < bound {
                    host[(id - left) as usize].take().unwrap()
                } else {
                    block[(id - right) as usize].take().unwrap()
                }
            })
            .collect();
    }
    macro_rules! unpack_lists {
        ($($i:literal => $name:ident),*)=>{$(
            assert!(valid || ends[$i] != u32::MAX, "invalid splice cut");
            unpack(&mut host.$name,block.$name,&dst[(h[2*$i]+b[2*$i]) as usize..ends[$i] as usize],h[2*$i],h[15]+b[2*$i],h[15]);
        )*};
    }
    unpack_lists!(0=>states,1=>persist,2=>derives,3=>resources,4=>mutations,5=>actions,6=>tasks,7=>sequences);
    assert!(valid, "invalid splice cut");
}
