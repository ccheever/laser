impl StyleTree {
    fn control_tag(&self, idx: usize) -> u32 {
        let p = &self.nodes[idx].props;
        k::ks_pt_control(self.kind(idx) as u32,
            p.str(PropId::Type).unwrap_or("").as_bytes(),
            p.str(PropId::AccessibilityRole).unwrap_or("").as_bytes(),
            p.get(PropId::Value).is_some() || p.get(PropId::Start).is_some()).unwrap()
    }
    fn text_style_rows(&self, id: u8, column: Column) -> Option<&StyleProps> {
        let count = TEXT_STYLES.len() as u32;
        let slot = k::ks_tree_font_slot(id as u32, column as u32, count).unwrap();
        let request = k::ks_tree_cache(slot, count, self.settings.rootFontBits).unwrap();
        let owner = match request.op {
            0 => return None,
            1 => &TEXT_STYLE_STARTS,
            2 => &self.ios_starts,
            _ => unreachable!(),
        };
        let table = owner.get_or_init(|| (0..request.count).map(|_| OnceLock::new()).collect());
        let cell = &table[(slot & 0x7fff_ffff) as usize - 1];
        Some(cell.get_or_init(|| {
            let font = k::ks_tree_font(&request).unwrap();
            let leading = (font.height.tag == 1).then(|| f32::from_bits(font.height.valueBits));
            initial(4, font.weight as u16, leading)
        }))
    }
    pub fn select_choices(&self, view: u32) -> Vec<Choice> {
        let Some(idx) = self.graph.slot(view) else {
            return vec![];
        };
        let control = self.control_tag(idx);
        self.graph
            .children(idx)
            .iter()
            .filter_map(|&child| {
                let i = self.graph.slot(child)?;
                let props = &self.nodes[i].props;
                let value = props.str(PropId::Value);
                let option = k::ks_pt_option(self.kind(i) == NodeType::Text,
                    props.str(PropId::SemanticTag).unwrap_or("").as_bytes()).unwrap();
                let choice = k::ks_tree_choice(child, control, option, value.is_some(),
                    props.bool(PropId::Disabled).unwrap_or(false)).unwrap();
                if choice.label == u32::MAX { return None; }
                let label = option_label(props.str(PropId::Text).unwrap_or(""));
                let values = [label.as_str(), value.unwrap_or_default()];
                Some(Choice {
                    view: choice.view,
                    value: values[choice.value as usize].to_owned(),
                    label: values[choice.label as usize].to_owned(),
                    disabled: choice.disabled != 0,
                })
            })
            .collect()
    }
    pub fn env_with_root_insets(&self) -> Env {
        let mut env = self.env.read();
        let local = env.local.map(|v| v.map(f32::to_bits));
        let root = env.root_local.map(|v| v.map(f32::to_bits));
        let safe = [env.top, env.right, env.bottom, env.left].map(f32::to_bits);
        let mut result = [0; 4];
        assert!(k::ks_tree_insets(
            local.as_slice().as_flattened(),
            root.as_slice().as_flattened(),
            &safe,
            &mut result
        )
        .unwrap());
        env.local = Some(result.map(f32::from_bits));
        env
    }
}
