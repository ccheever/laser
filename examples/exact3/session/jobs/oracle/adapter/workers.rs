impl Handles {
    pub fn start(
        &mut self,
        hosts: &mut Running,
        host: String,
        url: String,
        calls: Sender<Msg>,
    ) -> Result<WorkHandle, Refused> {
        if !k::ses_handle_valid(host.as_bytes()).unwrap() {
            return Err(Refused::new(
                Code::NoHost,
                "a host name must be one directory component; use web or ios",
            ));
        }
        let (mut task, dir) = hosts.detach(&host);
        let stage = stage::write(&dir, "launch");
        let ticket = u32::try_from(self.work.len() + 1).unwrap();
        let worker = k::ses_jobs_open(ticket, stage.is_ok()).unwrap();
        if worker.state == 1 {
            let e = stage.unwrap_err();
            hosts.adopt(task);
            return Err(Refused::new(Code::Malformed, e));
        }
        assert_eq!(worker.state, 2);
        let session = dir
            .parent()
            .and_then(|p| p.file_name())
            .unwrap_or_default()
            .to_string_lossy();
        let handle = self.work.key(&session, false);
        let info = WorkHandle {
            handle: handle.clone(),
            kind: "open".into(),
            host: host.clone(),
            url: url.clone(),
            started_at_ms: now_ms(),
            state: "running".into(),
            stage: "launch".into(),
            stage_elapsed_ms: 0,
            verdict: None,
        };
        self.work.insert(
            handle.clone(),
            Work {
                info: info.clone(),
                dir: dir.clone(),
                #[cfg(test)]
                finished: None,
            },
        );
        let worker = std::thread::spawn(move || {
            let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                crate::cli::open_host(&mut task, &host, url, &dir)
            }));
            let checkpoint = done.is_err().then(|| task.checkpoint(&host));
            let returned = k::ses_jobs_opened(
                &worker,
                done.is_err(),
                u32::from(done.is_ok()),
                u32::from(checkpoint.is_some()),
            )
            .unwrap();
            let done = match returned.state {
                3 => done.unwrap(),
                4 => {
                    let fix = exact_diag::Fix::command(
                        "Read the open operation",
                        exact_diag::Applicability::None,
                        ["exact", "help", "open"],
                    );
                    let d = exact_diag::Diagnostic::new(
                        exact_diag::ids::SESSION_REFUSED,
                        "the open worker panicked; inspect the host installation",
                    )
                    .fix(fix);
                    OpenVerdict {
                        result: serde_json::json!({"checkpoint": checkpoint.unwrap()}),
                        text: String::new(),
                        findings: vec![d],
                    }
                }
                _ => unreachable!(),
            };
            let _ = calls.send(Msg::Opened(handle, Box::new(task), done, Instant::now()));
        });
        self.workers.push(worker);
        Ok(info)
    }
    pub fn verify(
        &mut self,
        verifier: Option<&Verifier>,
        Verify {
            app,
            dir: session,
            depth,
            states,
            merge,
        }: Verify,
        calls: Sender<Msg>,
    ) -> Result<WorkHandle, Refused> {
        let call = k::ses_jobs_verify(
            u32::from(verifier.is_some()),
            u32::from(app.is_some()),
            u32::from(depth.is_some()) | (u32::from(states.is_some()) << 1),
            depth.unwrap_or_default(),
            states.unwrap_or_default(),
            u32::from(merge.is_some()),
        )
        .unwrap();
        let mut text = vec![0; 96];
        let n = k::ses_jobs_bounds(&call, &mut text).unwrap();
        text.truncate(usize::try_from(n).unwrap());
        let url = String::from_utf8(text).unwrap();
        match call.state {
            3 => return Err(Refused::new(Code::NoHost, url)),
            4 => return Err(Refused::new(Code::Malformed, url)),
            1 => {}
            _ => unreachable!(),
        }
        let verifier = verifier.unwrap().clone();
        let app = app.unwrap();
        let depth = (call.flags & 1 != 0).then_some(call.depth);
        let states = (call.flags & 2 != 0).then_some(call.states);
        let merge = merge.filter(|_| call.merge != 0);
        let n = self.work.len() + 1;
        let mut suffix = [0; 17];
        let len = k::ses_jobs_directory(u32::try_from(n).unwrap(), &mut suffix).unwrap();
        let dir = session.join(std::ffi::OsStr::from_bytes(&suffix[..len as usize]));
        stage::write(&dir, "walk").map_err(|e| Refused::new(Code::Malformed, e))?;
        let name = session.file_name().unwrap_or_default().to_string_lossy();
        let handle = self.work.key(&name, true);
        let info = WorkHandle {
            handle: handle.clone(),
            kind: "verify".into(),
            host: "hostless".into(),
            url,
            started_at_ms: now_ms(),
            state: "running".into(),
            stage: "walk".into(),
            stage_elapsed_ms: 0,
            verdict: None,
        };
        let work = Work {
            info: info.clone(),
            dir: dir.clone(),
            #[cfg(test)]
            finished: None,
        };
        self.work.insert(handle.clone(), work);
        let app = app.to_path_buf();
        let worker = std::thread::spawn(move || {
            let done = verifier(&app, depth, states, merge);
            let response = k::ses_jobs_verified(&call, 1).unwrap();
            assert_eq!((response.state, response.verdict), (2, 1));
            let _ = calls.send(Msg::Verified(handle, done, Instant::now()));
        });
        self.workers.push(worker);
        Ok(info)
    }
    pub fn join(&mut self) {
        let mut joined = 0;
        let launched = u32::try_from(self.workers.len()).unwrap();
        let mut workers = std::mem::take(&mut self.workers).into_iter();
        loop {
            let next = k::ses_jobs_join(joined, launched).unwrap();
            if next == 0 {
                break;
            }
            let _ = workers.next().unwrap().join();
            joined = next;
        }
        assert_eq!(joined, launched);
    }
}
