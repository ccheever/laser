pub(crate) fn search(a: &mut dyn Probe, b: &mut dyn Probe) -> Result<Option<Divergence>, Error> {
    use grbindings::ffi::{gr_search, gr_search_answer, gr_search_at};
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
                let at = Tick(gr_search_at(&q).unwrap());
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
                        grbindings::ffi::gr_frames_equal(
                            l.tag() as u32,
                            r.tag() as u32,
                            &l.bytes(),
                            &r.bytes(),
                        )
                        .unwrap()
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
        q = gr_search_answer(
            &q,
            left,
            right,
            a.ticks_stepped(),
            b.ticks_stepped(),
            stepped,
            a.ticks_folded(),
            b.ticks_folded(),
            folded,
        )
        .unwrap();
    }
}

pub(crate) fn changed_frames(
    left: Vec<Frame>,
    right: Vec<Frame>,
    mut same: impl FnMut(&Frame, &Frame) -> bool,
) -> (Vec<Frame>, Vec<Frame>) {
    use grbindings::ffi::{gr_frames_begin, gr_frames_next};
    let xs: Vec<_> = left.iter().map(Frame::ordinal).collect();
    let ys: Vec<_> = right.iter().map(Frame::ordinal).collect();
    let mut order = vec![0; ys.len() * 2];
    let mut scratch = vec![0; order.len()];
    let mut q = gr_frames_begin(&ys, &mut order, &mut scratch).unwrap();
    assert_eq!(q.request, 0);
    let (mut l, mut r) = (vec![], vec![]);
    let mut answer = false;
    loop {
        let x = q.left as usize;
        q = gr_frames_next(q, &xs, &order, answer).unwrap();
        let y = q.index as usize;
        if q.request == 0 {
            return (l, r);
        }
        if q.request == 16 {
            answer = same(&left[x], &right[y]);
        }
        if q.request & 4 != 0 {
            l.push(left[x].clone());
        }
        if q.request & 8 != 0 {
            r.push(right[y].clone());
        }
    }
}
