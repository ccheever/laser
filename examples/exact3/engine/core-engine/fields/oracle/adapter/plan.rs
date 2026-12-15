fn fields_bindings_of(plan: &exact_plan::Plan, node: &exact_plan::NodesRow) -> [u64; 4] {
    use exact_plan::{BindingKind, Opcode, StrId};
    use exact_schema::StyleId;
    let mut out = [0; 4];
    for id in node.bindings.iter() {
        let b = plan.binding(id);
        let token = fields_bindings::ce_fields_binding(
            b.kind == BindingKind::Prop,
            b.kind == BindingKind::Style,
            b.id as u32,
            PropId::Type as u32,
            PropId::SemanticTag as u32,
            StyleId::FieldSizing as u32,
            StyleId::Cursor as u32,
            plan.code(b.expr),
            Opcode::Str as u8,
            Opcode::Return as u8,
        )
        .unwrap();
        let text = if token >> 32 == 7 {
            plan.str(StrId(token as u32))
        } else {
            ""
        };
        assert_eq!(
            fields_bindings::ce_fields_bind_step(token, text.as_bytes(), &mut out).unwrap(),
            0
        );
    }
    out
}
fn fields_section(plan: &exact_plan::Plan, id: u32) -> bool {
    use exact_plan::{ArmsId, NodesId, StrId};
    let mut cursor = (1u64 << 32) | u64::from(id);
    loop {
        let phase = (cursor >> 40) as u32;
        let i = cursor as u32;
        let (region, tag, list, parent, arm) = match (cursor >> 32) & 255 {
            0 => return false,
            3 => return true,
            1 => {
                let n = plan.node(NodesId(i));
                let tag = fields_bindings_of(plan, &n)[1]
                    .checked_sub(1)
                    .map_or("", |s| plan.str(StrId(s as u32)));
                (
                    false,
                    tag,
                    n.node_type == NodeType::List as u8,
                    n.parent,
                    n.arm,
                )
            }
            2 => {
                let r = plan.region(plan.arm(ArmsId(i)).region);
                (true, "", false, r.parent, r.arm)
            }
            _ => unreachable!(),
        };
        cursor = fields_bindings::ce_fields_section_step(
            phase,
            region,
            tag.as_bytes(),
            list,
            parent.is_some(),
            parent.map_or(0, |id| id.0),
            arm.is_some(),
            arm.map_or(0, |id| id.0),
        )
        .unwrap();
    }
}
impl<const SELECT: u32> Sites<SELECT> {
    fn fields_declared(&self, id: exact_plan::NodesId) -> Option<(Kind, Site)> {
        use exact_plan::{EventKind, StrId};
        let plan = &self.plan;
        let node = plan.node(id);
        let binding = fields_bindings_of(plan, &node);
        let axes = self
            .clips
            .map_or([false; 2], |unit| (unit.axes)(plan, &node));
        let events: Vec<_> = node
            .handlers
            .iter()
            .map(|h| plan.handler(h).event as u32)
            .collect();
        let bits = fields_bindings::ce_fields_site_facts(
            node.parent.is_some(),
            node.arm.is_some(),
            axes[0],
            axes[1],
            node.node_type == NodeType::TextInput as u8,
            binding[2] != 0,
            &events,
            EventKind::Press as u32,
        )
        .unwrap();
        let site = Site {
            declaration: id.0,
            node_type: node.node_type,
            control: binding[0].checked_sub(1).map(|s| StrId(s as u32)),
            clips: bits & 2 != 0,
            root: bits & 1 != 0,
            press: bits & 8 != 0,
            #[cfg(exact_native)]
            content_sizing: bits & 4 != 0,
            placeholder_colour: None,
        };
        // Classification belongs to publication.rs in the projection group.
        Self::kind(plan, site, None, self.hidden_text).ok()
    }
}

impl Keyed {
    // Other projection code can mutate the public indexes between calls.
    // Lend their lower bounds, including nonmatching successors. K decides
    // membership in each index before a previous payload can be consumed.
    fn fields_candidates(&self, node: u32) -> (Option<(u64, u32)>, bool) {
        let member = |id: u32| {
            let candidate = [1, u64::from(id) << 32, 0, 0];
            fields_bindings::ce_keyed_holds(&candidate, node).unwrap()
        };
        let previous = self
            .nodes
            .range(node..)
            .next()
            .filter(|(id, _)| member(**id))
            .map(|(_, value)| *value);
        let back = self
            .backs
            .range(node..)
            .next()
            .is_some_and(|id| member(*id));
        (previous, back)
    }

    fn fields_apply(
        &mut self,
        node: u32,
        walked: bool,
        back: bool,
        key: Option<u64>,
        outlet: Option<u32>,
    ) {
        let (previous, was_back) = self.fields_candidates(node);
        let members = previous.map_or(0, |(k, _)| self.by_key[&k].len() as u32);
        let (old, old_outlet) = previous.unwrap_or_default();
        let mut patch = [0; 4];
        assert_eq!(
            fields_bindings::ce_fields_keyed_patch(
                node,
                walked,
                back,
                was_back,
                previous.is_some(),
                old,
                old_outlet,
                members,
                key.is_some(),
                key.unwrap_or_default(),
                outlet.is_some(),
                outlet.unwrap_or_default(),
                &mut patch
            )
            .unwrap(),
            0
        );
        let [op, remove, insert, dest] = patch;
        if op & 1 != 0 {
            self.backs.insert(node);
        }
        if op & 2 != 0 {
            self.nodes.remove(&node);
            self.by_key.get_mut(&remove).unwrap().remove(&node);
        }
        if op & 4 != 0 {
            self.by_key.remove(&remove);
        }
        if op & 8 != 0 {
            self.nodes.insert(node, (insert, dest as u32));
            self.by_key.entry(insert).or_default().insert(node);
        }
    }
}
