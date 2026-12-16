        let mut plan = resident_k::ses_resident_restore_start(
            files.iter().any(|f| !f.0) as u32, files.iter().any(|f| f.0) as u32
        ).unwrap();
        let mut rebuilt = None;
        let mut failure = None;
        while plan.phase != 0 {
            let command = plan.phase;
            let mut refused = false;
            if command == 3 {
                let outcome = self.rebuild(n, cursor, restore, None);
                refused = outcome.is_err();
                rebuilt = Some(outcome);
            } else {
                let source = matches!(command, 2 | 5 | 7);
                let (_, path, opened, written, at) = files.iter().find(|f| f.0 == source).unwrap();
                match command {
                    1 | 2 | 4 | 5 => {
                        failure = write(path, if command <= 2 { at } else { written }).err();
                        refused = failure.is_some();
                    }
                    6 | 7 => {
                        let now = std::fs::read(path).unwrap_or_default();
                        if source {
                            self.source = Some(TrackedFile::UnchangedOutside {
                                opened: opened.clone(), written: now,
                            });
                        } else {
                            self.kept = Some((opened.clone(), now));
                        }
                    }
                    _ => unreachable!(),
                }
            }
            assert!(resident_k::ses_resident_restore_step(&mut plan, command, refused as u32).unwrap());
        }
        if let Some(err) = failure { return Err(err); }
        rebuilt.expect("restore did not request a rebuild")
