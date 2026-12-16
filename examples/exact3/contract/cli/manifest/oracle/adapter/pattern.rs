// The regex crate still compiles and executes the translated expressions.
fn cli_mf_compile(pattern: &str) -> Result<Pattern, regex::Error> {
    let mut scratch = vec![0; pattern.len().saturating_mul(2).min(u32::MAX as usize)];
    let mut ends = vec![0; pattern.len().saturating_add(1).min(u32::MAX as usize)];
    let mut dst = vec![0; pattern.len().max(64)];
    let count = loop {
        let n = manifest_k::expression::cli_manifest_expressions(
            pattern.as_bytes(),
            &mut scratch,
            &mut ends,
            &mut dst,
        )
        .unwrap();
        if n > 0 {
            break n as usize;
        }
        assert_eq!(n, -1);
        let size = dst.len().saturating_mul(2).min(u32::MAX as usize);
        assert!(size > dst.len());
        dst.resize(size, 0);
    };
    let mut start = 0;
    let mut compile = |end: u32| {
        let text = std::str::from_utf8(&dst[start..end as usize]).unwrap();
        start = end as usize;
        regex::Regex::new(text)
    };
    let forbidden = ends[..count - 1]
        .iter()
        .copied()
        .map(&mut compile)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Pattern {
        positive: compile(ends[count - 1])?,
        forbidden,
    })
}
