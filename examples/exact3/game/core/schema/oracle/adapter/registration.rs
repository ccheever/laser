impl Registration {
    fn append_registration(
        mut self, op: u32, list: Option<&'static List>,
        make: Option<Make>, hook: Option<Boundary>,
    ) -> Self {
        let request = crate::gc::gc_registration_append(
            op, self.lists.len().try_into().unwrap(),
            self.capabilities.len().try_into().unwrap(), list.is_some(),
        ).unwrap();
        assert!(request.ok);
        if request.list != u32::MAX {
            self.lists.insert(request.list as usize, list.unwrap());
        }
        if request.maker != u32::MAX {
            self.capabilities.insert(request.maker as usize,
                (list.map(|v| v.id), make.unwrap(), None));
        }
        if request.hook != u32::MAX {
            self.capabilities[request.hook as usize].2 = hook;
            self.boundary = Some(crate::World::boundaries);
        }
        self
    }

    fn settings(mut self, rate: bool, value: u64) -> Self {
        let result = crate::gc::gc_registration_settings(
            self.hz, self.page_rows as u64, rate, value
        ).unwrap();
        self.hz = result.hz;
        self.page_rows = result.rows as usize;
        self
    }
}
