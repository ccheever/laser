    pub fn clock_to(&mut self, cutoff_ms: f64) -> Verdict {
        match k::ce_clock_to(self.session.is_some(), cutoff_ms).unwrap() {
            17 => return Verdict::Ended,
            16 => {
                self.record(
                    Cause::Event(Event::Clock {
                        by_ms: Some(cutoff_ms),
                    }),
                    Verdict::AppRefused,
                    Vec::new(),
                );
                return Verdict::AppRefused;
            }
            0 => (),
            _ => unreachable!(),
        }
        let mut first = 0;
        let mut remaining = k::ce_origin_clock_budget().unwrap();
        let mut due = self.session.as_ref().and_then(Session::due).map(|p| p.0);
        while k::ce_origin_drive(remaining, cutoff_ms, due.is_some(), due.unwrap_or_default())
            .unwrap()
        {
            let at = due.unwrap();
            let (verdict, halted) = self.drive_due_with_live(cutoff_ms, None, Some(cutoff_ms));
            due = self.session.as_ref().and_then(Session::due).map(|p| p.0);
            if !k::ce_origin_fired(
                &mut remaining,
                &mut first,
                verdict as u32,
                halted,
                at,
                due.is_some(),
                due.unwrap_or_default(),
            )
            .unwrap()
            {
                break;
            }
        }
        if let Some(session) = self.session.as_mut() {
            let rem = k::ce_origin_advance(cutoff_ms, session.now()).unwrap();
            if rem > 0. {
                let _ = session.advance(rem);
            }
        }
        Verdict::ALL[first as usize]
    }

    pub fn set_platform_dark(&mut self, dark: bool) -> bool {
        k::ce_set_platform_dark(&mut self.host.platform_dark, dark).unwrap()
    }

    pub fn platform_dark(&self) -> bool {
        k::ce_platform_dark(self.host.platform_dark).unwrap()
    }
