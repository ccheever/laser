fn sync(&mut self, question: Question) -> Result<Answered, Verdict> {
    let tag = match &question {
        Question::Find { .. } => 0,
        Question::Text { .. } => 1,
        Question::Sources => 2,
        Question::Site { .. } => 3,
        Question::SetToken { .. } => 4,
    };
    let mut idle = false;
    let action = loop {
        #[cfg(all(
            feature = "development",
            not(exact_core_no_std),
            not(exact_core_product)
        ))]
        let inspected = self.inspect.dev.is_some();
        #[cfg(not(all(
            feature = "development",
            not(exact_core_no_std),
            not(exact_core_product)
        )))]
        let inspected = false;
        let action = ce_bindings::ce_sync(
            idle,
            self.session.is_some(),
            tag,
            cfg!(not(exact_core_no_std)),
            cfg!(all(feature = "development", not(exact_core_product))),
            inspected,
        )
        .unwrap();
        if action != 1 {
            break action;
        }
        idle = self.run() == Verdict::Idle;
    };
    match (action, question) {
        (2, _) => Err(Verdict::Ended),
        (3, Question::Find { test_id }) => {
            let session = self.session.as_ref().unwrap();
            let id = session.target(&test_id);
            match ce_bindings::ce_sync_lookup(action, id.is_some()).unwrap() {
                14 => Ok(Answered::Node(None)),
                12 => {
                    let node = session.reader().number(id.unwrap());
                    match ce_bindings::ce_sync_lookup(12, node.is_some()).unwrap() {
                        13 => Ok(Answered::Node(node)),
                        11 => Err(Verdict::AppRefused),
                        _ => unreachable!(),
                    }
                }
                _ => unreachable!(),
            }
        }
        (4, Question::Text { node }) => self.texts(node).map(Answered::Texts),
        (5, _) => Ok(Answered::Texts(Vec::new())),
        #[cfg(all(feature = "development", not(exact_core_no_std), not(exact_core_product)))]
        (6, _) => Ok(Answered::Texts(self.dev_sources())),
        #[cfg(not(exact_core_no_std))]
        (7, _) => {
            let sites = self.inspect.sites.as_ref();
            match ce_bindings::ce_sync_lookup(action, sites.is_some()).unwrap() {
                5 => Ok(Answered::Texts(Vec::new())),
                19 => Ok(Answered::Texts(sites.unwrap().sources())),
                _ => unreachable!(),
            }
        }
        #[cfg(not(exact_core_no_std))]
        (8 | 9, Question::Site { node }) => {
            let mut request = action;
            let mut resolved = None;
            let mut site = None;
            let mut answer = None;
            loop {
                let found = match request {
                    #[cfg(all(feature = "development", not(exact_core_product)))]
                    8 => {
                        answer = self.dev_site(node);
                        answer.is_some()
                    }
                    9 => {
                        let session = self.session.as_ref().unwrap();
                        resolved = self.view.numbers.resolve(&session.reader(), node);
                        resolved.is_some()
                    }
                    15 => {
                        site = self.view.sites.site(self.session.as_ref().unwrap().core(), resolved.unwrap());
                        site.is_some()
                    }
                    16 => self.inspect.sites.is_some(),
                    17 => {
                        let declaration = site.take().unwrap().1.declaration;
                        answer = self.inspect.sites.as_mut().unwrap().node_site(declaration);
                        answer.is_some()
                    }
                    18 => return Ok(Answered::Site(answer.unwrap())),
                    11 => return Err(Verdict::AppRefused),
                    _ => unreachable!(),
                };
                request = ce_bindings::ce_sync_lookup(request, found).unwrap();
            }
        }
        #[cfg(all(feature = "development", not(exact_core_no_std), not(exact_core_product)))]
        (10, Question::SetToken { name, value }) => self.edit_design_token(name, value),
        (11, _) => Err(Verdict::AppRefused),
        _ => panic!("bad sync request {action}"),
    }
}
