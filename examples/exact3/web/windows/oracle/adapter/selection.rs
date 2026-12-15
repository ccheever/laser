use crate::events::reach::{pack, unpack};
use crate::windows_k as k;
impl Window {
    pub fn cold_count(self, n: usize) -> usize {
        k::web_window_cold_count(
            self.pitch,
            self.port.unwrap_or_default(),
            n.try_into().unwrap(),
        )
        .unwrap() as usize
    }
    fn mask(self) -> u32 {
        k::flags(&[
            self.document,
            false,
            false,
            self.measured,
            false,
            false,
            self.pins,
            false,
            false,
            false,
            false,
            self.start,
            self.end,
            self.scroll,
            self.fragments,
            self.patch_items,
            false,
            self.fragment_children,
            self.edge_margin,
            false,
            self.lazy,
            self.recycle,
        ])
    }
    pub fn row_fields(self, plan: &Plan) -> String {
        let mixed = windows(plan).values().fold(0, |mixed, w| mixed | !w.mask());
        k::bytes("fields", |dst| {
            k::web_window_row_fields(self.mask(), mixed, self.pitch.to_bits(), dst).unwrap()
        })
    }
}
impl Selection {
    fn mask(self) -> u32 {
        let s = self;
        k::flags(&[
            s.document,
            s.element,
            s.proven,
            s.estimated,
            s.measured_document,
            s.measured_element,
            s.pins,
            s.unpinned,
            s.reach,
            s.measured_reach,
            s.measured_end,
            s.start,
            s.end,
            s.scroll,
            s.fragments,
            s.patch_items,
            s.literal_items,
            s.fragment_children,
            s.edge_margin,
            s.no_edge_margin,
            s.lazy,
            s.recycle,
            s.no_recycle,
            s.page_items_indexed.is_some(),
            s.page_items_indexed.unwrap_or(false),
        ])
    }
    fn state(&self) -> [u64; 4] {
        let (tag, a, b) = pack(self.margin);
        [self.mask() as u64, tag as u64, a, b]
    }
    fn assign(&mut self, [mask, tag, a, b]: [u64; 4]) {
        let shared = k::web_window_selection(mask as u32).unwrap();
        // One borrowed selection and at most one borrowed margin.
        let extra = k::web_window_runtime_fields(1, mask as u32, u32::from(tag != 0)).unwrap();
        assert_eq!(extra.window, 1);
        *self = Self {
            document: shared.document != 0,
            element: shared.element != 0,
            proven: extra.proven != 0,
            estimated: extra.estimated != 0,
            measured_document: shared.measured_document != 0,
            measured_element: shared.measured_element != 0,
            pins: shared.pins != 0,
            unpinned: extra.unpinned != 0,
            reach: shared.reach != 0,
            measured_reach: extra.measured_reach != 0,
            measured_end: extra.measured_end != 0,
            start: extra.start != 0,
            end: extra.end != 0,
            scroll: extra.scroll != 0,
            fragments: shared.fragments != 0,
            patch_items: extra.patch_items != 0,
            literal_items: extra.literal_items != 0,
            fragment_children: extra.fragment_children != 0,
            edge_margin: extra.edge_margin != 0,
            no_edge_margin: extra.no_edge_margin != 0,
            lazy: shared.lazy != 0,
            recycle: shared.recycle != 0,
            no_recycle: extra.no_recycle != 0,
            page_items_indexed: match extra.page_items_indexed {
                0 => None,
                1 => Some(false),
                2 => Some(true),
                _ => unreachable!(),
            },
            margin: if extra.margin == 0 {
                None
            } else {
                unpack(tag as u32, a, b)
            },
        };
    }
    pub(crate) fn include(&mut self, w: Window) {
        let (tag, a, b) = pack(w.margin);
        let mut state = self.state();
        assert!(k::web_list_window_select(&mut state, w.mask(), tag, a, b).unwrap());
        self.assign(state)
    }
    pub(crate) fn include_lazy(&mut self, w: Window) {
        let mut state = self.state();
        state[0] = k::web_window_include_lazy(self.mask(), w.mask()).unwrap() as u64;
        self.assign(state)
    }
    pub(crate) fn merge_from(&mut self, other: &Self) {
        let (tag, a, b) = pack(other.margin);
        let mut state = self.state();
        assert!(k::web_window_merge(&mut state, other.mask(), tag, a, b).unwrap());
        self.assign(state)
    }
    pub(crate) fn estimated(self) -> bool {
        k::web_window_estimated(self.mask()).unwrap()
    }
    pub(crate) fn enabled(self) -> bool {
        k::web_window_selection_enabled(self.mask()).unwrap()
    }
}

pub(crate) fn kept_ports(plan: &Plan, qualified: bool) -> Option<(bool, bool)> {
    let mut rows = Vec::new();
    for (&site, w) in windows(plan) {
        let id = NodesId(site as u32);
        let node = plan.node(id);
        rows.push(k::flags(&[
            w.measured,
            w.document,
            !crate::regions::included(plan, node.parent, node.arm),
            crate::bindings::dead_length_site(plan, &node),
            crate::resource::outlet_key(plan).is_some()
                && crate::resource::navigation_shell(plan, id),
            has_enclosing_repeat(plan, &node),
        ]) as u8);
    }
    let result = k::web_window_kept_ports(&rows, qualified).unwrap();
    (result >= 0).then_some((result & 1 != 0, result & 2 != 0))
}
pub(crate) fn route_restore(
    runtime: &str,
    keep: bool,
    doc: bool,
    split: bool,
    task: bool,
) -> Result<String, String> {
    let mut detail = [0];
    let opts = k::flags(&[keep, doc, split, task]);
    let mut failed = false;
    let text = k::bytes("restore", |dst| {
        let n = k::web_window_route_restore(runtime.as_bytes(), opts, &mut detail, dst).unwrap();
        if n == -3 {
            failed = true;
            k::web_window_route_error(detail[0], dst).unwrap()
        } else {
            n
        }
    });
    if failed {
        Err(text)
    } else {
        Ok(text)
    }
}
fn summary(plan: &Plan) -> u32 {
    let rows = plan
        .nodes
        .iter()
        .enumerate()
        .map(|(i, n)| {
            k::flags(&[
                windows(plan).contains_key(&i),
                binding(plan, &n, BindingKind::Prop, PropId::Virtualized as u16).is_some(),
                n.handlers
                    .iter()
                    .any(|h| plan.handler(h).event == EventKind::Reachend),
            ]) as u8
        })
        .collect::<Vec<_>>();
    k::web_window_summary(&rows).unwrap()
}
pub(crate) fn containment(plan: &Plan) -> bool {
    summary(plan) & 2 != 0
}
pub(crate) fn unwindowed_reach(plan: &Plan) -> bool {
    summary(plan) & 4 != 0
}
fn contains(
    plan: &Plan,
    mut node: Option<NodesId>,
    mut arm: Option<exact_plan::ArmsId>,
    stop_list: bool,
    stop_scroll: bool,
) -> bool {
    let mut rows = Vec::new();
    while node.is_some() || arm.is_some() {
        if let Some(site) = node {
            let n = plan.node(site);
            rows.push(n.node_type as u32 | ((pitch(plan, site).is_some() as u32) << 8));
            (node, arm) = (n.parent, n.arm);
        } else if let Some(id) = arm {
            let r = plan.region(plan.arm(id).region);
            (node, arm) = (r.parent, r.arm);
        }
    }
    k::web_window_contains(&rows, stop_list as u32 + stop_scroll as u32).unwrap()
}
