//! @ref LLP 0049.012.008#revision — conservative shape check for
//! repeated words. This cannot establish addresses or trip counts.
use super::{Edge, cycle};

#[derive(Default)]
pub(super) struct Layout {
    pub offset: Option<usize>,
    pub component: Vec<usize>,
    pub starts: Vec<usize>,
    pub cleanup: Vec<usize>,
    pub single: bool,
}

fn linear(edges: &[Edge], copies: &[usize], len: usize) -> Result<Vec<usize>, String> {
    let first = copies[0];
    let offsets = cycle(edges, first, first + len)?;
    let head = offsets[0] / 4;
    let latch = offsets[offsets.len() - 1] / 4;
    // After entry no path can skip a requested packet. The backend
    // can still use several trip-count tests after the last copy.
    let past_last = copies.last().unwrap() + len;
    if offsets.len() != latch - head + 1
        || !edges[head..latch]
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
        || copies.iter().any(|&i| i < head || i + len > latch)
    {
        return Err(
            "expected one straight-line cycle with a single entry and conditional back edge".into(),
        );
    }
    Ok(offsets)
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
