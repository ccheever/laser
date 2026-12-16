pub fn restored_token_value(design: &str, name: &str) -> Option<String> {
    fn grow<T: Default + Clone>(loan: &mut Vec<T>) {
        assert!(loan.len() < u32::MAX as usize);
        loan.resize(
            loan.len().saturating_mul(2).min(u32::MAX as usize),
            T::default(),
        );
    }
    let mut lines = vec![0; 96];
    let mut words = vec![0; 128];
    let mut tmp = vec![0; 128];
    let mut heads = vec![0; 33];
    let mut rows = vec![0; 128];
    let mut tape = vec![0; 512];
    let mut roles = vec![0; 4096];
    let mut error = vec![0; 256];
    loop {
        let reply = k::ses_edit_restore(
            design.as_bytes(),
            name.as_bytes(),
            &mut lines,
            &mut words,
            &mut heads,
            &mut rows,
            &mut tmp,
            &mut tape,
            &mut roles,
            &mut error,
        )
        .unwrap();
        match reply {
            0 => return None,
            1 => {
                grow(&mut lines);
                grow(&mut words);
                grow(&mut tmp);
            }
            2 => grow(&mut tape),
            3 => grow(&mut roles),
            4 => {
                grow(&mut heads);
                grow(&mut rows);
            }
            5 => grow(&mut error),
            _ => {
                let at = (reply >> 32) as usize;
                return Some(
                    std::str::from_utf8(&tape[at..at + (reply as u32 as usize)])
                        .unwrap()
                        .to_owned(),
                );
            }
        }
    }
}
