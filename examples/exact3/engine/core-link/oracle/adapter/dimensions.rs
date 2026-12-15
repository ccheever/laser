fn table_request(id: u32, value: Option<Dimension>) -> (u32, Option<Dimension>) {
    let mut lock = None;
    let mut result = None;
    let mut state = [0; 3];
    let mut item = [0; 5];
    let mut same = false;
    let key = value.as_ref().map(dimension_row).unwrap_or_default();
    let mut count = 0;
    loop {
        let request =
            crate::bridge::ffi::cl_table(value.is_some(), id, count, &key, &item, same, &mut state)
                .unwrap();
        let i = state[1] as usize;
        match request {
            0 => return (state[2], result),
            1 => {
                let guard = TABLE.lock().unwrap_or_else(|e| e.into_inner());
                count = crate::bridge::size(guard.len());
                lock = Some(guard)
            }
            2 => {
                let v = &lock.as_ref().unwrap()[i];
                item = dimension_row(v);
                same = matches!((value.as_ref(),v),(Some(Dimension::Compare(a)),Dimension::Compare(b)) if a==b);
            }
            3 => lock.as_mut().unwrap().push(value.as_ref().unwrap().clone()),
            4 => result = Some(lock.as_ref().unwrap()[i].clone()),
            5 => drop(lock.take()),
            _ => panic!("invalid dimension table state"),
        }
    }
}
pub(super) fn intern(dim: Dimension) -> u32 {
    table_request(0, Some(dim)).0
}
pub fn dimension(id: u32) -> Option<Dimension> {
    table_request(id, None).1
}

fn lower_viewport_unit(
    u: exact_kernel_style::style::ViewportUnit,
) -> exact_core_layout::math::ViewportAxis {
    use exact_core_layout::math::ViewportAxis as A;
    [A::Width, A::Height, A::Min, A::Max][crate::bridge::ffi::cl_axis(u as u32).unwrap() as usize]
}

pub fn lower_dimension(dim: &Dimension, ops: &mut Vec<MathOp>) -> Option<u16> {
    use exact_core_layout::math::MathOp as Op;
    let row = dimension_row(dim);
    let result =
        crate::bridge::ffi::cl_lower_dimension(&row, crate::bridge::size(ops.len())).unwrap();
    let op = match ((result >> 32) as u32, dim) {
        (u32::MAX, _) => return None,
        (0, _) => Op::Auto,
        (2, D::Points(n)) => Op::Points(*n),
        (3, D::Percent(n)) => Op::Percent(*n),
        (5, D::Calc(a, b)) => Op::Calc(*a, *b),
        (6, D::Env(e, n)) => Op::Env(*e as u8, *n),
        (7, D::Viewport(u, n)) => Op::Viewport(lower_viewport_unit(*u), *n),
        (17, D::Region(r, e, _)) => Op::Region(*r as u8, *e as u8),
        (18, D::Region(r, e, n)) => Op::RegionPlus(*r as u8, *e as u8, *n),
        (19, D::Segment(v, x, y, _)) => Op::Segment(*v as u8, *x, *y),
        (20, D::Segment(v, x, y, n)) => Op::SegmentPlus(*v as u8, *x, *y, *n),
        (28, D::Compare(c)) => {
            return match c.node() {
                Some(node) => lower_node(node, ops),
                None => lower_node(&c.owner_expression()?, ops),
            }
        }
        _ => panic!("invalid dimension tag"),
    };
    ops.push(op);
    Some(result as u16)
}
