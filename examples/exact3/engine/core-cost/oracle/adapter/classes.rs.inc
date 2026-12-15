impl Identities {
    fn see(&mut self, t: &Tables) -> Vec<u32> {
        let n = t.items.len();
        let mut items = Vec::with_capacity(n * 3);
        let mut children = vec![];
        for item in &t.items {
            items.extend([
                item.node.node,
                children.len() as u32,
                item.children.len() as u32,
            ]);
            children.extend_from_slice(&item.children);
        }
        let mut history = vec![0; self.0.len() + n];
        for (&raw, &ordinal) in &self.0 {
            history[ordinal as usize - 1] = raw;
        }
        let mut order = vec![0; n];
        let mut map = vec![0; 4 * history.len()];
        let result = crate::k::cc_preorder(
            &t.roots,
            &items,
            &children,
            self.0.len() as u32,
            &mut history,
            &mut map,
            &mut vec![0; 4 * n],
            &mut vec![0; n],
            &mut order,
        )
        .unwrap();
        assert_ne!(result, u64::MAX, "invalid frame");
        for (i, &id) in history[..(result >> 32) as usize].iter().enumerate() {
            self.0.insert(id, i as u32 + 1);
        }
        order.truncate(result as u32 as usize);
        self.1 = map;
        order
    }
}
fn pack(lines: &[String]) -> (Vec<u8>, Vec<u32>) {
    let mut bytes = vec![];
    let mut offsets = vec![0];
    for line in lines {
        bytes.extend_from_slice(line.as_bytes());
        offsets.push(bytes.len().try_into().unwrap());
    }
    (bytes, offsets)
}
pub(crate) fn sort(lines: &mut Vec<String>) {
    let (b, o) = pack(lines);
    let mut order = vec![0; lines.len()];
    assert!(crate::k::cc_sort(&b, &o, &mut order, &mut vec![0; lines.len()]).unwrap());
    *lines = order
        .into_iter()
        .map(|i| std::mem::take(&mut lines[i as usize]))
        .collect();
}
pub(crate) fn difference(a: &[String], b: &[String]) -> Option<usize> {
    let (x, l) = pack(a);
    let (y, r) = pack(b);
    let i = crate::k::cc_difference(&x, &l, &y, &r).unwrap();
    (i != u32::MAX).then_some(i as usize)
}
fn origins(t:&Tables)->Vec<f32>{
    let n=t.items.len();
    let mut items=Vec::with_capacity(n*3);
    let mut xy=Vec::with_capacity(n*2);
    let mut children=vec![];
    for item in &t.items {
        items.extend([item.node.node,u32::try_from(children.len()).unwrap(),item.children.len().try_into().unwrap()]);
        children.extend_from_slice(&item.children);
        xy.extend([item.node.x,item.node.y]);
    }
    let mut dst=vec![0.;n*2];
    assert!(crate::k::cc_origins(&t.roots,&items,&children,&xy,&mut vec![0;4*n],&mut vec![0;n],&mut dst).unwrap());
    dst
}
