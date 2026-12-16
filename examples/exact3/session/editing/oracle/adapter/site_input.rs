fn site_handle<T: PartialEq>(pool: &mut Vec<T>, value: T) -> u32 {
    if let Some(i) = pool.iter().position(|v| v == &value) {
        return i as u32 + 1;
    }
    pool.push(value);
    pool.len() as u32
}
struct SiteLoans {
    files: Vec<String>,
    words: [u32; 21],
}
impl SiteLoans {
    fn at(&mut self, offset: usize, place: &Place) {
        self.words[offset] = site_handle(&mut self.files, place.file.clone());
        self.words[offset + 1] = place.start;
        self.words[offset + 2] = place.end;
    }
    fn capture(
        place: &Place,
        selected: &exact_session_host::selection::Selected,
        site: &exact_engine_api::Site,
        id: Option<&exact_session_host::selection::Identity>,
    ) -> Self {
        let mut loan = Self {
            files: Vec::new(),
            words: [0; 21],
        };
        loan.at(0, place);
        loan.at(3, &selected.place);
        let mut keys = Vec::new();
        let mut uses = Vec::new();
        let w = &mut loan.words;
        w[9] = u32::from(id.is_some());
        if let Some(v) = &selected.node.keys {
            w[10] = site_handle(&mut keys, v);
        }
        if let Some(v) = selected.node.use_id {
            w[12] = site_handle(&mut uses, v);
        }
        if let Some(id) = id {
            w[11] = site_handle(&mut keys, &id.keys);
            if let Some(v) = id.use_id {
                w[13] = site_handle(&mut uses, v);
            }
            w[17] = u32::from(id.call.is_some());
        }
        if let Some(v) = &site.instance {
            w[14] = 1;
            w[15] = site_handle(&mut uses, v.use_id);
        }
        w[19] = u32::from(selected.node.test_id.is_some());
        w[20] = selected.node.node.unwrap_or_default();
        loan
    }
}
