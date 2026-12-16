pub fn compare_table(corpus: Corpus) -> usize {
    let table = crate::adapter::declarations(corpus);
    let expected = declarations(corpus);
    assert_eq!(expected.len(), table.ends.len());
    let mut start = 0;
    for ((name, value), (&end, row)) in expected
        .iter()
        .zip(table.ends.iter().zip(table.values.chunks_exact(6)))
    {
        assert_eq!(name.as_bytes(), &table.keys[start..end as usize]);
        let mut x = vec![];
        let p = crate::adapter::pack(value, &mut x);
        assert_eq!(&p[..4], &row[..4], "{name}");
        assert_eq!(
            &x,
            &table.extra[row[4] as usize..][..row[5] as usize],
            "{name}"
        );
        start = end as usize;
    }
    expected.len()
}
