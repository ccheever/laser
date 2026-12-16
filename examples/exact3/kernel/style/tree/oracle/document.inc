impl StyleTree {
    pub fn new() -> Self {
        let settings = k::ks_tree_settings().unwrap();
        let mut document_style = StyleProps::default();
        document_style.font_size = f32::from_bits(settings.rootFontBits);
        let env = Page::install(Env::default());
        Self {
            graph: Graph::default(),
            cascade: Cascade::default(),
            nodes: Vec::new(),
            document_style,
            ios_starts: OnceLock::new(),
            env,
            settings,
        }
    }
    fn configure(&mut self, root: bool, px: f32) -> Result<(), String> {
        let action = k::ks_tree_configure(
            &mut self.settings,
            &mut self.document_style.mask.words,
            root,
            px,
        )
        .unwrap();
        match action {
            0 => return Err(graph_error(if root { 1 } else { 2 }, 0)),
            1 => {}
            2 => {
                self.document_style.font_size = f32::from_bits(self.settings.rootFontBits);
                self.env.live.rootFontSizeBits = self.settings.rootFontBits;
                self.ios_starts.take();
            }
            _ => unreachable!(),
        }
        self.resolve_relative();
        Ok(())
    }
    pub fn set_root_font_size(&mut self, px: f32) -> Result<(), String> {
        self.configure(true, px)
    }
    pub fn set_display_scale(&mut self, scale: f32) -> Result<(), String> {
        self.configure(false, scale)
    }
    fn find_prop(&self, id: PropId, key: &str, first: bool) -> Vec<u32> {
        let mut found = Vec::new();
        for i in self.graph.order() {
            let text = self.nodes[i].props.str(id);
            let action = k::ks_tree_match_step(
                first,
                text.is_some(),
                text.unwrap_or("").as_bytes(),
                key.as_bytes(),
            )
            .unwrap();
            if action != 0 {
                found.push(self.graph.record(i).id)
            }
            if action == 2 {
                break;
            }
        }
        found
    }
    pub fn find_by_id(&self, elem_id: &str) -> Vec<u32> {
        self.find_prop(PropId::Id, elem_id, false)
    }
    pub fn find_by_test_id(&self, test_id: &str) -> Vec<u32> {
        self.find_prop(PropId::TestId, test_id, false)
    }
    pub fn find_first_by_test_id(&self, test_id: &str) -> Option<u32> {
        self.find_prop(PropId::TestId, test_id, true)
            .into_iter()
            .next()
    }
}
