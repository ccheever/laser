// Unit::missing_requirements on the published output table
// (shared/process_output.lsrk). Rust still runs each requirement and
// stops at the first error; the host projects each command and Output as
// it was run. K decides which runs failed, cuts each failure text from the
// trimmed log and writes the message the host returns.
#[derive(Default)]
struct LoRequirementRuns {
    commands: Vec<u64>,
    text: Vec<u8>,
    rows: Vec<u64>,
    logs: Vec<u64>,
    bytes: Vec<u8>,
}

impl LoRequirementRuns {
    fn push(&mut self, command: &str, output: &Output) {
        let span = |at: usize, count: usize| (at as u64) << 32 | count as u64;
        assert!(
            self.text.len() + command.len() <= u32::MAX as usize && self.bytes.len() + output.log.len() <= u32::MAX as usize,
            "requirement runs past 4 GiB"
        );
        self.commands.push(span(self.text.len(), command.len()));
        self.text.extend_from_slice(command.as_bytes());
        // Rust exit codes are 0 to 255 on Unix; all ones is K's "no code".
        let code = output.code.map_or(u32::MAX, |code| {
            assert_ne!(code, -1, "exit code -1 has no output row");
            code as u32
        });
        self.rows.extend([
            output.success as u64,
            output.timed_out as u64,
            code as u64,
            self.logs.len() as u64,
            output.elapsed_ms,
            output.cpu_ms,
        ]);
        self.logs.push(span(self.bytes.len(), output.log.len()));
        self.bytes.extend_from_slice(output.log.as_bytes());
    }

    fn missing(&self, limit: usize) -> Option<String> {
        #[cfg(test)]
        if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("requirements") {
            return None;
        }
        let mut message = Vec::new();
        loop {
            let need = lo_port::ffi::lo_units_missing(
                &self.commands,
                &self.text,
                &self.rows,
                &self.logs,
                &self.bytes,
                limit as u64,
                &mut message,
            )
            .unwrap();
            assert_eq!(need >> 63, 0, "the requirement runs were refused: {need:#x}");
            if need == 0 {
                return None;
            }
            if need as usize <= message.len() {
                message.truncate(need as usize);
                return Some(String::from_utf8(message).unwrap());
            }
            message.resize(need as usize, 0);
        }
    }
}

// The K message against the stock body, over fixed and seeded runs: every
// pass, failures with logs that need trimming and cutting, Unicode white
// space at both ends, timeouts without a code and an error that stops the
// requirements.
#[cfg(test)]
fn lo_requirements_contract() {
    let pieces = [
        "a", "error: x", " ", "\t", "\n", "\r\n", "\u{b}", "\u{c}", "\u{85}", "\u{a0}", "\u{1680}", "\u{2000}",
        "\u{200a}", "\u{200b}", "\u{2028}", "\u{202f}", "\u{3000}", "\u{feff}", "\u{1f}", "é", "𝄞", "ok", "",
    ];
    let mut seed = 0x5eed_0f0f_2026_1216u64;
    let mut below = |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % n as u64) as usize
    };
    let mut cases: Vec<Vec<(String, Result<Output, String>)>> = vec![
        vec![],
        vec![("true".into(), Ok(Output { success: true, code: Some(0), ..Output::default() }))],
        vec![
            ("command -v cargo".into(), Ok(Output { success: false, code: Some(1), log: "  missing cargo \n".into(), ..Output::default() })),
            ("long".into(), Ok(Output { success: false, code: Some(2), log: format!("1{}é\n", "r".repeat(2000)), ..Output::default() })),
            ("slow".into(), Ok(Output { timed_out: true, log: "\u{3000}".into(), elapsed_ms: 9, ..Output::default() })),
        ],
        vec![
            ("first".into(), Ok(Output { success: false, code: Some(1), log: "x".into(), ..Output::default() })),
            ("stops".into(), Err("interrupted: retry the command".into())),
            ("never".into(), Ok(Output::default())),
        ],
    ];
    for _ in 0..600 {
        let runs = (0..below(5))
            .map(|i| {
                let command = (0..1 + below(3)).map(|_| pieces[below(pieces.len())]).collect::<String>();
                let log = (0..below(8)).map(|_| pieces[below(pieces.len())]).collect::<String>();
                let log = if below(10) == 0 { log + &"é".repeat(1990 + below(20)) } else { log };
                let timed_out = below(4) == 0;
                let output = Output {
                    success: !timed_out && below(2) == 0,
                    timed_out,
                    code: [None, Some(0), Some(1), Some(101), Some(255)][below(5)],
                    log,
                    elapsed_ms: below(100) as u64,
                    cpu_ms: below(100) as u64,
                };
                let result = if below(25) == 0 { Err(format!("stopped at {i}")) } else { Ok(output) };
                (format!("{command}{i}"), result)
            })
            .collect();
        cases.push(runs);
    }
    let (mut some, mut none, mut errors) = (0, 0, 0);
    for runs in &cases {
        let unit = Unit { requires: runs.iter().map(|(command, _)| command.clone()).collect(), ..Unit::default() };
        let answer = |ported: bool| {
            let mut at = 0;
            let run = |command: &str| {
                let (expected, result) = &runs[at];
                assert_eq!(command, expected);
                at += 1;
                result.clone()
            };
            if ported { unit.missing_requirements(run) } else { unit.lo_stock_missing_requirements(run) }
        };
        let stock = answer(false);
        assert_eq!(answer(true), stock, "{:?}", unit.requires);
        match stock {
            Ok(Some(_)) => some += 1,
            Ok(None) => none += 1,
            Err(_) => errors += 1,
        }
    }
    assert!(some > 100 && none > 50 && errors > 10, "{some} {none} {errors}");
}
