use super::*;
use exact_core::scene_delta::StringProperty;
use exact_core::SlotId;
use routes_k as k;

#[derive(Default)]
pub(super) struct DialogState {
    state: k::CeRoutesFlight,
    ids: Vec<u64>,
    names: Names,
    pending: Vec<u64>,
    flight: Vec<u64>,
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
    fn release(&mut self, open: bool) -> bool {
        let mask = k::ce_routes_release_dialog(open, &mut self.state).unwrap();
        if mask & 1 != 0 {
            self.names = Names::default();
            self.ids.clear();
        }
        if mask & 2 != 0 {
            self.pending.clear();
        }
        if mask & 4 != 0 {
            self.flight.clear();
        }
        if mask & 8 != 0 {
            self.presented.clear();
        }
        mask != 0
    }
    pub(super) fn clear_open(&mut self) {
        self.release(true);
    }
    pub(super) fn discard_replay(&mut self) -> bool {
        self.release(false)
    }
    fn count(&self, op: u32) -> u64 {
        k::ce_routes_dialog_count(&self.state, op).unwrap()
    }
    fn receive(
        &mut self,
        ok: bool,
        shown: Acknowledgement,
        emit: bool,
    ) -> Option<Vec<DialogCommand>> {
        let mut dst = vec![
            0;
            if emit {
                self.state.bound.count as usize
            } else {
                0
            }
        ];
        match k::ce_routes_receive(
            ok,
            emit,
            shown.session,
            shown.revision,
            shown.generation,
            &self.flight,
            &mut dst,
            &mut self.state,
        )
        .unwrap()
        {
            0 => None,
            1 => Some(Vec::new()),
            2 => Some(unpack(dst)),
            _ => unreachable!(),
        }
    }
}

// Intern handles only for this reader epoch. Position zero denotes a missing loan.
#[derive(Default)]
struct Loan {
    names: Names,
    offsets: Vec<k::CeRoutesSlot>,
    slots: Vec<SlotId>,
    children: Vec<u32>,
    rows: Vec<u32>,
}
impl Loan {
    fn pos(&self, slot: SlotId) -> u32 {
        k::ce_routes_slot(&self.offsets, slot.slot, slot.generation).unwrap()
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
        names: Names,
    ) -> Loan {
        let session = self.session.as_ref().unwrap();
        let reader = session.reader();
        let mut loan = Loan {
            names,
            ..Loan::default()
        };
        for i in 0..reader.len() {
            if let Some(row) = reader.node_at(i) {
                loan.slots.push(row.id);
                loan.offsets.push(k::CeRoutesSlot {
                    slot: row.id.slot,
                    generation: row.id.generation,
                    position: 0,
                });
            }
        }
        k::ce_routes_map_slots(&mut loan.offsets).unwrap();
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
            let id = if top.is_some() {
                row.properties
                    .string(StringProperty::Id)
                    .map_or(0, |s| s.with_str(|s| loan.names.name(s)))
            } else {
                row.properties
                    .owned(StringProperty::Id)
                    .ok()
                    .flatten()
                    .map_or(0, |s| loan.names.name(&s))
            };
            let mut matching = 0;
            let mut back = 0;
            let held = numbers.held(slot);
            let current = reader.number(slot);
            let number = k::ce_routes_dialog_number(
                held.is_some(),
                current.is_some(),
                held.unwrap_or_default(),
                current.unwrap_or_default(),
            )
            .unwrap();
            let mut flags = (number >> 32) as u32;
            if let Some(want) = top {
                use exact_core_plan::vocab::PropId;
                let nav = row.properties.string(StringProperty::NavigationKey);
                matching = nav.as_ref().is_some_and(|s| {
                    s.with_str(|s| k::ce_routes_top_key(want, s.as_bytes()).unwrap())
                }) as u32;
                back = row
                    .properties
                    .owned(StringProperty::NavigationBack)
                    .ok()
                    .flatten()
                    .map_or(0, |s| {
                        k::ce_routes_back_label(loan.names.name(&s), s.len() as _).unwrap()
                    });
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
            loan.rows
                .extend([start, len, parent, id, matching, back, flags, number as u32]);
        }
        loan
    }
    pub fn select_dialog_commands(&mut self) -> Result<bool, String> {
        let actions = k::ce_routes_select_dialog(
            exact_core_plan::dialog_commands_required(&self.plan),
            self.window.app.is_some(),
            self.session.is_some(),
            &mut self.view.dialogs.state,
        )
        .unwrap();

        if actions & 2 != 0 {
            self.select_declared_back_guards()
        }
        if actions & 4 != 0 {
            self.session
                .as_mut()
                .unwrap()
                .set_validate_dialog_commands(true)
        }
        Ok(self.view.dialogs.state.selected)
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
        if k::ce_select_dialog_commands(
            self.view.dialogs.state.selected,
            true,
            self.session.is_some(),
        )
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
        if !self.view.dialogs.state.selected {
            return;
        }
        let Some(session) = self.session.as_mut() else {
            return;
        };
        let commands = session
            .drain_matching_commands(|name| k::ce_routes_command(name.as_bytes()).unwrap() != 0);
        for (name, args) in commands {
            if let Some(s) = args.first().and_then(exact_plan::Value::as_str) {
                let d = &mut self.view.dialogs;
                let id = d.names.name(s);
                d.ids.resize(d.state.names as usize + 1, 0);
                assert!(
                    k::ce_routes_enqueue_dialog(name.as_bytes(), id, &mut d.state, &mut d.ids)
                        .unwrap()
                );
            }
        }
    }
    pub(super) fn resolve_dialog_commands(
        &mut self,
        staged: Option<&exact_core::scene_names::NodeNumbers>,
    ) {
        if !self.view.dialogs.state.selected {
            return;
        }
        self.collect_dialog_commands();
        let d = &mut self.view.dialogs;
        if !k::ce_routes_need_reader(self.session.is_some(), &mut d.state).unwrap() {
            if d.state.names == 0 {
                d.names = Names::default();
            }
            return;
        }
        let names = core::mem::take(&mut d.names);
        let loan = self.dialog_reader(staged, None, names);
        let roots: Vec<_> = self.view.sites.roots.iter().map(|&s| loan.pos(s)).collect();
        let d = &mut self.view.dialogs;
        let n = d.state.names as usize;
        d.pending.resize(d.state.pending as usize + n, 0);
        assert!(k::ce_routes_dispatch(
            &loan.rows,
            &loan.children,
            &roots,
            &d.presented,
            &mut loan.stack(),
            &mut d.ids,
            &mut vec![0; n],
            &mut d.pending,
            &mut d.state
        )
        .unwrap());
    }
    pub fn take_companion_dialog_commands(&mut self) -> Vec<DialogCommand> {
        self.resolve_dialog_commands(None);
        let d = &mut self.view.dialogs;
        let mut dst = vec![0; d.state.pending as usize];
        assert!(
            k::ce_routes_deliver(false, false, 0, 0, 0, &d.pending, &mut dst, &mut d.state)
                .unwrap()
        );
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
        k::ce_routes_showing(&d.state, &d.ids, &d.pending, &d.flight).unwrap()
    }
    pub(super) fn bind_dialog_revision(&mut self, rev: Option<&Revision>) {
        let d = &mut self.view.dialogs;
        let (session, revision, generation) = rev
            .map(|r| (r.header.session, r.header.revision, r.header.generation))
            .unwrap_or_default();
        d.flight
            .resize(d.state.bound.count.max(d.state.pending) as usize, 0);
        assert!(k::ce_routes_deliver(
            true,
            rev.is_some(),
            session,
            revision,
            generation,
            &d.pending,
            &mut d.flight,
            &mut d.state
        )
        .unwrap());
    }
    pub(super) fn clear_dialog_flight(&mut self, shown: Acknowledgement) {
        self.view.dialogs.receive(true, shown, false);
    }
    fn guard_response(&self) -> Option<(u32, Loan)> {
        let session = self.session.as_ref()?;
        let (routes, value) = session.route()?;
        let top = route_top(&routes.router(value)?)?.id;
        let loan = self.dialog_reader(None, Some(top), Names::default());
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
        let pos = |n| self.view.numbers.id(n).map_or(0, |slot| match loan.pos(slot) {
            0 => u32::MAX,
            position => position,
        });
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
        d.receive(verdict == Verdict::Accepted, shown, true)
            .ok_or(verdict)
    }
    fn set_presented_dialogs(&mut self, open: &[Node]) {
        let mut dst = vec![0; open.len()];
        assert!(k::ce_set_presented_dialogs(open, &mut dst).unwrap());
        self.view.dialogs.presented = dst;
    }
}
