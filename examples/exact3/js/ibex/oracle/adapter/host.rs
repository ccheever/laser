fn record_console() {
    let Some(left) = self.console_left else {
        return;
    };
    let next = crate::k::ibx_console(left as u64, level.len() as u64, msg.len() as u64).unwrap();
    if next == u64::MAX {
        self.console_overflow();
        return;
    }
    self.console_left = Some(next as usize);
    let mut line = vec![0; level.len() + msg.len() + 3];
    let n = crate::k::ibx_line(level.as_bytes(), msg.as_bytes(), &mut line).unwrap();
    assert_eq!(n as usize, line.len());
    self.console_lines.push(String::from_utf8(line).unwrap());
}
fn fill() {
    loop {
        let offset = self.os.as_ref().map_or(0, |o| {
            u32::try_from(o.offset).expect("bounded entropy offset")
        });
        match crate::k::ibx_draw(
            out.len() as u64,
            self.agent.is_some(),
            self.os.is_some(),
            offset,
        )
        .unwrap()
        {
            0 => return Ok(()),
            1 => {
                assert!(crate::k::ibx_fill(self.agent.as_mut().unwrap(), out).unwrap());
                return Ok(());
            }
            2 => self.os = Some(BufferedEntropy::open().map_err(|e| e.to_string())?),
            3 | 4 => {
                return self
                    .os
                    .as_mut()
                    .unwrap()
                    .fill(out)
                    .map_err(|e| e.to_string());
            }
            5 => {
                return Err(format!(
                    "getRandomValues exceeds {} bytes",
                    crypto::MAX_RANDOM_BYTES
                ));
            }
            _ => unreachable!(),
        }
    }
}
fn build_prelude_callbacks() {
    debug_assert_eq!(slots.len(), PRELUDE_CAP_COUNT);
    slots
        .iter()
        .enumerate()
        .map(|(i, slot)| (*slot, ibx_prelude_cb(&state, i)))
        .collect()
}
