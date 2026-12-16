impl StyleTree {
    fn control_tag(&self, idx: usize) -> u32 {
        control_kind(self.kind(idx), &self.nodes[idx].props).map_or(u32::MAX, |c| c as u32)
    }
    fn start_state(&self, idx: usize) -> u32 {
        let n = &self.nodes[idx];
        let get = |id| n.props.str(id).unwrap_or("").as_bytes();
        let navigation = self
            .parent_idx(idx)
            .and_then(|p| self.nodes[p].props.get(PropId::NavigationKey));
        let mut state = k::ks_tree_start(
            metrics::column() as u32,
            self.kind(idx) as u32,
            n.style.appearance as u32,
            self.control_tag(idx),
            get(PropId::SemanticTag),
            get(PropId::AccessibilityRole),
            navigation.is_some(),
        )
        .unwrap();
        for &id in self.graph.children(idx) {
            if state & 6 == 0 {
                break;
            }
            let child = self.graph.slot(id);
            let props = child.map(|i| &self.nodes[i].props);
            state = k::ks_tree_scan(
                state,
                child.map_or(u32::MAX, |i| self.control_tag(i)),
                props
                    .and_then(|p| p.str(PropId::AccessibilityRole))
                    .unwrap_or("")
                    .as_bytes(),
                props
                    .and_then(|p| p.get(PropId::AccessibilityControls))
                    .is_some(),
            )
            .unwrap();
        }
        state
    }
    fn text_style_start(&self, idx: usize, shorthand: bool) -> Option<&StyleProps> {
        let n = &self.nodes[idx];
        let own = &n.style;
        let text = match own.relative.get(StyleId::FontSize) {
            Some((Unit::TextStyle(id), _)) => u32::from(id),
            _ => u32::MAX,
        };
        let id = k::ks_tree_named(
            own.mask.has(StyleId::FontSize),
            text,
            n.props.bool(PropId::FontShorthand).unwrap_or(false),
            shorthand,
        )
        .unwrap()
        .checked_sub(1)?;
        self.text_style_rows(id as u8, metrics::column())
    }
    fn text_style_rows(&self, id: u8, column: Column) -> Option<&StyleProps> {
        let slot =
            k::ks_tree_font_slot(id as u32, column as u32, TEXT_STYLES.len() as u32).unwrap();
        let i = (slot & 0x7fff_ffff).checked_sub(1)? as usize;
        if slot >> 31 == 0 {
            return Some(&TEXT_STYLE_STARTS[i / 4][i % 4]);
        }
        let starts = self.ios_starts.get_or_init(|| {
            TEXT_STYLE_STARTS
                .iter()
                .enumerate()
                .map(|(index, styles)| {
                    let mut style = styles[column_index(column)].clone();
                    style.line_height = crate::style::relative::text_style_leading(
                        index as u8,
                        column,
                        self.document_style.font_size,
                    );
                    style
                })
                .collect()
        });
        starts.get(i)
    }
    fn style_starts(&self, idx: usize) -> impl Iterator<Item = &StyleProps> {
        let state = self.start_state(idx);
        let named = self.text_style_start(idx, true);
        let mut after = 0;
        std::iter::from_fn(move || {
            after = k::ks_tree_first_start(state, named.is_some(), after).unwrap();
            match after {
                0 => None,
                1 => Some(&*HEADER_START),
                2 => Some(&*TAB_BAR_START),
                3 => Some(&*SEGMENTED_START),
                4 => named,
                5 => Some(&*WEB_CONTROL_START),
                6 => Some(&*WEB_BUTTON_START),
                7 => Some(&*WEB_PROJECTED_BUTTON_START),
                8..=10 => Some(&NEUTRAL_CONTROL_STARTS[after as usize - 8]),
                _ => unreachable!(),
            }
        })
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
                let flags = k::ks_tree_option(
                    control,
                    is_option_node(self.kind(i), props),
                    value.is_some(),
                    props.bool(PropId::Disabled).unwrap_or(false),
                )
                .unwrap();
                if flags == 0 {
                    return None;
                }
                let label = option_label(props.str(PropId::Text).unwrap_or(""));
                let value = if flags & 2 != 0 {
                    value.unwrap().to_owned()
                } else {
                    label.clone()
                };
                Some(Choice {
                    view: child,
                    value,
                    label,
                    disabled: flags & 4 != 0,
                })
            })
            .collect()
    }
    pub fn env_with_root_insets(&self) -> Env {
        let mut env = self.env.clone();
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
