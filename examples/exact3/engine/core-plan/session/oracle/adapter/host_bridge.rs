impl<const DATA: bool, const SELECT: u32> Session<DATA, SELECT> {
    fn host_change(
        &mut self, kind: u32,
        mut surface: Option<exact_core_data::terminal_surface::Sample>,
        mut facts: Option<exact_core_data::host_facts::HostFacts>,
        mut page: Option<exact_plan::page::Page>, sources: &[&str],
    ) -> Result<bool, super::ActionError> {
        let state = self.state.as_ref();
        let book = state.is_some_and(|s| s.data.is_some());
        let live = state.is_some_and(|s| s.live_times.is_some());
        let mut clock = facts.as_ref().map(crate::live_time::TimeContext::from_host_facts);
        let mut rows = Vec::new();
        let mut error = None;
        let mut request = 0;
        let mut yes = false;
        loop {
            request = super::port::native::ffi::cp_session_host_change(
                kind, DATA, book, live, request, yes,
            ).unwrap();
            yes = true;
            match request {
                1 | 11 => {
                    let data = self.state.as_mut().unwrap().data.as_mut().unwrap();
                    surface = data.replace_terminal_surface(surface.take().unwrap());
                    yes = request == 11 || surface.is_some();
                }
                2 | 12 => {
                    let data = self.state.as_mut().unwrap().data.as_mut().unwrap();
                    facts = data.replace_host_facts(facts.take().unwrap());
                    yes = request == 12 || facts.is_some();
                }
                3 | 13 => {
                    let data = self.state.as_mut().unwrap().data.as_mut().unwrap();
                    page = data.replace_window_page(page);
                }
                4 | 14 => {
                    let times = self.state.as_mut().unwrap().live_times.as_mut().unwrap();
                    clock = Some(core::mem::replace(&mut times.context, clock.take().unwrap()));
                }
                5 => return self.set_time_context(clock.take().unwrap()),
                6 => {
                    let data = self.state.as_ref().unwrap().data.as_ref().unwrap();
                    let current = data.host_facts().and_then(|f| f.window_page).unwrap_or_default();
                    rows = self.port.window_rows(&self.plan, data.host_fact_rows(),
                                                 current.bits(), page.unwrap().bits());
                    yes = !rows.is_empty();
                }
                7 => {
                    for (i, row) in self.plan.resources.iter().enumerate() {
                        if self.port.refresh(self.plan.str(row.source), DATA, sources) { rows.push(i); }
                    }
                    yes = !rows.is_empty();
                }
                8..=10 => {
                    let result = self.settle(&Default::default(), |_, state| {
                        super::port::refresh_rows(match request {
                            8 => state.data.as_ref().unwrap().surface_rows(),
                            9 => state.data.as_ref().unwrap().host_fact_rows(),
                            _ => &rows,
                        })
                    }, |_, _| Ok(()));
                    yes = result.is_ok();
                    error = result.err();
                }
                15 => return Ok(false),
                16 => return Ok(true),
                17 => return Err(error.take().unwrap()),
                other => panic!("host change {other}"),
            }
        }
    }
}
