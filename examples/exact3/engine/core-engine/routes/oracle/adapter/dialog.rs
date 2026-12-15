use super::*;
use exact_core::scene_delta::StringProperty;
use exact_core::SlotId;
use routes_k as k;
use std::collections::BTreeMap;

#[derive(Default)]
pub(super) struct DialogState {
    pub(super) selected: bool,
    ids: Vec<(u32, String)>,
    pending: Vec<u64>,
    flight: Option<(Acknowledgement, Vec<u64>)>,
    pub(super) presented: Vec<Node>,
}

fn unpack(words: Vec<u64>) -> Vec<DialogCommand> {
    words
        .into_iter()
        .map(|word| DialogCommand {
            target: word as u32,
            action: match word >> 32 {
                3 => DialogAction::ShowModal,
                4 => DialogAction::Close,
                _ => unreachable!(),
            },
        })
        .collect()
}

impl DialogState {
    fn release(&mut self, mask: u32) {
        if mask & 1 != 0 {
            self.ids.clear()
        }
        if mask & 2 != 0 {
            self.pending.clear()
        }
        if mask & 4 != 0 {
            self.flight = None
        }
        if mask & 8 != 0 {
            self.presented.clear()
        }
    }
    pub(super) fn clear_open(&mut self) {
        self.release(k::ce_routes_clear_open().unwrap())
    }
    pub(super) fn discard_replay(&mut self) -> bool {
        let mask = k::ce_routes_discard_replay(self.selected).unwrap();
        self.release(mask);
        mask != 0
    }
    fn count(&self, op: u32) -> u64 {
        k::ce_routes_pending(
            self.selected,
            self.ids.len() as _,
            self.pending.len() as _,
            op,
        )
        .unwrap()
    }
    fn acknowledge(&self, ok: bool, shown: Acknowledgement) -> u32 {
        let other = self.flight.as_ref().map_or(shown, |p| p.0);
        k::ce_acknowledge_dialogs(
            ok,
            self.flight.is_some(),
            shown.session,
            shown.revision,
            shown.generation,
            other.session,
            other.revision,
            other.generation,
        )
        .unwrap()
    }
}

// Intern handles only for this reader epoch. Position zero denotes a missing loan.
#[derive(Default)]
struct Loan {
    names: BTreeMap<String, u32>,
    offsets: BTreeMap<SlotId, u32>,
    slots: Vec<SlotId>,
    children: Vec<u32>,
    rows: Vec<u32>,
}
impl Loan {
    fn name(&mut self, s: &str) -> u32 {
        let n = self.names.len() as u32 + 1;
        *self.names.entry(s.to_owned()).or_insert(n)
    }
    fn pos(&self, slot: SlotId) -> u32 {
        self.offsets.get(&slot).copied().unwrap_or_default()
    }
    fn stack(&self) -> Vec<u32> {
        vec![0; self.children.len() + self.slots.len() + 1]
    }
}

impl<const DATA: bool, const EDITS: bool, const ROUTES: bool, const SELECT: u32>
    CoreEngine<DATA, EDITS, ROUTES, SELECT>
where
    Self: DataPath,
{
    fn dialog_reader(
        &self,
        staged: Option<&exact_core::scene_names::NodeNumbers>,
        top: Option<u64>,
    ) -> Loan {
        let session = self.session.as_ref().unwrap();
        let reader = session.reader();
        let mut loan = Loan::default();
        for i in 0..reader.len() {
            if let Some(row) = reader.node_at(i) {
                loan.slots.push(row.id);
                loan.offsets.insert(row.id, loan.slots.len() as u32);
            }
        }
        let key = top.map(|n| n.to_string());
        let numbers = staged.unwrap_or(&self.view.numbers);
        for i in 0..loan.slots.len() {
            let slot = loan.slots[i];
            let row = reader.get(slot).unwrap();
            let start = loan.children.len() as u32;
            let order = reader.child_order(slot);
            for j in 0..order.len() {
                if let Some(id) = order.get(j) {
                    let pos = loan.pos(id);
                    if pos != 0 {
                        loan.children.push(pos)
                    }
                }
            }
            let len = loan.children.len() as u32 - start;
            let parent = row.layout.and_then(|l| l.parent).map_or(0, |p| loan.pos(p));
            let id = if key.is_some() {
                row.properties
                    .string(StringProperty::Id)
                    .map_or(0, |s| s.with_str(|s| loan.name(s)))
            } else {
                row.properties
                    .owned(StringProperty::Id)
                    .ok()
                    .flatten()
                    .map_or(0, |s| loan.name(&s))
            };
            let mut matching = 0;
            let mut back = 0;
            let number = numbers.held(slot).or_else(|| reader.number(slot));
            let mut flags = (number.is_some() as u32) << 6;
            if let Some(want) = &key {
                use exact_core_plan::vocab::PropId;
                let nav = row.properties.string(StringProperty::NavigationKey);
                matching = nav.as_ref().is_some_and(|s| *s == want.as_str()) as u32;
                back = row
                    .properties
                    .owned(StringProperty::NavigationBack)
                    .ok()
                    .flatten()
                    .filter(|s| !s.is_empty())
                    .map_or(0, |s| loan.name(&s));
                flags |= nav.is_some() as u32;
                flags |= ((row.properties.flag(PropId::Inert as u16) == Some(true)) as u32) << 1;
                flags |= (session
                    .handler(slot, exact_plan::EventKind::Press)
                    .is_some() as u32)
                    << 2;
                flags |= ((row.properties.flag(PropId::Disabled as u16) == Some(true)) as u32) << 3;
                flags |= (self.view.slot_inert(&reader, slot) as u32) << 4;
                flags |= (self.view.is_active_modal_slot(Some(&reader), slot) as u32) << 5;
            }
            loan.rows.extend([
                start,
                len,
                parent,
                id,
                matching,
                back,
                flags,
                number.unwrap_or_default(),
            ]);
        }
        loan
    }
    pub fn select_dialog_commands(&mut self) -> Result<bool, String> {
        let actions = k::ce_select_dialog_commands(
            exact_core_plan::dialog_commands_required(&self.plan),
            self.window.app.is_some(),
            self.session.is_some(),
        )
        .unwrap();
        self.view.dialogs.selected = actions & 1 != 0;
        if actions & 2 != 0 {
            self.select_declared_back_guards()
        }
        if actions & 4 != 0 {
            self.session
                .as_mut()
                .unwrap()
                .set_validate_dialog_commands(true)
        }
        Ok(self.view.dialogs.selected)
    }
    pub(super) fn select_declared_back_guards(&mut self) {
        self.view.sites.back_guards = k::ce_routes_guards(
            self.view.sites.back_guards,
            exact_core_plan::back_guards_required(&self.plan),
        )
        .unwrap();
    }
    pub(super) fn sync_dialog_open(&mut self) {
        self.view.dialogs.clear_open();
        if k::ce_select_dialog_commands(self.view.dialogs.selected, true, self.session.is_some())
            .unwrap()
            & 4
            != 0
        {
            self.session
                .as_mut()
                .unwrap()
                .set_validate_dialog_commands(true)
        }
    }
    pub(super) fn collect_dialog_commands(&mut self) {
        if !self.view.dialogs.selected {
            return;
        }
        let Some(session) = self.session.as_mut() else {
            return;
        };
        let commands = session
            .drain_matching_commands(|name| k::ce_routes_command(name.as_bytes()).unwrap() != 0);
        for (name, args) in commands {
            if let Some(s) = args.first().and_then(exact_plan::Value::as_str) {
                self.view
                    .dialogs
                    .ids
                    .push((k::ce_routes_command(name.as_bytes()).unwrap(), s.to_owned()));
            }
        }
    }
    pub(super) fn resolve_dialog_commands(
        &mut self,
        staged: Option<&exact_core::scene_names::NodeNumbers>,
    ) {
        if !self.view.dialogs.selected {
            return;
        }
        self.collect_dialog_commands();
        let ids = core::mem::take(&mut self.view.dialogs.ids);
        if ids.is_empty() || self.session.is_none() {
            return;
        }
        let mut loan = self.dialog_reader(staged, None);
        let roots: Vec<_> = self.view.sites.roots.iter().map(|&s| loan.pos(s)).collect();
        let mut cmds: Vec<_> = ids
            .into_iter()
            .map(|(a, s)| ((a as u64) << 32) | loan.name(&s) as u64)
            .collect();
        let mut found = vec![0; cmds.len()];
        assert!(k::ce_routes_lookup(
            &loan.rows,
            &loan.children,
            &roots,
            &mut loan.stack(),
            &mut cmds,
            &mut found
        )
        .unwrap());
        let d = &mut self.view.dialogs;
        let prior = d.pending.len();
        d.pending.resize(prior + cmds.len(), 0);
        let n =
            k::ce_routes_resolve(&d.presented, &cmds, &found, prior as _, &mut d.pending).unwrap();
        assert!(n as usize <= d.pending.len());
        d.pending.truncate(n as usize);
    }
    pub fn take_companion_dialog_commands(&mut self) -> Vec<DialogCommand> {
        self.resolve_dialog_commands(None);
        let loan = core::mem::take(&mut self.view.dialogs.pending);
        let mut dst = vec![0; loan.len()];
        assert!(k::ce_take_companion_dialog_commands(&loan, &mut dst).unwrap());
        unpack(dst)
    }
    pub(super) fn pending_dialog_command_count(&self) -> usize {
        self.view.dialogs.count(0) as usize
    }
    pub(super) fn has_pending_dialog_commands(&self) -> bool {
        self.view.dialogs.count(1) != 0
    }
    pub(super) fn has_resolved_dialog_commands(&self) -> bool {
        self.view.dialogs.count(2) != 0
    }
    pub fn has_pending_dialog_show(&self) -> bool {
        let d = &self.view.dialogs;
        let ids: Vec<_> = d.ids.iter().map(|p| (p.0 as u64) << 32).collect();
        k::ce_has_pending_dialog_show(&ids).unwrap()
            || k::ce_has_pending_dialog_show(&d.pending).unwrap()
            || d.flight
                .as_ref()
                .is_some_and(|p| k::ce_has_pending_dialog_show(&p.1).unwrap())
    }
    pub(super) fn bind_dialog_revision(&mut self, rev: Option<&Revision>) {
        let d = &mut self.view.dialogs;
        if k::ce_routes_bind(d.selected, rev.is_some()).unwrap() {
            let h = rev.unwrap().header;
            d.flight = Some((
                Acknowledgement::new(h.session, h.revision, h.generation),
                core::mem::take(&mut d.pending),
            ));
        }
    }
    pub(super) fn clear_dialog_flight(&mut self, shown: Acknowledgement) {
        if self.view.dialogs.acknowledge(true, shown) == 2 {
            self.view.dialogs.flight = None;
        }
    }
    fn guard_response(&self) -> Option<(u32, Loan)> {
        let session = self.session.as_ref()?;
        let (routes, value) = session.route()?;
        let top = exact_route::top(&routes.router(value)?)?.id;
        let loan = self.dialog_reader(None, Some(top));
        let entry = |id| {
            self.view
                .last
                .as_ref()?
                .tables
                .sides
                .entries
                .get(&id)
                .map(|p| p.0)
        };
        let pos = |n| self.view.numbers.id(n).map_or(0, |slot| loan.pos(slot));
        let (front, outlet) = entry(top).map_or((0, 0), |e| (pos(e.node), pos(e.outlet)));
        let detail = self
            .inspected_detail(top)
            .and_then(entry)
            .map_or(0, |e| pos(e.node));
        let code = k::ce_routes_guard(
            &loan.rows,
            &loan.children,
            front,
            outlet,
            detail,
            &mut loan.stack(),
        )
        .unwrap();
        Some((code, loan))
    }
    pub fn back_top_is_guarded(&self) -> bool {
        let guards = self.view.sites.back_guards;
        let result = if guards {
            self.guard_response().map_or(0, |p| p.0)
        } else {
            0
        };
        k::ce_back_top_is_guarded(guards, result).unwrap()
    }
    pub(super) fn dispatch_dialog_back(&mut self, writes: &mut Vec<Write>) -> Verdict {
        match self.guard_response() {
            None | Some((0, _)) => self.back(writes),
            Some((u32::MAX, _)) => Verdict::Dropped,
            Some((n, loan)) => self.deliver_action(
                loan.slots[n as usize - 1],
                exact_plan::EventKind::Press,
                None,
                writes,
            ),
        }
    }
}
impl<const DATA: bool, const EDITS: bool, const ROUTES: bool, const SELECT: u32> DialogCommands
    for CoreEngine<DATA, EDITS, ROUTES, SELECT>
where
    Self: DataPath,
{
    fn acknowledge_dialogs(
        &mut self,
        shown: Acknowledgement,
    ) -> Result<Vec<DialogCommand>, Verdict> {
        let verdict = self.acknowledge(shown);
        let d = &mut self.view.dialogs;
        match d.acknowledge(verdict == Verdict::Accepted, shown) {
            0 => Err(verdict),
            1 => Ok(Vec::new()),
            _ => Ok(unpack(d.flight.take().unwrap().1)),
        }
    }
    fn set_presented_dialogs(&mut self, open: &[Node]) {
        let mut dst = vec![0; open.len()];
        assert!(k::ce_set_presented_dialogs(open, &mut dst).unwrap());
        self.view.dialogs.presented = dst;
    }
}
