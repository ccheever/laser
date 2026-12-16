#[derive(Clone, Debug, Default)]
struct Cascade {
    rows: Vec<k::KsTreeRow>,
    colors: k::KsColorTable,
    tags: Vec<u32>,
    payloads: Vec<u64>,
}

fn color_input(c: ColorValue) -> k::KsPackedColor {
    use crate::Color;
    let (tag, a, b, d, alpha) = match c {
        ColorValue::Fixed(Color(v)) => (0, v, 0, 0, 0),
        ColorValue::LightDark(Color(x), Color(y)) => (1, x, y, 0, 0),
        ColorValue::Role(i) => (2, i.into(), 0, 0, 0),
        ColorValue::Platform(i) => (3, i.into(), 0, 0, 0),
        ColorValue::Wide(i) => (4, i.into(), 0, 0, 0),
        ColorValue::Moving([x, y, z], alpha) => {
            (5, x as u16 as u32, y as u16 as u32, z as u16 as u32, alpha.into())
        }
        ColorValue::Profiled(i) => (6, i.into(), 0, 0, 0),
    };
    k::ks_color_pack(tag, a, b, d, alpha).unwrap()
}

impl Cascade {
    fn ink(&self, source: u64) -> ColorValue {
        use crate::Color;
        let c = k::ks_tree_ink(source, self.colors, &self.tags, &self.payloads).unwrap();
        let v = c.bits;
        match c.tag {
            0 => ColorValue::Fixed(Color(v as u32)),
            1 => ColorValue::LightDark(Color(v as u32), Color((v >> 32) as u32)),
            2 => ColorValue::Role(v as u8),
            3 => ColorValue::Platform(v as u16),
            4 => ColorValue::Wide(v as u16),
            5 => ColorValue::Moving([v as i16, (v >> 16) as i16, (v >> 32) as i16], (v >> 48) as u8),
            6 => ColorValue::Profiled(v as u16),
            _ => unreachable!(),
        }
    }
}

impl StyleTree {
    fn project(&mut self, idx: usize) {
        let n = &self.nodes[idx];
        let style = &n.style;
        let get = |id| n.props.str(id).unwrap_or("").as_bytes();
        let text = match style.relative.get(StyleId::FontSize) {
            Some((Unit::TextStyle(id), _)) => u32::from(id),
            _ => u32::MAX,
        };
        let kind = self.kind(idx);
        let control = self.control_tag(idx);
        let store = &mut self.cascade;
        if idx == store.rows.len() {
            store.rows.push(k::KsTreeRow::default());
            store.tags.push(0);
            store.payloads.push(0);
        }
        assert!(k::ks_tree_project(
            idx.try_into().unwrap(), kind as u32, style.appearance as u32, control,
            get(PropId::SemanticTag), get(PropId::AccessibilityRole),
            n.props.get(PropId::NavigationKey).is_some(),
            n.props.get(PropId::AccessibilityControls).is_some(),
            n.props.bool(PropId::FontShorthand).unwrap_or(false),
            text, TEXT_STYLES.len() as u32, &style.mask.words, &style.written.words,
            color_input(style.text_color), &mut store.rows, &mut store.colors,
            &mut store.tags, &mut store.payloads,
        ).unwrap());
    }

    fn parent_idx(&self, idx: usize) -> Option<usize> {
        self.graph.parent(idx)
    }

    fn resolve(&self, idx: usize, id: StyleId, mode: u32, column: Column) -> u64 {
        k::ks_tree_resolve(
            idx.try_into().unwrap(), id.bit(), mode, column as u32, id.inherited(),
            self.document_style.mask.has(id), &self.cascade.rows,
            &self.graph.records, &self.graph.index, &self.graph.edges,
        ).unwrap()
    }

    fn inherited_source(&self, idx: usize, id: StyleId) -> Option<usize> {
        let v = self.resolve(idx, id, 0, metrics::column());
        match v >> 32 {
            0 => None,
            1 => Some(v as u32 as usize),
            _ => unreachable!(),
        }
    }
    fn computed_source(&self, idx: usize, id: StyleId) -> &StyleProps {
        let column = metrics::column();
        let v = self.resolve(idx, id, 1, column);
        self.carrier((v >> 32) as u32, v as u32, column)
    }
    fn carrier(&self, tag: u32, key: u32, column: Column) -> &StyleProps {
        match tag {
            1 => &self.nodes[key as usize].style,
            2 => platform(key),
            3 => self.text_style_rows(key as u8, column).unwrap(),
            4 => &self.document_style,
            _ => unreachable!(),
        }
    }
    fn says(&self, idx: usize, id: StyleId) -> bool {
        self.resolve(idx, id, 2, metrics::column()) >> 32 == 5
    }
}

impl StyleNodeRef<'_> {
    fn compose(&self, rows: StyleMask) -> StyleProps {
        let mut out = self.style.clone();
        let tree = self.tree;
        let column = metrics::column();
        let mut data = [0; 520];
        let plan = k::ks_tree_compose(
            self.idx.try_into().unwrap(), column as u32, &rows.words,
            &StyleMask::INHERITED.words, &out.mask.words, &tree.document_style.mask.words,
            &tree.cascade.rows, &tree.graph.records, &tree.graph.index, &tree.graph.edges,
            &mut data,
        ).unwrap();
        assert_eq!(plan.width, 256);
        let mut first = 0;
        for _ in 0..plan.count {
            let item = k::ks_tree_plan_next(plan, &data, first).unwrap();
            let src = tree.carrier(item.tag, item.bits as u32, column);
            let mut selected = StyleMask::EMPTY;
            assert!(k::ks_tree_transfer(item.payload, &src.mask.words, &mut selected.words).unwrap());
            out.copy_rows(src, selected);
            first = item.payload + 1;
        }
        out
    }
}
