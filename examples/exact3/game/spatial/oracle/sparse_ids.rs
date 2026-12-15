// Only on the sparse adapter. The reference would require a dense
// allocation of at least 96 GiB for the largest public index.
#[test]
fn sparse_ids() {
    let mut sim = Sim::new::<Scattered>(
        Scatter {
            seed: 31,
            entities: 4,
            flat: false,
        },
        5,
        Identity::default(),
    )
    .unwrap();
    sim.edit(|w| {
        let mut graph = spatial::OverlapGrid::<Two>::default();
        let z = Vec3::ZERO;
        let b = Aabb { min: z, max: z };
        let mut ids = vec![u32::MAX, u32::MAX / 11, u32::MAX / 11 - 1, 0];
        ids.extend((1..42).map(|i| i * 256));
        for &index in &ids {
            graph.update(
                w,
                Entity {
                    index,
                    generation: !index,
                },
                b,
                z,
            );
        }
        ids.sort_unstable();
        let mut copy = graph.clone();
        for (i, &id) in ids.iter().enumerate() {
            let mut adjacent = graph.neighbors(id).to_vec();
            adjacent.sort_unstable();
            assert_eq!(
                adjacent,
                ids.iter().copied().filter(|&x| x != id).collect::<Vec<_>>()
            );
            copy.remove(id);
            assert!(copy.neighbors(id).is_empty());
            let mut visited = vec![];
            copy.query(w, b, |e| visited.push((e.index, e.generation)));
            assert_eq!(
                visited,
                ids[i + 1..].iter().map(|&x| (x, !x)).collect::<Vec<_>>()
            );
        }
        assert_eq!(graph.neighbors(0).len(), ids.len() - 1);
    });
}
