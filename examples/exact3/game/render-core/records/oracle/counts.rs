use crate::rc_native as k;
struct Counts {
    index: k::GDTree,
    nodes: Vec<u64>,

    scan: bool,
}
impl Counts {
    fn new(values: Vec<(u32, u32)>) -> Self {
        let packed: Vec<_> = values
            .iter()
            .map(|&(i, n)| (u64::from(i) << 32) | u64::from(n))
            .collect();
        let mut nodes = vec![0; values.len() * 6];
        let t = k::rc_count_index(&packed, &mut nodes).unwrap();
        assert_eq!(t.code, 0);
        Self {
            index: t,
            nodes,

            scan: false,
        }
    }
}
