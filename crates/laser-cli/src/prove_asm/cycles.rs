//! @ref LLP 0049.012.008#revision — conservative shape check for
//! repeated words. This cannot establish addresses or trip counts.
use super::{Edge, cycle};

#[derive(Default)]
pub(super) struct Layout {
    pub offset: Option<usize>,
    pub component: Vec<usize>,
    pub inner: Vec<usize>,
    pub starts: Vec<usize>,
    pub cleanup: Vec<usize>,
    pub single: bool,
}

fn linear(edges: &[Edge], copies: &[usize], len: usize) -> Result<Vec<usize>, String> {
    let spans = copies.iter().map(|&i| i..i + len).collect::<Vec<_>>();
    straight(edges, &spans)
}

fn straight(edges: &[Edge], spans: &[std::ops::Range<usize>]) -> Result<Vec<usize>, String> {
    let first = spans[0].start;
    let past_last = spans.last().unwrap().end;
    let offsets = cycle(edges, first, past_last)?;
    let head = offsets[0] / 4;
    let latch = offsets[offsets.len() - 1] / 4;
    if offsets.len() != latch - head + 1 {
        return Err(
            "expected one straight-line cycle with a single entry and conditional back edge".into(),
        );
    }
    interval(edges, head, latch, spans)?;
    Ok(offsets)
}

// @ref LLP 0049.016.008#revision — share the single-entry rule.
// Only how we choose the endpoints differs for the local demand.
fn interval(
    edges: &[Edge],
    head: usize,
    latch: usize,
    spans: &[std::ops::Range<usize>],
) -> Result<(), String> {
    let past_last = spans.last().unwrap().end;
    // After entry no path can skip a requested packet. The backend
    // can still use several trip-count tests after the last copy.
    if !edges[head..latch]
        .iter()
        .enumerate()
        .all(|(i, e)| match *e {
            Edge::Next => true,
            Edge::Jump(to, true) => head + i >= past_last && (to < head || to > latch),
            _ => false,
        })
        || !matches!(edges[latch],Edge::Jump(to,true) if to==head)
        || edges
            .iter()
            .any(|e| matches!(e,Edge::Jump(to,_) if head < *to && *to <= latch))
        || spans.iter().any(|r| r.start < head || r.end > latch)
    {
        return Err(
            "expected one straight-line cycle with a single entry and conditional back edge".into(),
        );
    }
    Ok(())
}

fn immediate(
    edges: &[Edge],
    spans: &[std::ops::Range<usize>],
) -> Result<(Vec<usize>, Vec<usize>), String> {
    let first = spans[0].start;
    let end = spans.last().unwrap().end;
    let component = cycle(edges, first, end)?;
    // No retry at a convenient outer latch. The head-to-latch path
    // and the backedge make this whole interval part of the component.
    let (head, latch) = edges
        .iter()
        .enumerate()
        .skip(end)
        .find_map(|(i, e)| match *e {
            Edge::Jump(to, true) if to <= first => Some((to, i)),
            _ => None,
        })
        .ok_or("expected a conditional back edge enclosing all packets")?;
    interval(edges, head, latch, spans)?;
    Ok((component, (head..=latch).map(|i| 4 * i).collect()))
}

// @ref LLP 0049.016.004#revision — count over the entire symbol.
// No inferred source identity. Even a coincidental extra match refuses.
pub(super) fn packets(
    words: &[u32],
    patterns: &[&[u32]],
    edges: &[Edge],
    seen: &[bool],
    inner: bool,
) -> Result<Layout, String> {
    let min = if inner { 1 } else { 2 };
    if !(min..=32).contains(&patterns.len()) || patterns.iter().any(|p| p.is_empty()) {
        return Err(format!("expected {min}–32 nonempty loop packets"));
    }
    let mut spans = Vec::new();
    for (index, &p) in patterns.iter().enumerate() {
        if patterns[..index].contains(&p) {
            continue;
        }
        let expected = patterns.iter().filter(|&&other| other == p).count();
        let mut count = 0;
        for (i, hit) in words.windows(p.len()).enumerate() {
            if hit == p {
                count += 1;
                if count > expected {
                    return Err(format!(
                        "packet {} expected {expected} matches, extra at byte {}",
                        index + 1,
                        i * 4
                    ));
                }
                spans.push(i..i + p.len());
            }
        }
        if count != expected {
            return Err(format!(
                "packet {} expected {expected} matches, found {count}",
                index + 1
            ));
        }
    }
    spans.sort_by_key(|r| r.start);
    for (i, (r, p)) in spans.iter().zip(patterns).enumerate() {
        let reason = if i > 0 && spans[i - 1].end > r.start {
            "overlaps previous match"
        } else if &words[r.clone()] != *p {
            "wrong address order"
        } else if !seen[r.start] {
            "unreachable"
        } else {
            continue;
        };
        return Err(format!("packet {} at byte {} {reason}", i + 1, 4 * r.start));
    }
    let (component, inner) = if inner {
        immediate(edges, &spans)?
    } else {
        (straight(edges, &spans)?, Vec::new())
    };
    let starts = spans.iter().map(|r| 4 * r.start).collect::<Vec<_>>();
    Ok(Layout {
        offset: Some(starts[0]),
        component,
        inner,
        starts,
        ..Default::default()
    })
}

fn path(edges: &[Edge], origin: usize, dest: usize) -> bool {
    let mut pending = vec![origin];
    let mut seen = vec![false; edges.len()];
    while let Some(i) = pending.pop() {
        if i == dest {
            return true;
        }
        if i >= edges.len() || std::mem::replace(&mut seen[i], true) {
            continue;
        }
        if let Edge::Jump(to, _) = edges[i] {
            pending.push(to);
        }
        if matches!(edges[i], Edge::Jump(_, true) | Edge::Next) {
            pending.push(i + 1);
        }
    }
    false
}

pub(super) fn inspect(
    words: &[u32],
    pattern: &[u32],
    edges: &[Edge],
    seen: &[bool],
    width: usize,
) -> Result<Layout, String> {
    if !matches!(width, 1 | 2 | 4 | 8) || pattern.is_empty() {
        return Err("invalid schedule width or body".into());
    }
    // Match the whole symbol, including any unreachable duplicate.
    let n = pattern.len();
    let mut starts: Vec<_> = words
        .windows(n)
        .enumerate()
        .filter_map(|(i, w)| (w == pattern).then_some(i))
        .collect();
    let count = width + usize::from(width > 1);
    if starts.len() != count
        || starts.windows(2).any(|w| w[0] + n > w[1])
        || starts.iter().any(|&i| !seen[i])
    {
        return Err(format!(
            "need {count} reachable nonoverlapping copies for width {width}, found {}",
            starts.len()
        ));
    }
    if starts.iter().any(|&i| {
        i + n >= edges.len()
            || !edges[i..i + n].iter().all(|e| matches!(e, Edge::Next))
            || edges
                .iter()
                .any(|e| matches!(e,Edge::Jump(t,_) if i<*t && *t<i+n))
    }) {
        return Err("split or non-fallthrough scheduled packet".into());
    }
    // A single-entry linear cycle occupies a contiguous interval.
    // Code placement can put the cleanup on either side of it.
    let component = match linear(edges, &starts[..width], n) {
        Ok(c) => c,
        Err(_) if width > 1 => {
            starts.rotate_left(1);
            linear(edges, &starts[..width], n)?
        }
        Err(e) => return Err(e),
    };
    let mut single = false;
    let cleanup = if width == 1 {
        vec![]
    } else {
        let tail = starts[width];
        let exit = component.last().unwrap() / 4 + 1;
        if component.contains(&(4 * tail))
            || !path(edges, exit, tail)
            || path(edges, tail, starts[0])
        {
            return Err("expected a distinct cleanup after the main cycle".into());
        }
        if path(edges, tail + n, tail) {
            linear(edges, &[tail], n)?
        } else {
            // No back edge. Budget the complete linear tail including
            // its guard and return. Refuse ambiguous out-of-line paths.
            let error = "expected a returning cycle or one contiguous width-two tail";
            let end = exit
                + edges[exit..]
                    .iter()
                    .position(|e| matches!(e, Edge::Return))
                    .ok_or(error)?;
            if width != 2
                || tail < exit
                || tail + n > end
                || !edges[exit..end].iter().enumerate().all(|(i, e)| match *e {
                    Edge::Next => true,
                    Edge::Jump(to, true) => exit + i < to && to <= end,
                    _ => false,
                })
            {
                return Err(error.into());
            }
            single = true;
            (exit..=end).map(|i| 4 * i).collect()
        }
    };
    Ok(Layout {
        offset: Some(4 * starts[0]),
        component,
        inner: Vec::new(),
        starts: starts.into_iter().map(|i| i * 4).collect(),
        cleanup,
        single,
    })
}

#[cfg(test)]
mod tests {
    use super::super::placement;
    const A: u32 = 0x91000400;
    const R: u32 = 0xd65f03c0;
    fn cond(delta: i32) -> u32 {
        0x54000001 | (((delta as u32) & 0x7ffff) << 5)
    }
    #[test]
    fn distinguish_cleanup_loop_packet_and_reverse_placement() {
        let shape = |words: &[u32]| placement(words, Some(&[A]), true, Some(2)).unwrap();
        let both = shape(&[A, A, cond(-2), A, cond(-1), R]);
        assert!(!both.single);
        assert_eq!(both.cleanup, [12, 16]);
        let tail = shape(&[A, A, cond(2), cond(-3), cond(2), A, R]);
        assert!(tail.single);
        assert_eq!(tail.cleanup, [16, 20, 24]);
        let reversed = shape(&[0x14000004, A, cond(-1), R, A, A, cond(-2), 0x17fffffa]);
        assert_eq!(reversed.starts, [16, 20, 4]);
    }

    #[test]
    fn reject_extra_missing_split_or_unreachable_copies() {
        let bad = |w: &[u32]| assert!(placement(w, Some(&[A]), true, Some(2)).is_err());
        bad(&[A, cond(3), A, cond(-3), A, R]);
        let skip = [A, A, cond(4), A, A, cond(-5), A, cond(-1), R];
        assert!(placement(&skip, Some(&[A]), true, Some(4)).is_err());
        bad(&[A, A, cond(-2), R]);
        bad(&[A, A, cond(-2), R, A, R]);
        bad(&[A, A, cond(-2), A, A, R]);
        bad(&[A, A, A, cond(-3), R]);
        bad(&[cond(2), A, A, cond(-2), A, R]);
        bad(&[A, cond(2), A, cond(-3), A, R]);
        bad(&[A, A, cond(-2), A, cond(-3), R]);
        let b = 0x91000800;
        let split = [cond(2), A, b, cond(-2), R];
        assert!(placement(&split, Some(&[A, b]), true, Some(1)).is_err());
    }
}
