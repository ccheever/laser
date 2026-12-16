        *ran = false;
        let settle = session.settler();
        let loaded = match session.engine() {
            Ok(loaded) => loaded,
            Err(error) => return session.record(Err(error)),
        };
        let verdict = loaded.run();
        let code = match verdict {
            Verdict::Dropped => 0,
            Verdict::Queued => 1,
            Verdict::WrongSession => 2,
            Verdict::StaleGeneration => 3,
            Verdict::Accepted => 4,
            Verdict::Idle => 5,
            Verdict::CommitRefused => 6,
            _ => 7,
        };
        let action = crate::k_canvas::apple_canvas_run_native(code).unwrap();
        *ran = action & 2 != 0;
        if action & 4 != 0 { settle(loaded); }
        if action & 8 == 0 { return true; }
        if action & 1 != 0 { return session.record(Ok(())); }
        session.record(Err(format!("turn {verdict:?}; inspect the engine record")))
