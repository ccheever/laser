    fn record(&mut self, input: SessionInput) -> Verdict {
        let turn = self.engine.next_turn_index();
        let data;
        let (tag, payload, stamp): (u32, &[u64], _) = match input {
            SessionInput::Activity(SessionActivity::Running) => (0, &[], None),
            SessionInput::Activity(SessionActivity::Suspended) => (1, &[], None),
            SessionInput::Reply(ticket) => {
                data = [ticket, 0, 0, 0, 0, 0, 0];
                (2, &data[..1], None)
            }
            SessionInput::Wake { arm, now_ms } => {
                data = [
                    arm.owner,
                    arm.construction.session,
                    arm.construction.generation,
                    arm.time.at_ms.to_bits(),
                    arm.time.now_ms.to_bits(),
                    arm.time.tolerance_ms.to_bits(),
                    now_ms.to_bits(),
                ];
                (3, &data, Some(arm.construction.stamp))
            }
        };
        loop {
            match k::ce_session_append(&mut self.log, turn, tag, payload).unwrap() {
                0 => break,
                u32::MAX => panic!("invalid session log"),
                n => self.log.resize(n as usize, 0),
            }
        }
        // Cache the typed projection required by session_records() -> &[SessionRecord].
        // The reply authority alone constructs and decodes a ReplyStamp.
        let mut row = [0; 10];
        let cursor = k::ce_session_next(&self.log, self.cursor, &mut row).unwrap();
        assert!(cursor > self.cursor && cursor != u32::MAX);
        self.cursor = cursor;
        let verdict = match row[0] {
            0 => Verdict::Accepted,
            2 => Verdict::Suspended,
            v => panic!("invalid session verdict {v}"),
        };
        let input = match row[2] {
            0 => SessionInput::Activity(SessionActivity::Running),
            1 => SessionInput::Activity(SessionActivity::Suspended),
            2 => SessionInput::Reply(row[3]),
            3 => SessionInput::Wake {
                arm: ArmedDeadline {
                    owner: row[3],
                    construction: exact_engine_api::Construction {
                        session: row[4],
                        generation: row[5],
                        stamp: stamp.unwrap(),
                    },
                    time: Deadline {
                        at_ms: f64::from_bits(row[6]),
                        now_ms: f64::from_bits(row[7]),
                        tolerance_ms: f64::from_bits(row[8]),
                    },
                },
                now_ms: f64::from_bits(row[9]),
            },
            tag => panic!("invalid session input {tag}"),
        };
        self.records.push(SessionRecord {
            after_turns: row[1],
            input,
            verdict,
        });
        verdict
    }
