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
        // Start after the key event. Compare a whole discarded value,
        // including any trailing whitespace, against IgnoredAny.
        let mut doc = br#"{"x":"#.to_vec();
        doc.extend_from_slice(s);
        let mut st = [0; 135];
        assert_eq!(base_pull(&doc,&mut st).unwrap(),3);
        assert_eq!(base_pull(&doc,&mut st).unwrap(),5);
        let old=st;
        let end=base_skip_field(&doc,&mut st,&mut stack).unwrap();
        assert_eq!(end, if n<0 { n } else { n+5 }, "{s:?}");
        if end<0 { assert_eq!(old,st); }
        else { assert_eq!((st[0],st[1],st[2]),(end as u32,1,1)); }
        count += 1;
    });
    println!("{count} IgnoredAny and field-skip comparisons");
}
