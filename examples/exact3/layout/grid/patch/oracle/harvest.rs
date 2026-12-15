pub(super) fn emit(op: i64, a: &[i64], b: &[i64]) {
    use std::fmt::Write;
    let mut line = format!("{}\t", op);
    for x in [op, a.len() as i64, b.len() as i64]
        .iter()
        .chain(a)
        .chain(b)
    {
        for byte in x.to_le_bytes() {
            write!(line, "{byte:02x}").unwrap();
        }
    }
    println!("{line}");
}
fn place_items(
    tree: &dyn LayoutTree,
    kids: &[NodeKey],
    ncols: usize,
    dense: bool,
    dirty: &[usize],
) -> Option<(Vec<ItemCell>, usize, [Option<usize>; MAX_SIMPLE_COLS])> {
    let a = patch_input(tree, kids, ncols, dense, dirty, Vec::new());
    let result = stock_place_items(tree, kids, ncols, dense, dirty);
    let mut b = vec![result.is_some() as i64];
    if let Some((cells, last, samples)) = &result {
        b.push(*last as i64);
        b.extend(
            samples
                .iter()
                .map(|sample| sample.map_or(0, |i| i as i64 + 1)),
        );
        for c in cells {
            b.extend([
                c.row_start as i64,
                c.row_end as i64,
                c.col_start as i64,
                c.col_end as i64,
            ]);
        }
    }
    emit(1, &a, &b);
    result
}

pub(crate) fn extra() {
    use GridLine::*;
    super::patch_env::extra();
    let mut seed = 927u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    };
    for case in 0..96 {
        let mut tree = SimpleTree::default();
        let root = tree.insert(None, BoxStyle::default());
        let mut kids = Vec::new();
        let mut dirty = Vec::new();
        let ncols = match case {
            0..=2 => 32,
            3..=4 => 1,
            _ => 2 + next() % 7,
        };
        let count = match case {
            0 => 0,
            1..=4 => 32 + case % 2,
            _ => 3 + next() % 10,
        };
        let dense = case <= 4 || case % 2 == 1;
        for i in 0..count {
            let mut s = BoxStyle {
                display: Display::Block,
                ..Default::default()
            };
            let p = &mut s.grid_item.placement;
            let width = next() % ncols + 1;
            p[0] = if case < 5 {
                [Auto, Span(ncols)]
            } else if i % 3 == 0 {
                [Span(width), Auto]
            } else {
                [Auto, Span(width)]
            };
            if dense {
                p[1] = [Auto, Span(if case < 5 { 8 } else { 1 + next() % 8 })];
            } else if i % 2 == 0 {
                p[0] = [Line((next() % ncols) as i32 + 1), Auto];
            }
            if i == 1 {
                match case {
                    5 => p[1] = [Span(9), Auto],
                    6 => s.order = -1,
                    7 => s.display = Display::None,
                    8 => p[0] = [Line(-1), Auto],
                    9 => p[0] = [Auto, Span(0)],
                    10 => p[1] = [Line(1), Auto],
                    11 => p[0] = [Span(1), Span(1)],
                    13 => p[0] = [Span(ncols + 1), Auto],
                    15 => p[1] = [Span(1), Auto],
                    17 => p[0] = [Line(1), Auto],
                    19 => p[1] = [Auto, Span(0)],
                    21 => p[0] = [Auto, Auto],
                    _ => {}
                }
            }
            kids.push(tree.insert(Some(root), s));
            if next() & 4 == 0 {
                dirty.push(i as usize);
            }
        }
        let _ = place_items(&tree, &kids, ncols as usize, dense, &dirty);
    }
}
