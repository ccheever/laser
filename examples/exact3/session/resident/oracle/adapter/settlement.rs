            let turn = delivered.and_then(|(turn, _)| turn);
            let failed = match delivered {
                Some((_, Reply::Called(Err(CallFailure { message, .. })))) => Some(message),
                _ => None,
            };
            let settled = match resident_k::ses_resident_settlement(
                self.books.outstanding.contains(t), delivered.is_some(), turn.is_some(),
                turn.is_some_and(|t| t.verdict == Verdict::Accepted), failed.is_some()).unwrap() {
                0 => "outstanding".into(),
                1 => "cancelled".into(),
                2 => refused(turn.unwrap()),
                3 => format!("failed: {}", failed.unwrap()),
                4 => "answered".into(),
                _ => unreachable!(),
            };
