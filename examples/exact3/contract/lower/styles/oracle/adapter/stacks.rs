pub(super) fn theme_stacks(&mut self) -> Vec<String> {
    let (data, values) = stack_stream(&self.theme);
    let mut state = vec![0; 9 + 3 * values];
    let mut dst = vec![0; data.len() + 6];
    let mut reply = 0;
    let mut pending = None;
    let mut output = vec![];
    loop {
        let op = cl_ffi::cl_styles_theme_stacks(&data, reply, &mut state, &mut dst).unwrap();
        crate::tags::record("theme_stacks");
        reply = match op {
            0 => return output,
            1 => {
                let name =
                    std::str::from_utf8(&data[state[6] as usize..state[7] as usize]).unwrap();
                let mut stack = Expr::Str(name.into(), self.theme[state[1] as usize].span);
                match self.replace_family(&mut stack) {
                    Err(e) => {
                        pending = Some(e);
                        2
                    }
                    Ok(()) => match stack {
                        Expr::Number(n, _) => 65536 + u32::from(n as u16),
                        _ => 1,
                    },
                }
            }
            2 => {
                self.push(pending.take().unwrap());
                3
            }
            3 => {
                output.push(
                    std::str::from_utf8(&dst[..state[5] as usize])
                        .unwrap()
                        .into(),
                );
                4
            }
            _ => panic!("invalid stack protocol"),
        };
    }
}
