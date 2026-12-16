fn expectation_refusal(file: &str, text: &str, bytes: Range<usize>) -> Refusal {
    let mut dst = vec![0; 128];
    let mut position = [0; 4];
    loop {
        let n = k::ses_edit_expectation(
            file.as_bytes(),
            text.as_bytes(),
            bytes.start.try_into().unwrap(),
            bytes.end.try_into().unwrap(),
            &mut position,
            &mut dst,
        )
        .unwrap();
        if n == -1 {
            assert!(dst.len() < u32::MAX as usize);
            dst.resize(dst.len().saturating_mul(2).min(u32::MAX as usize), 0);
            continue;
        }
        dst.truncate(n.try_into().unwrap());
        return Refusal::Expectation(
            String::from_utf8(dst).unwrap(),
            exact_diag::Range {
                file: file.to_owned(),
                start: position[0] as usize,
                end: position[1] as usize,
                line: position[2] as usize,
                column: position[3] as usize,
            },
        );
    }
}
