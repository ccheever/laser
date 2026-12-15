pub(crate) fn search(a: &mut dyn Probe, b: &mut dyn Probe) -> Result<Option<Divergence>, Error> {
    use grbindings::ffi::{gr_answer, gr_search};
    let (start, end) = a.range();
    let (x, y) = b.range();
    let (every, v) = a.cadence();
    let other = b.cadence();
    #[cfg(test)]
    let other = if a.ignore_cadence() {
        (every, v)
    } else {
        other
    };
    let mut q = gr_search(start.0, end.0, every, v, x.0, y.0, other.0, other.1).unwrap();
    match q.request {
        988 => return Err(refusal::search_range()),
        989 => return Err(refusal::search_interval()),
        990 => return Err(refusal::search_version()),
        _ => {}
    }
    let folded = a.ticks_folded() + b.ticks_folded();
    let stepped = a.ticks_stepped() + b.ticks_stepped();
    let mut difference = None;
    loop {
        let t = Tick(q.tick);
        let (left, right) = match q.request {
            0 => return Ok(None),
            1 | 6 => {
                let at = Tick(t.0 + u64::from(q.request == 6));
                difference = first_difference(&a.save(at)?, &b.save(at)?)
                    .map_err(|e| refusal::load(cause::load(e)))?;
                #[cfg(test)]
                if q.request == 1 && a.skip_start() {
                    difference = None;
                }
                let kind = match &difference {
                    None => 0,
                    Some(d) if d.section == Section::Input => 1,
                    _ => 2,
                };
                (kind, 0)
            }
            2..=4 => (a.chain(t)?, b.chain(t)?),
            5 => (a.fold(t, q.left)?, b.fold(t, q.right)?),
            7 => {
                let frames = (q.frames != 0).then(|| {
                    let pair = (a.frames(t), b.frames(t));
                    #[cfg(test)]
                    if a.all_frames() {
                        return pair;
                    }
                    changed_frames(pair.0, pair.1, |l, r| {
                        l.tag() == r.tag() && l.bytes() == r.bytes()
                    })
                });
                return Ok(Some(Divergence {
                    tick: t,
                    difference,
                    frames,
                    chain_comparisons: q.comparisons,
                    ticks_stepped: q.steps,
                    ticks_folded: q.folds,
                }));
            }
            _ => unreachable!(),
        };
        q = gr_answer(
            &q,
            left,
            right,
            a.ticks_stepped() + b.ticks_stepped() - stepped,
            a.ticks_folded() + b.ticks_folded() - folded,
        )
        .unwrap();
    }
}

pub(crate) fn changed_frames(
    left: Vec<Frame>,
    right: Vec<Frame>,
    mut same: impl FnMut(&Frame, &Frame) -> bool,
) -> (Vec<Frame>, Vec<Frame>) {
    use grbindings::ffi::{gd_sort, gr_merge_frames};
    let mut order: Vec<_> = right
        .iter()
        .enumerate()
        .flat_map(|(i, f)| [f.ordinal(), i as u64])
        .collect();
    let mut scratch = vec![0; order.len()];
    assert!(gd_sort(&mut order, &mut scratch, false).unwrap());
    let mut right: Vec<_> = right.into_iter().map(Some).collect();
    let mut b = order
        .chunks_exact(2)
        .map(|p| right[p[1] as usize].take().unwrap())
        .peekable();
    let mut a = left.into_iter().peekable();
    let (mut l, mut r) = (vec![], vec![]);
    loop {
        let x = a.peek().map(Frame::ordinal);
        let y = b.peek().map(Frame::ordinal);
        let equal = x.is_some() && x == y && same(a.peek().unwrap(), b.peek().unwrap());
        let mask = gr_merge_frames(
            x.is_some(),
            y.is_some(),
            x.unwrap_or_default(),
            y.unwrap_or_default(),
            equal,
        )
        .unwrap();
        if mask == 0 {
            return (l, r);
        }
        if mask & 1 != 0 {
            let f = a.next().unwrap();
            if mask & 4 != 0 {
                l.push(f);
            }
        }
        if mask & 2 != 0 {
            let f = b.next().unwrap();
            if mask & 8 != 0 {
                r.push(f);
            }
        }
    }
}
