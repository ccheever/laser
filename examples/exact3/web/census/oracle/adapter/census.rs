use crate::web_k as k;

fn census_event(data: &mut Vec<u8>, tag: u8, key: &str, class: &str) {
    data.push(tag);
    data.extend_from_slice(&u32::try_from(key.len()).unwrap().to_le_bytes());
    data.extend_from_slice(&u32::try_from(class.len()).unwrap().to_le_bytes());
    data.extend_from_slice(key.as_bytes());
    data.extend_from_slice(class.as_bytes());
}

fn census_key(kind: u32, id: u32) -> String {
    let mut bytes = [0; 19];
    let n = k::web_census_plan(kind, id, &mut bytes).unwrap();
    std::str::from_utf8(&bytes[..usize::try_from(n).unwrap()]).unwrap().into()
}

fn census_error(n: i64, bytes: &[u8]) -> Result<(),String> {
    if n == 0 {
        return Ok(());
    }
    Err(std::str::from_utf8(&bytes[..usize::try_from(n).unwrap()]).unwrap().into())
}

impl Census {
    pub fn one_handler(count: u32) -> Result<(), String> {
        let mut dst = [0; 32];
        census_error(k::web_census_one_handler(count, &mut dst).unwrap(), &dst)
    }

    pub fn handler_count(&self, plan: &Plan, count: usize) -> Result<(), String> {
        let mut data = Vec::new();
        let records = &self.document_handlers;
        #[cfg(test)]
        let records = if self.publication_work.count_publication_handlers { &self.emitted } else { records };
        for (key, classes) in records {
            for class in classes {
                census_event(&mut data, 1, key, class);
            }
        }
        let routed = plan.facts.route_arms.is_some() || !plan.baked_arms().is_empty();
        let selected = if routed { crate::regions::handler_count(plan) } else { 0 };
        let mut dead = Vec::new();
        if !crate::bindings::dead_length_arms(plan).is_empty() {
            for n in plan.nodes.iter() {
                for id in n.handlers.iter() {
                    dead.push(u8::from(crate::bindings::dead_length_site(plan, &n))
                        | u8::from(crate::regions::included(plan,n.parent,n.arm)) << 1
                        | u8::from(plan.handler(id).event == exact_plan::EventKind::Navigate) << 2);
                }
            }
        }
        let mut dst = [0; 96];
        let n = k::web_census_handler_count(&data, &dead, count.try_into().unwrap(),
            plan.handlers.len().try_into().unwrap(), selected.try_into().unwrap(),
            routed, plan.facts.cold_region.is_some(), &mut dst).unwrap();
        census_error(n, &dst)
    }

    pub fn want(&mut self, key: String) {
        self.expected.insert(key);
    }

    pub fn record(&mut self, key: String, class: &'static str) {
        let targets = k::web_census_record(key.as_bytes()).unwrap();
        assert_ne!(targets, 0);
        if targets & 2 != 0 {
            self.document_handlers.entry(key.clone()).or_default().insert(class);
        }
        if targets & 1 != 0 {
            self.emitted.entry(key).or_default().insert(class);
        }
    }

    pub fn drops(&self, key: &str) -> bool {
        #[cfg(test)]
        let omit = self.omit.as_deref();
        #[cfg(not(test))]
        let omit: Option<&str> = None;
        k::web_census_drops(key.as_bytes(), omit.unwrap_or_default().as_bytes(), omit.is_some()).unwrap()
    }

    pub fn plan(&mut self, plan: &Plan) {
        self.visit_excluded.take();
        for node in plan.nodes.iter() {
            let baked = plan.baked_site(&node);
            let dead = crate::bindings::dead_length_site(plan, &node);
            for key in node.handlers.iter().map(|id| census_key(0,id.0))
                .chain(node.bindings.iter().map(|id| census_key(1,id.0))) {
                if k::web_census_dead(baked,dead,self.drops(&key)).unwrap() {
                    self.record(key.clone(), "build");
                }
                self.want(key);
            }
        }
        for i in 0..plan.resources.len() {
            self.want(census_key(2, i.try_into().unwrap()));
        }
    }

    pub fn finish(&mut self, plan: &Plan, live: bool) -> Result<(), Box<exact_diag::Diagnostic>> {
        let mut data = Vec::new();
        for key in &self.expected {
            census_event(&mut data, 0, key, "");
        }
        for (key, classes) in &self.emitted {
            for class in classes {
                census_event(&mut data, 1, key, class);
            }
        }
        let mut bindings = Vec::new();
        for node in plan.nodes.iter() {
            for id in node.bindings.iter() {
                let key = census_key(1,id.0);
                let depends = active::depends(plan,plan.binding(id).expr);
                census_event(&mut data, 2 + u8::from(depends), &key, "");
                bindings.push(key);
            }
        }
        let mut marks = vec![0; bindings.len()];
        let mut dst = vec![0; data.len()+24];
        let n = k::web_census_finish(&data,live,self.mixed,&mut marks,&mut dst).unwrap();
        assert!(n >= 0);
        for (mark, key) in marks.into_iter().zip(bindings) {
            if mark == 1 { self.record(key,"build"); }
        }
        census_error(n, &dst).map_err(|msg| {
            refusal(STATIC,msg,"Emit or settle every named item, or refuse its unsupported feature before publication").into()
        })
    }
}
