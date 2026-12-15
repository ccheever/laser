    fn post(&mut self, event: Event) -> Verdict {
        let shown = matches!(&event, Event::Shown { .. });
        #[cfg(exact_native)]
        let (shown, submit, nested) = (
            shown || matches!(&event, Event::Native { .. }),
            matches!(&event, Event::Submit { .. }),
            matches!(&event, Event::Shown{input,..} if matches!(input.as_ref(), Event::Submit{..})),
        );
        #[cfg(not(exact_native))]
        let (submit, nested) = (false, false);
        let mut reply = false;
        let mut refusal = None;
        let mut prior = 0;
        loop {
            #[cfg(exact_native)]
            let native = self.view.sites.submit;
            #[cfg(not(exact_native))]
            let native = false;
            #[cfg(not(exact_core_no_std))]
            let captured = self.receiver.captured;
            #[cfg(exact_core_no_std)]
            let captured = false;
            prior = ce_bindings::ce_post_step(prior, !cfg!(exact_core_no_std), captured,
                shown, native, submit, nested, reply).unwrap();
            match prior {
                1 => {
                    self.sync_auth_fence();
                }
                #[cfg(not(exact_core_no_std))]
                2 => reply = self.refuses_raw_clock(&event),
                3 => return self.enqueue(event, false, false),
                4 => {
                    refusal = self.refused_at_posting(&event);
                    reply = refusal.is_some();
                }
                5 => return Verdict::AppRefused,
                6 => return refusal.unwrap(),
                8 => return Verdict::WrongSession,
                other => panic!("bad post action {other}"),
            }
        }
    }
