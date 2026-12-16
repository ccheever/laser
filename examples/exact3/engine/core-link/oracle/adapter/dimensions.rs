// The OS mutex protects a K-managed backing loan. Only comparisons own
// kernel trees that cannot be reconstructed from scalar words.
static TABLE: LazyLock<Mutex<(Vec<u32>, Vec<D>)>> =
    LazyLock::new(|| Mutex::new((vec![0; 2], Vec::new())));

fn unpack_dimension(row: [u32; 5], owners: &[D]) -> D {
    use exact_kernel_style::style::{Edge, IntrinsicSize as I, Region, SegmentVar, ViewportUnit};
    let [tag, a, b, c, d] = row;
    match tag {
        0 => D::Auto,
        1 => D::Intrinsic([I::MinContent, I::MaxContent, I::FitContent][a as usize]),
        2 => D::Points(f32::from_bits(a)),
        3 => D::Percent(f32::from_bits(a)),
        4 => D::Calc(f32::from_bits(a), f32::from_bits(b)),
        5 => D::Env(Edge::ALL[a as usize], f32::from_bits(b)),
        6 => D::Region(
            Region::ALL[a as usize],
            Edge::ALL[b as usize],
            f32::from_bits(c),
        ),
        7 => D::Segment(
            SegmentVar::ALL[a as usize],
            b as u8,
            c as u8,
            f32::from_bits(d),
        ),
        8 => D::Viewport(ViewportUnit::ALL[a as usize], f32::from_bits(b)),
        9 => owners[a as usize].clone(),
        _ => unreachable!(),
    }
}
fn table_request(id: u32, value: Option<D>) -> (u32, Option<D>) {
    let mut lock: Option<std::sync::MutexGuard<'_, (Vec<u32>, Vec<D>)>> = None;
    let mut result = None;
    let mut state = [0; 3];
    let mut row = [0; 5];
    let mut same = false;
    let key = value.as_ref().map(dimension_row).unwrap_or_default();
    loop {
        let storage = lock.as_mut().map(|g| g.0.as_mut_slice()).unwrap_or(&mut []);
        let req = crate::bridge::ffi::cl_dimension_store(
            value.is_some(),
            id,
            &key,
            same,
            storage,
            &mut state,
            &mut row,
        )
        .unwrap();
        match req {
            0 => return (state[2], result),
            1 => lock = Some(TABLE.lock().unwrap_or_else(|e| e.into_inner())),
            2 => same = value.as_ref() == Some(&lock.as_ref().unwrap().1[row[1] as usize]),
            3 => lock
                .as_mut()
                .unwrap()
                .1
                .push(value.as_ref().unwrap().clone()),
            4 => result = Some(unpack_dimension(row, &lock.as_ref().unwrap().1)),
            5 => drop(lock.take()),
            6 => {
                let loan = &mut lock.as_mut().unwrap().0;
                loan.resize(row[0] as usize, 0);
            }
            _ => panic!("invalid dimension store"),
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
