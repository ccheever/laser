    // Host calls are synchronous. One borrowed event and one typed
    // verdict can occupy their respective pools at any time.
    fn registered_post(&mut self, event: Event) -> Verdict {
        let request = resident_k::ses_resident_post(&mut self.engines, 1).unwrap();
        assert_ne!(request.serial, 0, "post was not granted");
        assert_eq!((request.op, request.resource, request.payload), (6, self.engines.registry.live, 1));
        let value = self.engine.post(event);
        let verdict = resident_k::ses_resident_posted(&mut self.engines, &request, 1).unwrap();
        assert_eq!(verdict, 1, "no live verdict loan");
        let borrowed = value;
        assert!(resident_k::ses_resident_consumed(&mut self.engines, request.serial, verdict).unwrap());
        borrowed
    }

    fn registered_factory(&self, compile: Option<&mut contract::CompileSession>) -> Result<E, String> {
        #[cfg(test)]
        if let Some(hook) = &self.before_replay { hook(); }
        if let (Some(session), Some(app)) = (compile, self.app.as_deref()) {
            if let Some(made) = self.engine.from_session(session, app) { return made; }
        }
        (self.make)()
    }

    // The private arrival regression asks for an independently owned E
    // without installing it in State. No live registry slot is exchanged.
    #[cfg(test)]
    fn replay(&self, n: usize, cursor: usize, design: bool, original: &[Turn],
              mut compile: Option<&mut contract::CompileSession>)
        -> Result<(E, Books<E::Capability>, Revisions, Vec<Mounts>), String> {
        let mut engine = self.registered_factory(compile.as_deref_mut())?;
        let mut books = Books::new();
        let (seen, mounts) = self.replay_into(&mut engine, &mut books, n, cursor, design, original, compile)?;
        Ok((engine, books, seen, mounts))
    }

    fn compare_loan(&mut self, serial: u64, left: &[u8], right: &[u8], equal: bool) -> bool {
        assert!(resident_k::ses_resident_lend(&mut self.engines, serial).unwrap());
        resident_k::ses_resident_compare_loan(&mut self.engines, serial, left, right, equal).unwrap()
    }

    fn acknowledge_drop(&mut self, release: &resident_k::SesRequest) {
        assert!(resident_k::ses_resident_dropped(&mut self.engines, release).unwrap());
    }
