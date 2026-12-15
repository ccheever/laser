use mesh_bridge as k;
fn main() {
    let mut count = 0;
    for (i, line) in include_str!("tables.txt").lines().enumerate() {
        let mut tokens = line.split_whitespace();
        let label = tokens.next().unwrap();
        let [n, t, status]: [u32; 3] =
            std::array::from_fn(|_| tokens.next().unwrap().parse().unwrap());
        let mut words = tokens.map(|s| u32::from_str_radix(s, 16).unwrap());
        let mut src = vec![n, t];
        src.extend(words.by_ref().take(3 * (n + t) as usize));
        let mut store = vec![0xdeadbeef; k::p3_mesh_words(n, t).unwrap() as usize];
        let mut tmp = vec![0xdeadbeef; k::p3_mesh_scratch(t).unwrap() as usize];
        let got = k::p3_mesh_seal(&src, &mut store, &mut tmp).unwrap();
        assert_eq!(status, got, "{label} {i}");
        if status == 0 {
            let mut ids = vec![u32::MAX; t as usize];
            assert_eq!(k::p3_mesh_clusters(&store, &mut ids).unwrap(), 0);
            assert!(store.into_iter().chain(ids).eq(words), "{label} {i}");
        }
        count += 1;
    }
    println!("{count}");
}
