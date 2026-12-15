include!("pull_cases.rs");
fn main() {
    let mut count = 0;
    documents(|s| {
        let mut de = serde_json::Deserializer::from_slice(s).into_iter::<serde::de::IgnoredAny>();
        let want = serde_json::from_slice::<serde::de::IgnoredAny>(s).is_ok();
        let mut stack = vec![0; s.len()];
        let n = base_ignore(s, 0, &mut stack).unwrap();
        let got = n >= 0
            && s[n as usize..]
                .iter()
                .all(|c| matches!(c, 9 | 10 | 13 | 32));
        assert_eq!(got, want, "{s:?} {n}");
        if want {
            de.next().unwrap().unwrap();
            assert_eq!(de.byte_offset(), n as usize);
        }
        count += 1;
    });
    println!("{count} IgnoredAny comparisons");
}
