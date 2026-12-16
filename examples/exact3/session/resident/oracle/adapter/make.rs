        let mut compile = compile_session;
        let input = u32::from(compile.is_some());
        let live = self.engines.registry.live;
        let request = resident_k::ses_resident_make(&mut self.engines, input).unwrap();
        if request.serial == 0 { return Err(not("engine factory unavailable".into())); }
        assert_eq!((request.op, request.resource), (48, 1));
        let made = self.registered_factory(match request.payload {
            0 => None, 1 => compile.as_deref_mut(), _ => unreachable!()
        });
        assert!(resident_k::ses_resident_made(&mut self.engines, &request, made.is_ok()).unwrap());
        let mut fresh = made.map_err(not)?;
        let slot = self.engines.registry.candidate;
        let serial = request.serial;
        let mut books = Books::new();
        let (prefix, suffix) = was.split_at(n.min(was.len()));
        let outcome = (|| -> Result<_, Refused> {
            let (seen, mounts) = self.replay_into(&mut fresh, &mut books, n, cursor, replay_design, &was, compile).map_err(not)?;
            let now = fresh.turns(0);
            let changed = "; the app or the engine changed since";
            for i in 0..n.max(now.len()) {
                let (now, was) = (now.get(i), prefix.get(i));
                assert!(resident_k::ses_resident_lend(&mut self.engines, serial).unwrap());
                let left = was.map_or(&[][..], |t| t.url.as_bytes());
                let right = now.map_or(&[][..], |t| t.url.as_bytes());
                if !resident_k::ses_resident_compare_loan(&mut self.engines, serial, left, right, was == now).unwrap() {
                    return Err(not(format!("turn {i} replays as {now:?}, not {was:?}{changed}")));
                }
            }
            for ticket in books.held.index.keys() {
                let t = &ticket;
                let (_, seen) = books.held.get_mut(t).unwrap();
                assert!(resident_k::ses_resident_lend(&mut self.engines, serial).unwrap());
                let old = self.books.held.get(t).map(|h| &h.1);
                if let Some(released) = old {
                    seen.capability.generation = released.capability.generation;
                }
                let left = old.map_or(&[][..], |w| w.body.as_slice());
                if !resident_k::ses_resident_compare_loan(&mut self.engines, serial, left, &seen.body, old == Some(&*seen)).unwrap() {
                    return Err(not(format!("request {t} replays as {seen:?}, not {old:?}{changed}")));
                }
            }
            let url = prefix.last().map_or(String::new(), |t| t.url.clone());
            let actual = fresh.url();
            if !self.compare_loan(serial, url.as_bytes(), actual.as_bytes(), true) {
                return Err(not(format!("the replay ends at {actual}, not {url}{changed}")));
            }
