use crate::control_emission::{intern, literal, write, AUDIT};
use crate::hook_ffi::ffi as k;
fn pack(flags: &[bool]) -> u32 {
    flags.iter().rev().fold(0, |m, &b| m << 1 | u32::from(b))
}
fn emit(op: u32, mask: u64, mode: u32, a: &str, b: &str, ids: &[u32]) -> String {
    if k::web_hooks_writer(op, mask, mode).unwrap() {
        admission::writer()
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
        let multiple = crate::active::events::multiple(plan);
        let extended = plan
            .handlers
            .iter()
            .any(|h| crate::active::events::extended(h.event));
        emit(
            2,
            self.mask(),
            pack(&[shaped, multiple, extended]),
            "",
            "",
            &[],
        )
    }
}
pub(crate) fn retain_focus(plan: &Plan) -> bool {
    let mut sites = Vec::new();
    for (site, node) in plan.nodes.iter().enumerate() {
        let Some(binding) = props::binding(plan, site, PropId::RetainFocus) else {
            continue;
        };
        let mut selection = Plan::new(plan);
        selection
            .facts
            .route_arms
            .clone_from(&plan.facts.route_arms);
        let scope = props::site_scope(&selection, node.parent, node.arm);
        let reachable = crate::focus::reachable(&selection, site);
        let enabled = crate::expr::constant(&selection, binding.expr, &scope)
            != Some(exact_plan::Value::Bool(false));
        sites.push(pack(&[reachable, enabled]) as u8);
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
        let initial = k::web_hooks_initial(
            crate::projection::nodes::controlled(plan),
            retired_events,
            plan.facts.development,
            routed,
            fragment,
            crate::commands::enabled(plan),
            admission::outside(plan),
            !shape.frozen.is_empty(),
            &attrs,
        )
        .unwrap();
        let fields: Vec<_> = shape
            .fields
            .keys()
            .map(|i| u32::try_from(*i).unwrap())
            .collect();
        let mut nodes = vec![];
        for (site, node) in plan.view_nodes() {
            if !plan.facts.tx_split && !crate::regions::included(plan, node.parent, node.arm) {
                continue;
            }
            let kind = row_kind(plan, site, &node);
            let mut props = textarea(plan, &node) as u32;
            let mut events = vec![];
            if kind != 0 {
                let ty = props::literal(plan, site, PropId::Type);
                let tag = k::web_hooks_type(ty.as_deref().unwrap_or_default().as_bytes()).unwrap();
                let slider = node
                    .bindings
                    .iter()
                    .map(|id| plan.binding(id))
                    .filter(props::dataset)
                    .any(|b| {
                        exact_plan::bytecode::instructions(plan.code(b.expr))
                            .flatten()
                            .any(|op| {
                                op.op == exact_plan::Opcode::Str
                                    && k::web_hooks_slider(
                                        plan.str(exact_plan::StrId(op.args[0] as u32)).as_bytes(),
                                    )
                                    .unwrap()
                            })
                    });
                props |= u32::try_from(tag).unwrap()
                    | pack(&[
                        false,
                        bound_value(plan, &node),
                        false,
                        facts::unconditional(plan, &node),
                        facts::listened(lowered, &node),
                        false,
                        false,
                        false,
                        false,
                        props::has_prop(plan, site, PropId::Value),
                        editable(plan, site),
                        false,
                        slider,
                    ]);
                events.extend(node.handlers.iter().map(|id| match plan.handler(id).event {
                    Input => 1,
                    Change => 2,
                    Submit => 3,
                    Press => 4,
                    _ => 0,
                }));
            }
            let info = k::web_hooks_events_word(&events).unwrap();
            nodes.extend([
                kind as u32,
                props | info as u32,
                events.len() as u32,
                (info >> 32) as u32,
            ]);
        }
        let mut result = [0; 2];
        assert_eq!(
            k::web_control_hooks(initial, &nodes, &mut result).unwrap(),
            2
        );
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
        if h.routed {
            h.gesture_targets = write(|d| k::web_hooks_gestures(false, &fields, d)).unwrap();
            h.gesture_keys = write(|d| k::web_hooks_gestures(true, &fields, d)).unwrap();
        }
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
        let flags = k::web_hooks_row_flags(m, conditional as u8).unwrap();
        let part = |i| {
            write(|d| k::web_hooks_rows(m, self.control_reader(), i, retire.as_bytes(), d)).unwrap()
        };
        let rebind = part(3);
        RowHooks {
            attrs: part(0),
            record: part(1),
            binding: part(2),
            rebind: (!rebind.is_empty()).then_some(rebind),
            listeners: part(4),
            press: intern(part(5)),
            click: intern(part(6)),
            retire: part(7),
            retired_events: flags & 2048 != 0,
            control_dispatch: self.event_dispatch(),
            ordered: flags & 16384 != 0,
            control_drop: flags & 8 != 0,
            stable_focus: flags & 4096 != 0,
            text_input: flags & 1026 == 1026,
            ..RowHooks::default()
        }
    }
}
pub(crate) fn activate(plan: &Plan, page: &mut crate::projection::Page) -> Result<(), String> {
    let h = page.control_hooks.as_ref();
    let activation = h.map(Hooks::activation).transpose()?.unwrap_or_default();
    let start = crate::expr::SCRIPT_START.len();
    let mut draft = vec![0; page.activation.len() + activation.len()];
    let status = k::web_hooks_activate(
        h.is_some(),
        crate::projection::nodes::controlled(plan),
        page.rebind_controls,
        start as u32,
        page.activation.as_bytes(),
        activation.as_bytes(),
        &mut draft,
    )
    .unwrap();
    match status {
        -4 => return Err(literal(10, false).to_owned()),
        0 => return Ok(()),
        1 | 2 => {}
        _ => panic!("activation refused {status}"),
    }
    let continuing = if status == 2 {
        Some(h.unwrap().activation_body(false)?)
    } else {
        None
    };
    page.shift_activation_view(activation.len());
    if let Some(body) = continuing {
        page.region_edits
            .push(crate::regions::Edit::at(start, &activation, Some(body)));
    }
    page.activation = String::from_utf8(draft).unwrap();
    Ok(())
}
