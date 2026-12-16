fn emit_step_event(event: &StepEvent) {
    emit_line(event, std::io::stderr().lock());
}

fn emit_line(event: &StepEvent, mut writer: impl std::io::Write) {
    let mut state = k::XcliStepOutput::default();
    let mut line = vec![0; 128];
    let mut tmp = vec![0; 128];
    let n = loop {
        let size = k::xcli_step_line(
            event.event.as_bytes(),
            event.step.as_bytes(),
            event.status.unwrap_or_default().as_bytes(),
            matches!(event.phase, exact_apple_stamp::StepPhase::Done),
            event.status.is_some(),
            event.elapsed_ms.is_some(),
            event.elapsed_ms.unwrap_or_default(),
            &mut tmp,
            &mut line,
            &mut state,
        )
        .unwrap();
        match size {
            -1 => {
                assert!(tmp.len() < u32::MAX as usize);
                tmp.resize(tmp.len().saturating_mul(2).min(u32::MAX as usize), 0);
                assert!(line.len() < u32::MAX as usize);
                line.resize(line.len().saturating_mul(2).min(u32::MAX as usize), 0);
            }
            n if n >= 0 => break n as usize,
            _ => return,
        }
    };
    loop {
        match state.field {
            6 => { let _ = writer.write_all(&line[..n]); }
            7 => { let _ = writer.flush(); }
            8 => return,
            _ => unreachable!(),
        }
        k::xcli_step_finish(&mut state).unwrap();
    }
}
