use crate::{census::Census, k, mode_facts::*, plan::Plan};
use exact_plan::{ArmsId, BindingsId, BindingsRow, Code, NodesId, NodesRow, Value};

fn bytes(mut f: impl FnMut(&mut [u8]) -> Result<i64, k::LaserError>) -> Result<Vec<u8>, i64> {
    let mut buf = vec![0; 256];
    loop {
        match f(&mut buf).unwrap() {
            -1 => buf.resize(buf.len().checked_mul(2).unwrap(), 0),
            e if e < 0 => return Err(e),
            n => {
                buf.truncate(n as usize);
                return Ok(buf);
            }
        }
    }
}
fn string(v: Vec<u8>) -> String {
    String::from_utf8(v).unwrap()
}
fn text(f: impl FnMut(&mut [u8]) -> Result<i64, k::LaserError>) -> String {
    string(bytes(f).unwrap())
}
fn blob(data: &mut Vec<u8>, s: &str) {
    data.extend((s.len() as u32).to_le_bytes());
    data.extend(s.as_bytes());
}
fn existing(index: u32) -> Option<u32> {
    (index != u32::MAX).then_some(index)
}
fn axis_count(p: &Plan) -> u32 {
    p.axes.len() as u32
}

pub(crate) mod window_mode {
    use super::*;
    use exact_plan::{HandlersId, StrId};
    pub(crate) fn enabled(p: &Plan) -> bool {
        k::web_modes_enabled(crate::commands::selected(p).window as u32).unwrap()
    }
    pub(crate) fn argument(p: &Plan) -> &'static str {
        match text(|dst| k::web_modes_argument(enabled(p) as u32, dst)).as_str() {
            "mode" => "mode",
            "" => "",
            _ => unreachable!(),
        }
    }
    pub(crate) fn initial(p: &Plan, r: &exact_core_engine::DevStyleSnapshot) -> String {
        let data = pairs(r.modes());
        text(|dst| k::web_modes_initial(enabled(p) as u32, &data, dst))
    }
    pub(crate) fn attribute(words: &str) -> String {
        text(|dst| k::web_modes_attribute(words.as_bytes(), dst))
    }
    pub(crate) fn floating_pins(p: &Plan) -> bool {
        k::web_modes_floating(enabled(p) as u32, axis_count(p)).unwrap()
    }
    pub(crate) fn varies<T>(p: &Plan, pins: &[T]) -> bool {
        k::web_modes_varies(enabled(p) as u32, axis_count(p), pins.len() as u32).unwrap()
    }
    pub(crate) fn managed_pins(p: &Plan) -> bool {
        *p.facts.window_pins.get_or_init(|| {
            let facts: Vec<u8> = p
                .handlers
                .iter()
                .map(|h| {
                    let ops = crate::active::walk(p, vec![p.action(h.action).body]);
                    let codes: Vec<_> = ops.iter().map(|i| i.op as u8).collect();
                    k::web_modes_handler(&codes).unwrap() as u8
                })
                .collect();
            k::web_modes_managed(
                enabled(p) as u32,
                axis_count(p),
                mode::changing(p) as u32,
                effects(p),
                &facts,
            )
            .unwrap()
        })
    }
    fn simple(p: &Plan) -> u32 {
        k::web_modes_final(
            axis_count(p),
            p.facts.development as u32,
            effects(p),
            managed_pins(p) as u32,
        )
        .unwrap() as u32
    }
    pub(crate) fn setter(p: &Plan, a: &str, v: &str) -> String {
        let data = axes(p);
        let js = text(|dst| k::web_modes_setter(&data, simple(p), a.as_bytes(), v.as_bytes(), dst));
        if k::web_modes_dynamic(js.as_bytes()).unwrap() {
            p.facts.dynamic_setter.set(true);
        }
        js
    }
    pub(crate) fn runtime(p: &Plan, initial: &str, c: &Census, pins: bool) -> String {
        let data = axes(p);
        text(|dst| {
            k::web_window_mode_emit(
                &data,
                enabled(p) as u32,
                simple(p),
                p.facts.dynamic_setter.get() as u32,
                pins as u32,
                c.fragment.is_some() as u32,
                c.development as u32,
                initial.as_bytes(),
                dst,
            )
        })
    }
    pub(crate) fn turn(p: &Plan, source: String, pins: bool) -> Result<String, String> {
        bytes(|dst| {
            k::web_modes_turn(
                enabled(p) as u32,
                simple(p),
                pins as u32,
                crate::resource::sources::platforms(p) as u32,
                source.as_bytes(),
                dst,
            )
        })
        .map(string)
        .map_err(|e| text(|dst| k::web_modes_turn_error((-4 - e) as u32, dst)))
    }
    pub(crate) fn bare(p: &Plan) -> Option<u32> {
        if !k::web_modes_candidate(
            axis_count(p),
            p.router.is_some() as u32,
            p.handlers.len() as u32,
            p.regions.len() as u32,
            crate::resource::ordinary_live(p) as u32,
            k::web_modes_any(
                &p.bindings
                    .iter()
                    .map(|b| mode::pin(&b) as u8)
                    .collect::<Vec<_>>(),
            )
            .unwrap() as u32,
        )
        .unwrap()
        {
            return None;
        }
        let h = p.handler(HandlersId(0));
        let counts: Vec<_> = p.nodes.iter().map(|n| n.handlers.len).collect();
        let site = existing(k::web_modes_target(h.event as u32, h.args.len, &counts).unwrap())?;
        let tag = crate::projection::nodes::plan_element(p, &p.node(NodesId(site)))
            .ok()?
            .0;
        let ops: Vec<_> = exact_plan::bytecode::instructions(p.code(p.action(h.action).body))
            .map(Result::unwrap)
            .flat_map(|i| [i.op as u32, i.args[0] as u32, i.args[1] as u32])
            .collect();
        let mut ids = [0; 3];
        if !k::web_modes_press(tag.as_bytes(), &ops, &mut ids).unwrap() {
            return None;
        }
        let arg = |i: usize| p.str(StrId(ids[i])).as_bytes();
        let flags: Vec<_> = mode::ink_reach(p)
            .ok()?
            .iter()
            .map(|i| i.reads as u8)
            .collect();
        let ink = k::web_modes_any(&flags).unwrap();
        existing(k::web_modes_bare(&axes(p), arg(2), arg(0), arg(1), ink as u32).unwrap())
    }
    pub(crate) fn bare_script(p: &Plan, tuple: u32, initial: &str) -> String {
        let data = axes(p);
        let outside = crate::control::admission::outside(p);
        let js = text(|dst| {
            k::web_modes_bare_script(&data, tuple, initial.as_bytes(), outside as u32, dst)
        });
        if k::web_modes_writer(js.len() as u32, outside as u32).unwrap() {
            crate::control::admission::writer();
        }
        js
    }
}
pub(crate) mod mode {
    use super::*;
    use crate::{
        expr::{finite, Scope},
        lowering,
        projection::styles,
    };
    use exact_kernel_style::{StyleId, StyleProps};
    use exact_plan_kernel_helpers::bridge;
    pub(crate) type Tuples = std::collections::BTreeSet<u32>;
    type Pin = (Option<ArmsId>, Code);
    pub(crate) fn pin(b: &BindingsRow) -> bool {
        k::web_modes_pin(b.kind as u32, b.id.into()).unwrap()
    }
    fn literal(p: &Plan, c: Code) -> Option<String> {
        let e = lowering::lower(p, c).ok()?;
        let s = match e.value {
            lowering::Expr::Text(s) => Some(s),
            _ => None,
        };
        k::web_modes_literal_text(s.is_some() as u32, e.writes.len() as u32)
            .unwrap()
            .then_some(s)
            .flatten()
    }
    pub(crate) fn changing(p: &Plan) -> bool {
        *p.facts.changing_mode.get_or_init(|| {
            let facts: Vec<_> = p
                .bindings
                .iter()
                .filter(pin)
                .map(|b| literal(p, b.expr).is_some() as u8)
                .collect();
            k::web_modes_changing(&facts).unwrap()
        })
    }
    pub(crate) fn retained(p: &Plan) -> bool {
        k::web_modes_retained(changing(p) as u32, window_mode::enabled(p) as u32).unwrap()
    }
    fn links(p: &Plan) -> Vec<u32> {
        p.arms
            .iter()
            .flat_map(|a| {
                let r = p.region(a.region);
                [
                    r.parent.map_or(u32::MAX, |x| x.0),
                    r.arm.map_or(u32::MAX, |x| x.0),
                ]
            })
            .collect()
    }
    pub(crate) fn parent(p: &Plan, n: &NodesRow) -> Option<NodesId> {
        existing(
            k::web_modes_parent(
                n.parent.map_or(u32::MAX, |x| x.0),
                n.arm.map_or(u32::MAX, |x| x.0),
                &links(p),
            )
            .unwrap(),
        )
        .map(NodesId)
    }
    fn binding(b: BindingsRow) -> [u32; 2] {
        [b.kind as u32, b.id.into()]
    }
    pub(crate) fn style_binding(p: &Plan, node: &NodesRow, id: StyleId) -> Option<BindingsId> {
        let rows: Vec<_> = node
            .bindings
            .iter()
            .flat_map(|i| binding(p.binding(i)))
            .collect();
        existing(k::web_modes_style_binding(&rows, id as u32).unwrap())
            .map(|i| BindingsId(node.bindings.start + i))
    }
    pub(crate) fn style(p: &Plan, node: &NodesRow, id: StyleId) -> Option<BindingsRow> {
        style_binding(p, node, id).map(|i| p.binding(i))
    }
    pub(crate) fn has_pin(p: &Plan, id: NodesId) -> bool {
        style_binding(p, &p.node(id), StyleId::Mode).is_some()
    }
    fn chain(p: &Plan, id: NodesId) -> Vec<Pin> {
        let nodes: Vec<_> = p
            .nodes
            .iter()
            .flat_map(|n| {
                [
                    n.parent.map_or(u32::MAX, |x| x.0),
                    n.arm.map_or(u32::MAX, |x| x.0),
                    n.bindings.start,
                    n.bindings.len,
                ]
            })
            .collect();
        let rows: Vec<_> = p.bindings.iter().flat_map(binding).collect();
        let mut v = vec![0; rows.len()];
        let n = k::web_modes_chain(&nodes, &links(p), &rows, id.0, &mut v).unwrap();
        v[..n as usize]
            .chunks_exact(2)
            .map(|r| (existing(r[0]).map(ArmsId), p.binding(BindingsId(r[1])).expr))
            .collect()
    }
    pub(crate) fn fixed_pin(p: &Plan, id: NodesId) -> bool {
        let flags: Vec<_> = chain(p, id)
            .iter()
            .map(|&(_, c)| literal(p, c).is_some() as u8)
            .collect();
        k::web_modes_fixed(&flags).unwrap()
    }
    pub(crate) fn folded(p: &Plan, id: NodesId) -> Option<u32> {
        let pins = chain(p, id);
        let mut literals = Vec::new();
        for &(_, c) in &pins {
            match literal(p, c) {
                Some(s) => blob(&mut literals, &s),
                None => literals.extend(u32::MAX.to_le_bytes()),
            }
        }
        existing(
            k::web_modes_folded(
                &axes(p),
                &literals,
                window_mode::enabled(p) as u32,
                pins.len() as u32,
                &mut vec![0; 2 * p.axes.len()],
            )
            .unwrap(),
        )
    }
    // The upper word is the kernel helper's overflow flag, never a length.
    fn tuple_count(data: &[u8]) -> usize {
        u32::try_from(k::kh_tuples(data).unwrap()).expect("validated tuple count") as usize
    }
    pub(crate) fn control_tuples(p: &Plan, id: NodesId) -> Tuples {
        let data = axes(p);
        let fixed = folded(p, id);
        let count = fixed.map_or_else(|| tuple_count(&data), |_| 1);
        let mut v = vec![0; count];
        let n = k::web_modes_control(&data, fixed.unwrap_or(u32::MAX), &mut v).unwrap();
        v[..n as usize].iter().copied().collect()
    }
    pub(crate) fn attached(p: &Plan, id: NodesId) -> bool {
        let node = p.node(id);
        let parent = node.parent;
        k::web_modes_attached(
            has_pin(p, id) as u32,
            parent.is_some() as u32,
            parent.is_some_and(|x| has_pin(p, x)) as u32,
            parent.map_or(0, |x| p.children(Some(x), p.node(x).arm).1.len() as u32),
            parent.and_then(|x| folded(p, x)).unwrap_or(u32::MAX),
            crate::active::events::form(p, &node) as u32,
        )
        .unwrap()
    }
    pub(crate) fn attached_children(p: &Plan, id: NodesId) -> Vec<NodesId> {
        let nodes: Vec<_> = p
            .nodes_at(Some(id), p.node(id).arm)
            .map(|(i, _)| i as u32)
            .collect();
        let flags: Vec<_> = nodes
            .iter()
            .map(|&i| attached(p, NodesId(i)) as u8)
            .collect();
        let mut dest = vec![0; nodes.len()];
        let n = k::web_modes_children(has_pin(p, id) as u32, &nodes, &flags, &mut dest).unwrap();
        dest[..n as usize].iter().copied().map(NodesId).collect()
    }
    pub(crate) fn inputs(p: &Plan, id: NodesId) -> Vec<Code> {
        let children: Vec<_> = attached_children(p, id).iter().map(|x| x.0).collect();
        let mut sites = vec![0; children.len() + 1];
        let n = k::web_modes_inputs(
            id.0,
            has_pin(p, id) as u32,
            attached(p, id) as u32,
            &children,
            &mut sites,
        )
        .unwrap();
        sites[..n as usize]
            .iter()
            .flat_map(|&i| chain(p, NodesId(i)))
            .map(|(_, c)| c)
            .collect()
    }
    pub(crate) fn paint(node: &str, tuple: &str, guard: &str) -> String {
        text(|dst| k::web_modes_paint(node.as_bytes(), tuple.as_bytes(), guard.as_bytes(), dst))
    }
    pub(crate) fn child_runtime(window: bool) -> String {
        text(|dst| k::web_modes_child_runtime(window as u32, dst))
    }
    pub(crate) fn words(p: &Plan, tuple: u32) -> Vec<String> {
        let data = axes(p);
        text(|dst| k::web_modes_words(&data, tuple, dst))
            .split_terminator(' ')
            .map(str::to_owned)
            .collect()
    }
    pub(crate) fn compose(
        p: &Plan,
        id: NodesId,
        scope: &Scope,
    ) -> Result<(String, Tuples), String> {
        let pins = chain(p, id);
        let mut frames = vec![0; pins.len() * 3];
        for frame in frames.chunks_exact_mut(3) {
            frame[2] = 2;
        }
        let mut values = Vec::new();
        let mut pool = Vec::new();
        let plan = axes(p);
        let n = tuple_count(&plan);
        let mut digits = vec![0; 2 * p.axes.len()];
        let mut supplied = 0;
        let mut error = None;
        let mut data = loop {
            let outcome = bytes(|dst| {
                k::web_modes_compose(
                    &plan,
                    window_mode::enabled(p) as u32,
                    &frames,
                    &pool,
                    &values,
                    &mut digits,
                    dst,
                )
            });
            match outcome {
                Ok(data) => break data,
                Err(-4) => return Err(text(k::web_modes_invalid)),
                Err(-6) => return Err(error.expect("the rejected expression has a diagnostic")),
                Err(-5) => {}
                Err(other) => panic!("invalid frame table {other}"),
            }
            let (arm, code) = pins[supplied];
            let mut visited = String::new();
            let printed = scope.owner(p, arm).and_then(|owner| {
                finite(p, code, &owner, &mut |v| {
                    let ordinal = u32::try_from(values.len() / 2).unwrap();
                    let marker = text(|dst| k::web_modes_callback(0, ordinal, dst));
                    visited.push_str(&marker);
                    values.push(u32::try_from(pool.len()).unwrap());
                    if let Some(s) = v.as_str() {
                        values.push(u32::try_from(s.len()).unwrap());
                        pool.extend(s.bytes());
                    } else {
                        values.push(u32::MAX);
                    }
                    Ok(marker)
                })
            });
            let (js, kind) = match printed {
                Ok((js, traps)) => (js, traps as u32),
                Err(e) => {
                    error = Some(e);
                    (visited, 3)
                }
            };
            frames[supplied * 3..supplied * 3 + 3].copy_from_slice(&[
                u32::try_from(pool.len()).unwrap(),
                u32::try_from(js.len()).unwrap(),
                kind,
            ]);
            pool.extend(js.bytes());
            supplied += 1;
        };
        let js = string(data.split_off(n));
        Ok((
            js,
            data.iter()
                .enumerate()
                .filter(|(_, flag)| **flag != 0)
                .map(|(i, _)| i as u32)
                .collect(),
        ))
    }
    fn message(style: &str, value: &str, reason: &str, shape: bool) -> String {
        text(|dst| {
            k::web_modes_message(
                style.as_bytes(),
                value.as_bytes(),
                reason.as_bytes(),
                shape as u32,
                dst,
            )
        })
    }
    pub(crate) fn read(
        p: &Plan,
        b: &BindingsRow,
        v: &Value,
        tuple: u32,
    ) -> Result<(StyleProps, Vec<Box<str>>), String> {
        let mut style = StyleProps::default();
        let unset = bridge::unsets(b.id, v) as u32;
        let request = |step| k::web_mode_read(b.id.into(), unset, step).unwrap();
        if request(0) == 0 {
            return Ok((style, Vec::new()));
        }
        let old = bridge::set_tuple(tuple);
        let (r, names) = exact_kernel_style::style::theme::recorded(|| {
            for step in 0.. {
                let id = request(step);
                if id == 0 {
                    break;
                }
                bridge::set_binding_style(
                    &mut style,
                    &BindingsRow {
                        id: (id - 1) as u16,
                        ..*b
                    },
                    v,
                    p,
                )?;
            }
            Ok(())
        });
        bridge::set_tuple(old);
        r.map(|_| (style, names)).map_err(|e| {
            let (kind, detail, row, name, reason, payload) = error_fields(&e, &v.text());
            text(|dst| {
                k::web_modes_bridge(
                    kind,
                    detail,
                    row,
                    name.as_bytes(),
                    reason.as_bytes(),
                    &payload,
                    dst,
                )
            })
        })
    }
    #[derive(Clone, Default)]
    pub(crate) struct Ink {
        pub reads: bool,
        pub pin: bool,
        pub carries: bool,
        pub resets: bool,
        pub slots: Tuples,
    }
    fn names(p: &Plan) -> Vec<u8> {
        let mut data = Vec::new();
        for row in p.theme.iter() {
            blob(&mut data, p.str(row.name));
        }
        data
    }
    pub(crate) fn ink_reach(p: &Plan) -> Result<Vec<Ink>, String> {
        let n = p.nodes.len();
        let mut result = vec![Ink::default(); n];
        if !k::web_modes_start_ink(p.theme.len() as u32, n as u32).unwrap() {
            return Ok(result);
        }
        let table = names(p);
        let scope = |arm: Option<ArmsId>| arm.map_or_else(Scope::default, |a| Scope::at_arm(p, a));
        let parents: Vec<_> = p
            .nodes
            .iter()
            .map(|node| parent(p, &node).map_or(u32::MAX, |i| i.0))
            .collect();
        let mut colors = vec![255; n];
        let mut flags = vec![0; n];
        let mut sites = vec![0; n];
        for (i, node) in p.nodes.iter().enumerate() {
            let pin = style(p, &node, StyleId::Mode).is_some();
            let scheme = style(p, &node, StyleId::ColorScheme).is_some();
            let included = crate::regions::included(p, node.parent, node.arm);
            while let Some(next) = existing(
                k::web_modes_pending(
                    i as u32,
                    pin as u32,
                    scheme as u32,
                    included as u32,
                    &parents,
                    &colors,
                )
                .unwrap(),
            ) {
                let j = next as usize;
                colors[j] = 0;
                let ancestor = p.node(NodesId(next));
                if let Some(b) = style(p, &ancestor, StyleId::TextColor) {
                    colors[j] = 1;
                    let _ = finite(p, b.expr, &scope(ancestor.arm), &mut |v| {
                        for name in read(p, &b, v, 0)?.1 {
                            let token = k::web_modes_token(&table, name.as_bytes()).unwrap();
                            let slices = p.theme.get(token as usize).map_or(0, |r| r.slices.len);
                            colors[j] = k::web_modes_ink_token(colors[j].into(), token, slices)
                                .unwrap() as u8;
                        }
                        Ok(text(|dst| k::web_modes_callback(1, 0, dst)))
                    });
                }
            }
            let count = k::web_modes_ink_reach(
                i as u32,
                pin as u32,
                scheme as u32,
                included as u32,
                &parents,
                &colors,
                &mut flags,
                &mut sites,
            )
            .unwrap();
            if flags[i] & 2 != 0 {
                let (_, slots) = compose(p, NodesId(i as u32), &scope(node.arm))?;
                let fresh: Vec<_> = slots.into_iter().collect();
                for &id in &sites[..count as usize] {
                    let current = &mut result[id as usize].slots;
                    let old: Vec<_> = current.iter().copied().collect();
                    let mut merged = vec![0; old.len() + fresh.len()];
                    let used = k::web_modes_union(&old, &fresh, &mut merged).unwrap();
                    *current = merged[..used as usize].iter().copied().collect();
                }
            }
        }
        for (ink, f) in result.iter_mut().zip(flags) {
            ink.reads = f & 1 != 0;
            ink.pin = f & 2 != 0;
            ink.carries = f & 4 != 0;
            ink.resets = f & 8 != 0;
        }
        Ok(result)
    }
    impl Ink {
        pub(crate) fn color(
            &self,
            p: &Plan,
            ink: &str,
            css: String,
            owner: Option<(&BindingsRow, &Value)>,
        ) -> Result<String, String> {
            let bits = self.reads as u32 | (self.carries as u32) << 2 | (self.resets as u32) << 3;
            let kind =
                k::web_modes_color_kind(bits, owner.is_some() as u32, css.as_bytes()).unwrap();
            let mut slots = Vec::new();
            if matches!(kind, 2 | 3) {
                for &t in &self.slots {
                    slots.extend(t.to_le_bytes());
                    if let Some((b, v)) = owner {
                        let (style, _) = read(p, b, v, t)?;
                        blob(
                            &mut slots,
                            &styles::value(&style, StyleId::TextColor, styles::Printer::Color, p)?,
                        );
                    } else {
                        blob(&mut slots, "")
                    }
                }
            }
            bytes(|dst| {
                k::web_modes_color(
                    bits,
                    owner.is_some() as u32,
                    ink.as_bytes(),
                    css.as_bytes(),
                    &slots,
                    dst,
                )
            })
            .map(string)
            .map_err(|e| {
                assert_eq!(e, -4);
                text(k::web_modes_color_error)
            })
        }
    }
    fn apply(c: &mut Census, fields: &str, token: usize, check: bool) -> Result<String, ()> {
        let mut parts = fields.split('\0');
        let text = parts.next().unwrap();
        while let Some(selector) = parts.next() {
            let rule = parts.next().unwrap();
            let old = c
                .mode_css
                .insert((selector.to_string(), token), rule.to_string());
            if check
                && old
                    .is_some_and(|s| k::web_modes_conflict(s.as_bytes(), rule.as_bytes()).unwrap())
            {
                return Err(());
            }
        }
        Ok(text.to_string())
    }
    pub(crate) fn boundary_ink(
        p: &Plan,
        tuples: &Tuples,
        ink: &str,
        fallback: &str,
        c: &mut Census,
    ) -> String {
        let data = axes(p);
        let ts: Vec<_> = tuples.iter().flat_map(|t| t.to_le_bytes()).collect();
        let rows =
            text(|dst| k::web_modes_boundary(&data, ink.as_bytes(), fallback.as_bytes(), &ts, dst));
        c.ink_order = crate::k::LAYER;
        apply(c, &rows, p.theme.len(), false).unwrap()
    }
    pub(crate) struct Declaration {
        pub text: String,
        pub root_height: bool,
        pub paired: bool,
    }
    pub(crate) fn leaf(
        p: &Plan,
        b: &BindingsRow,
        v: &Value,
        tuples: &Tuples,
        c: &mut Census,
    ) -> Result<(Declaration, bool), String> {
        let mut it = tuples.iter();
        let t = *it.next().expect("a style has a tuple");
        let id = StyleId::from_bit(b.id.into()).expect("validated style");
        let failure = |prior, name: &str, error: String| {
            text(|dst| {
                k::web_modes_leaf_error(
                    prior,
                    id.name().as_bytes(),
                    name.as_bytes(),
                    error.as_bytes(),
                    dst,
                )
            })
        };
        let insets = |previous: bool| {
            k::web_modes_leaf_insets(previous as u32, p.facts.local_insets.get() as u32).unwrap()
        };
        let (first, reads) = read(p, b, v, t).map_err(|e| failure(0, "", e))?;
        let mut arms = Vec::new();
        let shape = |s: &StyleProps| {
            let flags = styles::root_value(s) as u32
                | (styles::paired_shadow(s) as u32) << 1
                | (styles::paired_value(s.get(id)) as u32) << 2;
            (flags, s.box_shadow.shadows().len() as u32)
        };
        let (initial, shadows) = shape(&first);
        let step = |seen, flags, count| {
            k::web_modes_leaf_step(
                reads.len() as u32,
                tuples.len() as u32,
                seen,
                initial,
                shadows,
                flags,
                count,
            )
            .unwrap()
        };
        let mut push = |t: u32, s: &StyleProps, flags: u32, count: u32| -> Result<(), String> {
            arms.extend(t.to_le_bytes());
            arms.extend(flags.to_le_bytes());
            arms.extend(count.to_le_bytes());
            blob(&mut arms, &styles::declaration(s, id, p)?);
            Ok(())
        };
        let name = reads.first().map_or("", |s| s.as_ref());
        push(t, &first, initial, shadows).map_err(|e| failure(0, name, e))?;
        c.local_insets = insets(c.local_insets);
        let refusal = || message(id.name(), name, "", true);
        let mut seen = 1;
        let mut request = step(seen, initial, shadows);
        while request == 2 {
            let t = *it.next().expect("requested tuple");
            let (other, _) = read(p, b, v, t).map_err(|e| failure(seen, name, e))?;
            let (flags, count) = shape(&other);
            seen += 1;
            request = step(seen, flags, count);
            if request == 3 {
                return Err(refusal());
            }
            push(t, &other, flags, count).map_err(|e| failure(seen - 1, name, e))?;
        }
        assert!(request <= 1);
        c.local_insets = insets(c.local_insets);
        let token = k::web_modes_token(&names(p), name.as_bytes()).unwrap();
        let mut values = Vec::new();
        if let Some(row) = p.theme.get(token as usize) {
            for i in row.slices.iter() {
                values.extend(p.theme_slices[i.0 as usize].value.0.to_le_bytes());
            }
        }
        let data = axes(p);
        let rows = bytes(|dst| {
            k::web_modes_leaf(
                &data,
                styles::css_name(id).as_bytes(),
                c.fragment_mode.as_deref().unwrap_or("").as_bytes(),
                &values,
                &arms,
                token,
                c.literal_window.is_some() as u32,
                c.fragment_mode.is_some() as u32,
                window_mode::enabled(p) as u32,
                dst,
            )
        })
        .map_err(|_| refusal())?;
        let flags = rows[0];
        let text = apply(
            c,
            std::str::from_utf8(&rows[1..]).unwrap(),
            token as usize,
            true,
        )
        .map_err(|_| refusal())?;
        Ok((
            Declaration {
                text,
                root_height: flags & 1 != 0,
                paired: flags & 4 != 0,
            },
            request == 1,
        ))
    }
}
