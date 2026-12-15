pub fn place(items: &[Item], layer: u32, groups: usize, seeds: Seeds)
    -> (Vec<(u32, [u32; 2])>, Vec<[u32; 2]>) {
    let n=items.len();
    let rows: Vec<_> = items.iter().flat_map(|it| [it.group as u64,it.class as u64,
        u64::from(it.size[0]),u64::from(it.size[1]),it.handle]).collect();
    let mut places=vec![0;n*3];
    let mut used=vec![[0;2];groups];
    assert!(ab_bridge::ab_place(&rows,layer,seeds.has(Seed::GroupsShareLayers),
        &mut vec![0;n],&mut vec![0;n],&mut places,used.as_flattened_mut()).unwrap());
    (places.chunks_exact(3).map(|p|(p[0],[p[1],p[2]])).collect(),used)
}
