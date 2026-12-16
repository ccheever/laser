impl DevServer {
    pub fn rebuild(&mut self) -> BuildOutcome {
        let mut op = 0;
        let mut passed = false;
        let mut count = 0;
        let mut observation = None;
        let mut routes = Vec::new();
        let mut warnings = Vec::new();
        let mut revision = String::new();
        let mut out = PathBuf::new();
        let mut page = String::new();
        let mut summary = String::new();
        loop {
            op = k::xcli_publish(op, passed, count, &mut self.publication).unwrap();
            match op {
                1 => {
                    let gen = self.publication[1];
                    revision = dev_text(3, gen, 0, &self.run_id, "");
                    out = self.run_root.join(dev_text(4, gen, 0, "", ""));
                    let reply = self.session.build_observed(&exact_static_web::Build {
                        app: self.app.clone(),
                        out: out.clone(),
                        development: true,
                        fragment: None,
                    });
                    passed = reply.0.verdict == Verdict::Pass;
                    count = reply.0.findings.len().try_into().unwrap();
                    observation = Some(reply);
                }
                2 => routes = read_routes(&out),
                3 => {
                    let _ = fs::remove_dir_all(&out);
                }
                4 => {
                    let i = self.publication[6] as usize;
                    let finding = &observation.as_ref().unwrap().0.findings[i];
                    let text = crate::render::dev_diagnostic(finding);
                    match k::xcli_summary_source(passed, count).unwrap() {
                        1 => warnings.push(text),
                        3 => {
                            let bytes = response_bytes(text.len() + 2, |d| {
                                k::xcli_summary(i as u32, count, text.as_bytes(), d).unwrap()
                            });
                            summary.push_str(std::str::from_utf8(&bytes).unwrap());
                        }
                        _ => unreachable!(),
                    }
                }
                5 => {
                    if let Ok(mut guard) = self.state.write() {
                        *guard = ActiveState {
                            revision: revision.clone(),
                            dir: Some(out.clone()),
                            routes: std::mem::take(&mut routes).into(),
                            error_html: None,
                        }
                    }
                }
                6 => {
                    if k::xcli_summary_source(passed, count).unwrap() == 2 {
                        summary = observation.as_ref().unwrap().0.text.clone();
                    }
                    page = render_error_page(&summary);
                }
                7 => {
                    let _ = fs::remove_dir_all(self.run_root.join(dev_text(
                        4,
                        self.publication[4],
                        0,
                        "",
                        "",
                    )));
                }
                8 => {
                    if let Ok(mut guard) = self.state.write() {
                        guard.revision = revision.clone();
                        guard.error_html = Some(std::mem::take(&mut page).into());
                    }
                }
                10 => {
                    let (envelope, source_paths) = observation.unwrap();
                    if k::xcli_summary_source(passed, count).unwrap() == 1 {
                        summary = envelope.text
                    }
                    return BuildOutcome {
                        source_paths,
                        passed: self.publication[7] != 0,
                        revision,
                        summary,
                        warnings,
                    };
                }
                _ => unreachable!(),
            }
        }
    }
}
