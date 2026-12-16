include!(env!("BINDINGS"));

fn main() {
    for (n,descending) in [(20_000,false),(20_000,true),(60_000,true),(200_000,false),(1_000_000,false),(1_000_000,true)] {
        let mut wire=Vec::new();
        let mut expected=String::from("Unaccounted plan items: ");
        for i in 0..n {
            let id=if descending {n-1-i} else {i};
            let key=format!("{id:08}");
            wire.push(0);
            wire.extend_from_slice(&(key.len() as u32).to_le_bytes());
            wire.extend_from_slice(&0u32.to_le_bytes());
            wire.extend_from_slice(key.as_bytes());
            if i!=0 { expected.push_str(", "); }
            expected.push_str(&format!("{i:08}"));
        }
        let mut dst=vec![0;expected.len()];
        let start=std::time::Instant::now();
        let used=web_census_finish(&wire,false,false,&mut [],&mut dst).unwrap();
        let elapsed=start.elapsed().as_nanos();
        assert_eq!(used,expected.len() as i64);
        assert_eq!(dst,expected.as_bytes());
        let mut ids=vec![0;n];
        let count=web_census_entries(&wire,0,&mut ids).unwrap();
        assert_eq!(count,n as i64);
        for (i,id) in ids.into_iter().enumerate() {
            assert_eq!(id as usize,if descending {n-1-i} else {i});
        }
        println!("{n} {descending} {used} {elapsed}");
    }
}
