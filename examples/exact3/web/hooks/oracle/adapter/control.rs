use crate::control_emission::{AUDIT, intern, literal, transfer, write};
use crate::hook_ffi::ffi as k;
fn pack(flags: &[bool]) -> u32 {
    flags.iter().rev().fold(0, |m, &b| m << 1 | u32::from(b))
}
fn emit(op: u32, mask: u64, mode: u32, a: &str, b: &str, ids: &[u32]) -> String {
    if k::web_hooks_writer(op, mask, mode).unwrap() {
        admission::writer()
    }
    if a.len() > transfer::WINDOW || b.len() > transfer::WINDOW {
        if op == 0 {
            return transfer::textarea(a);
        }
        // The caller supplies verbatim writer fields. Preserve empty
        // arguments and the exact short expression tested by op 5.
        let x: &[u8] = if a.is_empty() { b"" } else { b"\x01" };
        let y: &[u8] = if b.is_empty() { b"" } else { b"\x02" };
        let layout = write(|d| k::web_control_emit(op, mask, mode, x, y, ids, d)).unwrap();
        return transfer::expand(&layout, a, b);
    }
    write(|d| k::web_control_emit(op, mask, mode, a.as_bytes(), b.as_bytes(), ids, d)).unwrap()
}
pub(crate) fn textarea_markup(html: &mut String, value: Option<&str>) {
    html.push_str(&emit(0, 0, 0, value.unwrap_or_default(), "", &[]))
}
pub(crate) fn drain_button(button: &str, action: &str) -> String {
    emit(6, 0, 0, button, action, &[])
}
pub(crate) fn cold_doors(
    html: &mut String,
    cold: ColdControls,
    unread: &[u32],
    active: bool,
    retain_focus: bool,
) {
    *html = emit(
        1,
        cold.mask(),
        pack(&[active, retain_focus]),
        html,
        "",
        unread,
    )
}
impl ColdControls {
    pub fn actions(self) -> bool {
        k::web_hooks_actions(self.mask()).unwrap()
    }
    pub fn ordered(self) -> bool {
        k::web_hooks_ordered(self.mask()).unwrap()
    }
    pub fn activation(self) -> String {
        emit(3, self.mask(), 0, "", "", &[])
    }
    pub fn bind_action(self, plan: &Plan, shaped: bool) -> String {
        let f = self.mask();
        if k::web_hooks_writer(2, f, 0).unwrap() {
            admission::writer()
        }
        let extended: Vec<_> = plan
            .handlers
            .iter()
            .map(|h| crate::active::events::extended(h.event) as u8)
            .collect();
        let multiple = crate::active::events::multiple(plan);
        write(|d| k::web_hooks_action(f, shaped, multiple, &extended, d)).unwrap()
    }
}
pub(crate) fn retain_focus(plan: &Plan) -> bool {
    let mut sites = Vec::new();
    for (site, node) in plan.nodes.iter().enumerate() {
        let Some(binding) = props::binding(plan, site, PropId::RetainFocus) else {
            sites.push(0);
            continue;
        };
        let mut selection = Plan::new(plan);
        selection
            .facts
            .route_arms
            .clone_from(&plan.facts.route_arms);
        let scope = props::site_scope(&selection, node.parent, node.arm);
        let reachable = crate::focus::reachable(&selection, site);
        let tag = match crate::expr::constant(&selection, binding.expr, &scope) {
            Some(exact_plan::Value::Bool(value)) => value as u8,
            None => 2,
            Some(_) => 3,
        };
        sites.push(tag << 1 | reachable as u8);
    }
    k::web_hooks_retain_focus(&sites).unwrap()
}
pub(crate) fn row_kind(plan: &Plan, site: usize, node: &exact_plan::NodesRow) -> u8 {
    k::web_hooks_row_kind(needs_control(plan, site, node), managed_text(plan, node)).unwrap()
}
pub(crate) fn readonly(plan: &Plan, site: usize, node: &exact_plan::NodesRow) -> bool {
    k::web_hooks_readonly(
        node.node_type == NodeType::TextInput as u8,
        bound_value(plan, node),
        reads_control(plan, node),
        props::has_prop(plan, site, PropId::Editable),
        crate::projection::nodes::controlled(plan),
        crate::list_window::contains_node(plan, node),
    )
    .unwrap()
}
impl Hooks {
    pub(crate) fn for_plan(
        plan: &Plan,
        lowered: &Plan,
        retired_events: bool,
        fragment: bool,
    ) -> Self {
        let attrs: Vec<_> = (0..plan.nodes.len())
            .map(|i| {
                pack(&[
                    props::has_prop(plan, i, PropId::Disabled),
                    props::has_prop(plan, i, PropId::Inert),
                ]) as u8
            })
            .collect();
        let routed = plan.router.is_some();
        let shape = admission::for_plan(plan);
        let document = pack(&[
            crate::projection::nodes::controlled(plan),
            retired_events,
            plan.facts.development,
            routed,
            fragment,
            crate::commands::enabled(plan),
            admission::outside(plan),
            !shape.frozen.is_empty(),
            plan.facts.tx_split,
        ]);
        let fields: Vec<_> = shape
            .fields
            .keys()
            .map(|i| u32::try_from(*i).unwrap())
            .collect();
        let mut offsets = vec![0];
        let mut pool = vec![];
        for value in plan.strings.iter() {
            pool.extend_from_slice(value.as_bytes());
            offsets.push(u32::try_from(pool.len()).unwrap());
        }
        let (mut sites, mut view, mut bindings) = (vec![], vec![], vec![]);
        for (site, node) in plan.view_nodes() {
            let facts = pack(&[
                crate::regions::included(plan, node.parent, node.arm),
                needs_control(plan, site, &node),
                managed_text(plan, &node),
                textarea(plan, &node),
                bound_value(plan, &node),
                facts::unconditional(plan, &node),
                facts::listened(lowered, &node),
                props::has_prop(plan, site, PropId::Value),
                editable(plan, site),
            ]);
            let name = view.len();
            view.extend_from_slice(
                props::literal(plan, site, PropId::Type)
                    .as_deref()
                    .unwrap_or_default()
                    .as_bytes(),
            );
            let events = view.len();
            view.extend(node.handlers.iter().map(|id| match plan.handler(id).event {
                Input => 1,
                Change => 2,
                Submit => 3,
                Press => 4,
                _ => 0,
            }));
            let start = bindings.len();
            for id in node.bindings.iter() {
                let b = plan.binding(id);
                bindings.extend([props::dataset(&b) as u32, b.expr.offset, b.expr.len]);
            }
            sites.push(facts);
            sites.extend(
                [
                    name,
                    events - name,
                    events,
                    view.len() - events,
                    start,
                    bindings.len() - start,
                ]
                .map(|n| u32::try_from(n).unwrap()),
            );
        }
        let mut result = [0; 3];
        let mut targets = write(|d| {
            k::web_hooks_project(
                document,
                &attrs,
                &sites,
                &view,
                &bindings,
                &plan.code,
                &offsets,
                &pool,
                &fields,
                &mut result,
                d,
            )
        })
        .unwrap();
        let mut h = Self::unpack(result[0]);
        use text::Reader::*;
        h.reader = match result[1] & 255 {
            0 => Some(Single),
            1 => Some(Multi((result[1] >> 8) as usize)),
            2 => Some(Either((result[1] >> 8) as usize)),
            3 => Some(Absent),
            4 => Some(Mixed),
            5 => None,
            _ => unreachable!(),
        };
        h.gesture_keys = targets.split_off(result[2] as usize);
        h.gesture_targets = targets;
        h
    }
    pub(crate) fn boot_turn(
        &self,
        js: &mut String,
        development: bool,
        platform: bool,
        presses: bool,
    ) {
        js.push_str(&emit(
            4,
            self.mask(),
            pack(&[development, platform, presses]),
            "",
            "",
            &[],
        ))
    }
    pub(crate) fn finish_adoption(&self, js: &mut String, presses: bool, refused: &str) {
        js.push_str(&emit(5, self.mask(), presses as u32, refused, "", &[]))
    }
    pub(crate) fn event_dispatch(&self) -> Option<bool> {
        match k::web_hooks_dispatch(self.mask()).unwrap() {
            0 => None,
            1 => Some(false),
            2 => Some(true),
            _ => unreachable!(),
        }
    }
    pub(crate) fn activates_early(&self) -> bool {
        k::web_hooks_early(self.mask()).unwrap()
    }
    pub(crate) fn restores_at_startup(&self) -> bool {
        k::web_hooks_restores(self.mask()).unwrap()
    }
    pub(crate) fn activation(&self) -> Result<String, String> {
        self.activation_body(true)
    }
    fn activation_body(&self, adopting: bool) -> Result<String, String> {
        Ok(emit(8, self.mask(), adopting as u32, "", "", &[]))
    }
    pub(crate) fn retire(&self) -> &'static str {
        intern(emit(7, self.mask(), 0, "", "", &[]))
    }
    pub(crate) fn bootstrap(&self, startup: bool, choices: bool) -> Result<String, String> {
        Ok(emit(
            9,
            self.mask(),
            pack(&[startup, choices]),
            &self.gesture_targets,
            &self.gesture_keys,
            self.text_node.as_slice(),
        ))
    }
    pub(crate) fn rows(&self, retire: &str, conditional: bool) -> RowHooks {
        let m = self.mask();
        if k::web_hooks_writer(10, m, 0).unwrap() {
            admission::writer()
        }
        let (head, tail) = transfer::split(retire);
        let mut meta = [0; 13];
        let reader = self.control_reader();
        let bytes = write(|d| {
            k::web_hooks_row_batch(m, reader, conditional as u8, head.as_bytes(), &mut meta, d)
        })
        .unwrap();
        let part = |i: usize| bytes[meta[i] as usize..meta[i + 1] as usize].to_owned();
        let flags = meta[9];
        let mut retirement = part(7);
        transfer::copy(tail, &mut retirement);
        RowHooks {
            attrs: part(0),
            record: part(1),
            binding: part(2),
            rebind: (meta[11] != 0).then(|| part(3)),
            listeners: part(4),
            press: intern(part(5)),
            click: intern(part(6)),
            retire: retirement,
            retired_events: flags & 2048 != 0,
            control_dispatch: match meta[10] {
                0 => None,
                1 => Some(false),
                2 => Some(true),
                _ => unreachable!(),
            },
            ordered: flags & 16384 != 0,
            control_drop: flags & 8 != 0,
            stable_focus: flags & 4096 != 0,
            text_input: meta[12] != 0,
            ..RowHooks::default()
        }
    }
}
pub(crate) fn activate(plan: &Plan, page: &mut crate::projection::Page) -> Result<(), String> {
    let h = page.control_hooks.as_ref();
    let f = h.map_or(0, Hooks::mask);
    if k::web_hooks_writer(8, f, 1).unwrap() {
        admission::writer()
    }
    let ranges = page
        .activation_view
        .iter_mut()
        .chain(page.region_edits.iter_mut().map(|e| e.hook_range()));
    let mut spans: Vec<_> = ranges
        .flat_map(|r| [r.start as u64, r.end as u64])
        .collect();
    let mut meta = [0; 4];
    let controlled = crate::projection::nodes::controlled(plan);
    let (head, tail) = transfer::split(&page.activation);
    let mut text = match write(|d| {
        k::web_hooks_patch(
            h.is_some(),
            controlled,
            page.rebind_controls,
            f,
            crate::expr::SCRIPT_START.len() as u32,
            head.as_bytes(),
            &mut spans,
            &mut meta,
            d,
        )
    }) {
        Ok(text) => text,
        Err(-4) => return Err(literal(10, false).to_owned()),
        Err(e) => panic!("activation refused {e}"),
    };
    if meta[0] == 0 {
        return Ok(());
    }
    let ranges = page
        .activation_view
        .iter_mut()
        .chain(page.region_edits.iter_mut().map(|e| e.hook_range()));
    for (r, pair) in ranges.zip(spans.chunks_exact(2)) {
        *r = pair[0] as usize..pair[1] as usize
    }
    if meta[0] == 2 {
        let continuing = text.split_off(meta[3] as usize);
        let start = meta[1] as usize;
        page.region_edits.push(crate::regions::Edit::at(
            start,
            &text[start..meta[2] as usize],
            Some(continuing),
        ));
    }
    transfer::copy(tail, &mut text);
    page.activation = text;
    Ok(())
}
