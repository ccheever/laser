"""Replace the selected bodies in an isolated copy. Keep test sources intact."""
from pathlib import Path
import shutil


def replace(path, start, end, code):
    text = path.read_text()
    assert text.count(start) == 1, start
    left = text.index(start)
    right = text.index(end, left)
    path.write_text(text[:left] + code + text[right:])


def install(root):
    state = root / "src/state.rs"
    directory = state.with_suffix("")
    shutil.copyfile(Path(__file__).with_name("session.rs"), directory / "port.rs")
    for name in ("action_bridge.rs", "command_bridge.rs", "publication.rs"):
        shutil.copyfile(Path(__file__).with_name(name), directory / name)
    shutil.copyfile(Path(__file__).with_name("params.rs"), directory / "params.rs")
    shutil.copyfile(Path(__file__).with_name("number_pages.rs"), directory / "number_pages.rs")
    shutil.copyfile(Path(__file__).with_name("written.rs"), directory / "written.rs")
    shutil.copyfile(Path(__file__).with_name("window.rs"), directory / "window.rs")
    replace(state, "mod mount;", "mod root_font;", "mod mount;\nmod port;\n")
    install_forward(state, directory)
    replace(state, "    anchored_sub_arenas: BTreeMap<SlotId, u32>,", "\n", "")
    replace(state, "    core: CoreSession,", "\n", "    core: CoreSession,\n    port: port::Port,")
    for name, body in [
        ("anchor_sub_arena", "self.port.anchor(3, parent, sub_arena_id).is_some()"),
        ("anchored_sub_arena", "self.port.anchor(4, parent, 0)"),
        ("unanchor_sub_arena", "self.port.anchor(5, parent, 0)"),
        ("now", "self.port.time()"),
        ("advance", """let mut msg = [0; 10];
        msg[0] = delta.to_bits();
        match self.port.call(2, &mut msg) {
            0 => (),
            3 => return Err(ActionError::NonFiniteClock),
            4 => return Err(ActionError::ClockOutOfRange),
            code => panic!("session status {code}"),
        }
        self.now_ms = f64::from_bits(msg[0]);
        if let Some(state) = self.state.as_mut() {
            state.now_ms = self.now_ms;
        }
        Ok(())"""),
    ]:
        signature, = [line for line in state.read_text().splitlines() if line.startswith(f"    pub fn {name}(")]
        replace(state, signature, "\n    }", signature + "\n        " + body)
    replace(state, "        let old = self.now_ms;\n        let sampled =", "\n        result\n", """        let mut msg = [0; 10];
        msg[0] = now.is_some() as u64;
        msg[1] = now.unwrap_or_default().to_bits();
        self.state.as_mut().ok_or(missing)?;
        assert_eq!(self.port.call(16, &mut msg), 0);
        self.state.as_mut().unwrap().now_ms = f64::from_bits(msg[0]);
        let result = turn(self);
        msg[1] = result.is_ok() as u64;
        assert_eq!(self.port.call(17, &mut msg), 0);
        self.now_ms = f64::from_bits(msg[0]);
        self.state.as_mut().unwrap().now_ms = self.now_ms;""")
    replace(directory / "boot.rs", "    if !(0. ..=MAX_CLOCK)", "\n}", """    match port::native::ffi::cp_session_launchable(now_ms.to_bits(), links.style_column.is_some()).unwrap() {
        0 => Ok(()),
        1 => Err("launch clock must fit the exact nonnegative millisecond range".into()),
        2 => Err("supply the host metric column before boot".into()),
        code => panic!("launch status {code}"),
    }""")
    mount = directory / "mount.rs"
    replace(mount, "    let mut session = Session {", "\n", """    let port = port::Port::new();
    let mut session = Session {
        port: port.clone(),""")
    replace(mount, "        journal: Vec::new(),", "\n", "        journal: port::Journal::new(port),")
    replace(state, "    mounted: Sites,\n    journal: Vec<String>,", "\n    now_ms:",
            "    mounted: Sites,\n    journal: port::Journal,")
    replace(state, "    journal: &mut Vec<String>,\n    prepared: Prepared,", "\n",
            "    journal: &mut port::Journal,")
    replace(state, "    pub fn journal(&self) -> &[String] {", "\n    }",
            "    pub fn journal(&self) -> &[String] {\n        self.journal.lines()")
    replace(mount, "    if SELECT & crate::STATEFUL == 0 || !stateful_flag {", "\n", """    if !session.port.launch(now_ms, links.style_column.is_some(), stateful_flag, SELECT) {""")
    hooks = directory / "hooks.rs"
    replace(hooks, "    pub fn journal_lines(&self) -> &[String] {", "\n    }",
            "    pub fn journal_lines(&self) -> &[String] {\n        self.journal.lines()")
    replace(hooks, "        let hooked = self.state.as_ref()", "\n    }", """        let mut msg = [0; 10];
        msg[0] = used.contains_key("stdlib.frame") as u64;
        msg[1] = used.contains_key("stdlib.measure") as u64;
        msg[2] = self.state.as_ref().is_some_and(|s| s.action_hook.is_some()) as u64;
        assert_eq!(self.port.call(15, &mut msg), 0);
        msg[0] != 0""")
    replace(directory / "actions.rs", "        let row = plan\n            .actions", "        for (id, value)", """        let maybe = plan.actions.get(id.0 as usize);
        let expected = maybe.map_or(0, |r| r.params.len as usize);
        match port::native::ffi::cp_session_preflight(
            id.0.into(), plan.actions.len() as u64, expected as u64, params.len() as u64
        ).unwrap() {
            0 => (),
            9 => return Err(ActionError::UnknownAction(id)),
            11 => return Err(ActionError::Arity {
                action: plan.str(maybe.unwrap().name).into(),
                expected,
                actual: params.len(),
            }),
            code => panic!("action status {code}"),
        }
        let row = maybe.unwrap();
""")
    replace(directory / "actions.rs", "        for (id, value) in row.params.iter().zip(params)",
            "        let writes = |plan: &Plan", "        port::check_parameters(&plan, row, params)?;\n")
    replace(directory / "turns.rs", "        if modal_group == 0", "        let snapshot = state.split_saved_styles.clone();", """        let state = self.state.as_mut();
        let prior = state.as_ref().and_then(|s| s.split_saved_styles.modal_bounds.get(&modal_group).copied());
        let (w, h) = bounds.unwrap_or_default();
        let mut msg = [
            modal_group as u64, self.plan.router.is_some() as u64, bounds.is_some() as u64,
            w.to_bits() as u64, h.to_bits() as u64, 1,
            prior.map_or(0, |(w,h)| (w as u64) << 32 | h as u64),
        ];
        match super::port::native::ffi::cp_session_bounds(state.is_some(), &mut msg).unwrap() {
            0 if msg[0] == 0 => return Ok(false),
            0 => (),
            5 => return Err(exact_core::CoreVerdict::Refused(
                exact_core::RefusalCause::Fault(exact_core::CoreFault::InvalidPlan),
            )),
            code => panic!("modal status {code}"),
        }
        let next = (msg[1] != 0).then_some(((msg[1] >> 32) as i32, msg[1] as i32));
        let state = state.unwrap();
""")
    replace(hooks, "            state.open_modals.retain(|m| m != id);", "\n        }",
            "            self.port.modal(id, true, &mut state.open_modals);")
    replace(state, "        let before = state.open_modals.len();", "\n    }",
            "        self.port.modal(id, false, &mut state.open_modals)")
    replace(mount, "            state.open_modals = terminal_reload::filter_open_modals", "\n",
            """            for id in terminal_reload::filter_open_modals(p, &seed.carry.open_modals) {
                session.port.modal(&id, true, &mut state.open_modals);
            }""")
    # The unmodified unit tests call install directly. Lend the mounted
    # state's handle to that function without changing its signature.
    replace(state, "    open_modals: Vec<String>,", "\n",
            "    open_modals: Vec<String>,\n    session_port: Option<port::Port>,")
    replace(mount, "    let mut state = State {", "\n",
            "    let mut state = State {\n        session_port: Some(session.port.clone()),")
    replace(state, '        if name == "showModal" {\n            if let Some(id)', '\n        state.commands.push',
            """        if name == "showModal" || name == "close" {
            if let Some(id) = args.first().and_then(Value::as_str) {
                state.session_port.as_ref().unwrap().modal(id, name == "showModal", &mut state.open_modals);
            }
        }""")
    replace(directory / "actions.rs", "                for (slot, value) in &state.pending_direct_slots {",
            "                let mut extra_writes", """                state.session_port.as_ref().unwrap().marked_snapshot(state, &mut slot_values);
""")
    # Leave hooks and actions outside the supported subset on their own
    # evaluation path. Both successful paths lend intents to settlement.
    replace(directory / "actions.rs", "                res\n            } else {", "                eval(state.run,", """                res
            } else if port::scalar_action(plan, state, id, params, &mut scope.writes)
                || port::value_action(plan, state, id, params, &mut scope.writes, &mut scope.commands) {
                Ok(())
            } else {
""")
    replace(state, "fn once(mut lines: Vec<String>)", "\n#[cfg(test)]", "")
    replace(mount, "    session.journal = once(journal);", "\n",
            '    let lines = session.journal.prepare(journal).map_err(|e| format!("{e:?}"))?; session.journal.extend(lines);')
    replace(directory / "settlement.rs", "            let lines = once(journal);",
            "\n            // The host journal", "            let lines = self.journal.prepare(journal)?;")
    replace(state, "    #[cfg(not(exact_core_no_std))]\n    geometry_frames:", "\n    #[cfg(", "")
    replace(state, "        hooks::eval_geometry(", "\n",
            "        self.state.session_port.as_ref().unwrap().geometry(op, args, pc)")
    replace(hooks, "            state.geometry_frames = frames;", "\n",
            "            state.session_port.as_ref().unwrap().set_frames(frames);")
    replace(hooks, "pub(super) fn eval_geometry(", "/// Seed options", "")
    replace(state, "    commands: Vec<(String, Vec<Value>)>,\n    validate_dialog_commands:", " bool,",
            "    commands: port::Commands,\n    validate_dialog_commands:")
    replace(state, "        self.state.as_ref().map_or(&[], |s| s.commands.as_slice())", "\n",
            "        self.state.as_ref().map_or(&[], |s| self.port.commands(&s.commands))")
    replace(state, "        let mut matched = Vec::new();\n        let mut kept = Vec::with_capacity(state.commands.len());",
            "\n    }", """        let answers = self.port.predicates(&mut pred);
        self.port.drain(&mut state.commands, 2, "", &answers)""")
    replace(directory / "list/feedback.rs", "                    let journal = once(journal);",
            "\n                    Ok((change, feedback, journal))",
            "                    let journal = self.journal.prepare(journal)?;")
    replace(state, "    pending_direct_slots: Vec<(SlotsId, Value)>,", "\n",
            "    pending_direct_slots: Vec<Value>,")
    replace(directory / "settlement.rs", "            if !state.pending_direct_slots.is_empty() {",
            "            let (reply, mutation_reply", """            state.session_port.as_ref().unwrap()
                .prepend_direct(&state.pending_direct_slots, &mut writes);
""")
    replace(hooks, "        for (slot, value) in writes {", "\n    }", """        for (slot, value) in writes {
            let at = self.port.set_direct(*slot, value);
            let pending = &mut state.pending_direct_slots;
            if at == pending.len() {
                pending.push(value.clone());
            } else {
                pending[at] = value.clone();
            }
        }""")
    replace(state, "        if let Some((_, value)) = state\n            .pending_direct_slots", "\n        Some(&state.graph",
            """        if let Some(value) = self.port.direct(id, &state.pending_direct_slots) {
            return Some(value);
        }""")
    replace(state, "        let graph = &self.state.graph;\n        let index = id.0 as usize;", "\n    }", """        let graph = &self.state.graph;
        let index = id.0 as usize;
        let local = graph.slots.get(index).is_some_and(|s| s.cell.is_none());
        let owner = if local { self.context.owner_slot(id.0).map(|(_, v)| v) } else { None };
        let value = if local { None } else { graph.read(index, self.changes, &mut self.reads) };
        let changed = self.changes.contains_key(&index);
        let direct = if self.state.pending_direct_slots.is_empty() { None } else {
            self.state.session_port.as_ref().unwrap().direct(id, &self.state.pending_direct_slots)
        };
        match port::slot_source(local, owner.is_some(), value.is_some(), changed, direct.is_some()) {
            1 => Ok(owner.unwrap().clone()),
            2 => Ok(value.unwrap().clone()),
            3 => Ok(direct.unwrap().clone()),
            8 => Err(Trap::Malformed { pc }),
            19 => Err(Trap::BadScope { pc, depth: 0 }),
            code => panic!("read status {code}"),
        }""")
    replace(state, "        let derived = self\n            .state\n            .derives", "            let cell = derived.slot.0 as usize;", """        let derived = self.state.derives.get(i as usize).and_then(Option::as_ref);
        let kind = match derived.map(|row| row.alias) {
            Some(None) => 0,
            Some(Some(Alias::Slot(_))) => 1,
            Some(Some(Alias::Projection(_))) => 2,
            None => 3,
        };
        let flags = port::alias_sources(i, self.deriving, kind, DATA);
        if flags == 8 { return Err(Trap::Malformed { pc }); }
        let derived = derived.unwrap();
        if flags & 1 != 0 {
            self.reads.insert(self.state.graph.clock_source() - 1);
        }
        if flags & 2 != 0 {
""")
    replace(directory / "settlement.rs", "            state.pending_direct_slots.clear();", "\n",
            """            assert_eq!(state.session_port.as_ref().unwrap().call(32, &mut [0; 10]), 0);
            state.pending_direct_slots.clear();""")
    for table, read in [
        ("slots", "self.slot(SlotsId(index))"),
        ("derives", "self.derive(exact_plan::DerivesId(index))"),
    ]:
        replace(hooks, "        let (index, _) = self\n            .plan\n            ." + table,
                "\n    }", f"""        let index = self.port.named(name,
            self.plan.{table}.iter().map(|row| (self.plan.str(row.name), row.owner.is_some())))?;
        {read}""")
    replace(hooks, "        state\n            .timers\n            .iter()", "\n    }",
            "        port::armed(&state.timers)")
    replace(state, "    change_key: Option<f64>,", "\n", "")
    handle = "state.session_port.as_ref().unwrap()"
    replace(state, "            state.change_key = key;", "\n",
            f"            {handle}.set_change(key);")
    install_timers(directory / "timers.rs", handle)
    install_sites(state, hooks)
    install_payload(state)
    install_canonical(hooks)
    install_observer(hooks)
    install_walk(hooks)
    install_order(hooks)
    install_canvas(hooks)
    install_window(directory)
    install_value_checks(directory / "settlement.rs")
    install_fold(state, directory / "settlement.rs")
    install_spend(directory / "settlement.rs")
    install_guard(directory / "settlement.rs")
    install_urls(state, directory)
    install_answers(directory)
    install_effects(directory / "settlement.rs")
    install_agenda(directory / "settlement.rs")
    install_region_work(directory / "settlement.rs")
    install_intents(state, directory / "actions.rs")
    install_live_time(root, state, directory / "turns.rs")
    install_settings(directory)
    install_viewport(directory)
    install_mount(mount)
    install_boot_order(mount)
    replace(mount, "    if const { SELECT & crate::WINDOWS == 0 }", "\n}", """
    if port::native::ffi::cp_session_parent(SELECT, u32::MAX, &[], &[]).unwrap() == 0 {
        return false;
    }
    let node = plan.node(parent);
    let mut bindings = Vec::with_capacity(node.bindings.len as usize * 2);
    for id in node.bindings.iter() {
        let b = plan.binding(id);
        bindings.push(((b.kind as u64) << 16) | u64::from(b.id));
        bindings.push((u64::from(b.expr.offset) << 32) | u64::from(b.expr.len));
    }
    let answer = port::native::ffi::cp_session_parent(
        SELECT, node.node_type.into(), &plan.code, &bindings,
    ).unwrap();
    assert!(answer <= 1);
    if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
        std::eprintln!("K parent {SELECT} {} {answer}",parent.0);
    }
    answer != 0""")
    with state.open("a") as stream:
        stream.write("""
impl Session {
    pub fn cp_window_parent<const SELECT: u32>(plan: &Plan, id: exact_plan::NodesId) -> bool {
        mount::windowed_parent::<SELECT>(plan, id)
    }
}
""")
    replace(hooks, "    fn component_use_chain(", "slot: SlotId) -> Vec<u32>",
            "    pub fn component_use_chain(&self, ")
    replace(hooks, "        let digits = |text: &str|", "\n    }",
            "        self.port.component_chain(&self.plan, address)")
    data = directory / "data.rs"
    replace(data, "                    let old_key = state.change_key;", "\n",
            f"                    let old_key = {handle}.change();")
    replace(data, "                    state.change_key = Some(at);", "\n",
            f"                    {handle}.set_change(Some(at));")
    replace(data, "                    state.change_key = old_key;", "\n",
            f"                    {handle}.set_change(old_key);")
    replace(state, "    #[cfg(not(exact_core_no_std))]\n    running_action:", "\n}", "")
    replace(state, "        if let Some(action) = self.state.running_action.get()", "\n        self.writes.push",
            f"        self.{handle}.store_pc(slot, u32::try_from(pc).unwrap());")
    replace(directory / "actions.rs", "                state.last_write_pcs.borrow_mut().clear();", "\n            }",
            f"                {handle}.begin_action(id.0);")
    replace(directory / "actions.rs", "                state.running_action.set(None);", "\n",
            f"                {handle}.end_action();")
    replace(hooks, "        self.state\n            .as_ref()?\n            .last_write_pcs",
            "\n    }", "        self.port.last_pc(slot)")
    replace(hooks, "            state.last_write_pcs.borrow_mut().clear();", "\n",
            f"            {handle}.clear_pcs();")
    replace(state, "    validate_dialog_commands: bool,", "    timers: Vec<", "")
    replace(state, "            state.validate_dialog_commands = enabled;", "\n",
            f"            {handle}.set_effect(42, enabled);")
    replace(state, "        self.state\n            .as_mut()\n            .map(|s| core::mem::take(&mut s.last_turn_reset))",
            "\n    }", "        self.port.take_reset()")
    settle = directory / "settlement.rs"
    replace(settle, "                        let disjoint = new_r.next > old_r.next", "\n                        Some(disjoint)",
            f"                        let disjoint = {handle}.disjoint(old_r.next, &new_r);")
    replace(settle, "            if state.validate_dialog_commands {", "\n            let staged_router", """            for (name, args) in &commands {
                if !state.session_port.as_ref().unwrap().dialog(name, args.len(), || {
                    args.first().and_then(Value::as_str).is_some_and(|id| {
                        turn.has_dialog_target(id, crate::vocab::PropId::Popover as u16)
                    })
                }) {
                    return Err(CoreFault::InvalidPlan);
                }
            }""")
    replace(settle, "        state.last_turn_reset = turn_did_reset;", "\n",
            f"        {handle}.set_effect(45, turn_did_reset);")
    replace(state, "        self.state\n            .as_mut()\n            .map(|s| core::mem::take(&mut s.commands))",
            "\n    }", """        let Some(state) = self.state.as_mut() else { return Vec::new() };
        self.port.drain(&mut state.commands, 0, "", &[])""")
    replace(state, "        let mut matched = Vec::new();\n        let mut kept = Vec::new();", "\n    }",
            """        self.port.drain(&mut state.commands, 1, target, &[])
            .into_iter().map(|(_, args)| args).collect()""")
    replace(state, "            prior.append(&mut state.commands);", "\n        }",
            "            self.port.enqueue(&mut state.commands, &prior, false);")
    replace(state, "    for (name, args) in commands {", "\n",
            """    if !commands.is_empty() {
        state.session_port.as_ref().unwrap().enqueue(&mut state.commands, &commands, true);
    }
    for (name, args) in commands {""")
    replace(state, "        state.commands.push((name, args));", "\n", "")
    # Each query uses the first match in its corresponding declaration
    # table. The graph still owns the cells and message strings.
    text = hooks.read_text()
    for method in ["resource_asked_by_name", "resource_by_name",
                   "resource_settled_value", "resource_snapshot", "mutation_snapshot"]:
        start = text.index("    pub fn " + method + "(")
        end = text.index("\n    }", start)
        body = text[start:end]
        lookup = "let index = self" if method == "resource_by_name" else "let (index, _) = self"
        assert body.count(lookup) == 1
        left = body.index(lookup)
        table = "mutations" if method == "mutation_snapshot" else "resources"
        body = body[:left] + f"""let index = self.port.named(name,
            self.plan.{table}.iter().map(|row| (self.plan.str(row.name), false)))? as usize""" + body[body.index(";", left):]
        if method == "resource_settled_value":
            body = body[:body.index("        if failed {")] + body[body.index("        let pending ="): ]
            body = body[:body.index("        if pending && value")] + """
        self.port.resource_visible(pending, failed, value, || data.stand_in(index))
            .then_some(value)"""
        text = text[:start] + body + text[end:]
    hooks.write_text(text)
    replace(hooks, "        let row = self\n            .plan\n            .resource_pages", "        let start =",
            """        let index = self.port.named(name, self.plan.resource_pages.iter().map(|row|
            (self.plan.str(self.plan.resource(row.resource).name), false)))? as usize;
        let row = &self.plan.resource_pages[index];
""")
    replace(hooks, "        let failure_message = match self.failed_resource(index)", "\n        Some((\n            pending,",
            """        let failure_message = self.failure_for_view(index, true)
            .map(|(_, message)| message.to_owned());""")
    replace(hooks, "    fn failed_resource(&self, index: usize)", "        use exact_core_eval::ResourcePart::{Failed,",
            """    fn failed_resource(&self, index: usize) -> Option<(FailureTarget, &str)> {
        self.failure_for_view(index, false)
    }

    fn failure_for_view(&self, index: usize, snapshot: bool) -> Option<(FailureTarget, &str)> {
""")
    replace(hooks, "        if failed(Failed) {", "\n    }", """        let linked = SELECT & crate::PAGINATED != 0;
        let pages = self.plan.pagination(exact_plan::ResourcesId(index as u32)).is_some();
        let more = linked && pages && failed(FailedMore);
        match self.port.failure_target(failed(Failed), linked, pages, more, snapshot) {
            0 => None,
            1 => Some((FailureTarget::Head(index), state.failure_cell(index).and_then(message)
                .or_else(|| data.failure_message(index)).unwrap_or("failed"))),
            2 => Some((FailureTarget::Tail(index),
                message(data.cell(index, FailureMore)).unwrap_or("failed"))),
            code => panic!("failure target {code}"),
        }""")
    replace(state, "        match due {\n            crate::Due::Poll(index) if DATA", "\n    }",
            """        if self.port.reschedule(&self.plan, &mut state.timers,
            DATA && state.data.is_some(), due, nominal, done, cutoff) {
            let crate::Due::Poll(index) = due else { unreachable!() };
            state.data.as_mut().unwrap().reschedule_poll(index, nominal, done, cutoff);
        }""")

def install_timers(path, handle):
    """Mount the clocks adapter in the session module, retaining the pinned tests."""
    clock = Path(__file__).resolve().parents[3] / "clocks/oracle/adapter/timers.rs"
    source = clock.read_text()
    # Timer slots, exported functions and change-key storage now share
    # the session owner. Keep the clocks adapter's word projection.
    for original, replacement, count in [
        ("use crate::clock_abi as k;", "use super::port::native::ffi as k;", 1),
        ("fn flags(row:", "pub(super) fn flags(row:", 1),
        ("    words: [u64; 7],\n    text: Vec<u8>,\n    pub(super) armed:",
         "    pub(super) words: [u64; 7],\n    text: Vec<u8>,\n    pub(super) armed:", 1),
        ("    fn project(&mut self)", "    pub(super) fn project(&mut self)", 1),
        ("state.change_key = (frame[3] != 0).then(|| f64::from_bits(frame[4]));",
         f"{handle}.set_change((frame[3] != 0).then(|| f64::from_bits(frame[4])));", 2),
        ("state.change_key.", f"{handle}.change().", 4),
    ]:
        if source.count(original) != count:
            raise ValueError(f"{clock} no longer contains {count} copies of {original!r}")
        source = source.replace(original, replacement)
    tests = "#[cfg(test)]\nmod tests"
    original = path.read_text()
    assert original.count(tests) == 1
    path.write_text(source + "\n" + original[original.index(tests):])


def install_sites(state, hooks):
    for path, name, slot, mode, result in [
        (state, "node_site", "slot", 0, "chosen.checked_sub(1).map(|i| exact_plan::NodesId(i as u32))"),
        (hooks, "site_of", "target", 1, "chosen.checked_sub(1).map(|i| exact_plan::NodesId(i as u32))"),
        (hooks, "is_live_slot", "id", 2, "chosen != 0"),
        (state, "handler_row", "target", 3, "self.port.handler(&self.plan, chosen, kind)"),
    ]:
        signature, = [line for line in path.read_text().splitlines() if line.startswith(f"    pub fn {name}(")]
        declaration = f"self.core.declaration({slot})" if mode in (0, 3) else "None"
        replace(path, signature, "\n    }", signature + f"""
        let chosen = self.port.site({mode}, self.occurrence({slot}).map(|(i, _)| *i),
            self.mounted.node({slot}), {declaration});
        {result}""")
    replace(state, "        let role = self\n            .mounted", "\n    }", """        self.port.role(
            self.mounted.names.role(id),
            self.core.repeated_row(id).and_then(|r| r.text_role()),
            self.state.as_ref().and_then(|s| s.live_times.as_deref()).is_some_and(|lt| lt.has_text(id)),
        )""")


def install_payload(state):
    end = "            s.invoke(action, &args, context, |_, _| Ok(()))"
    replace(state, "            let pointer = matches!(", end, """            let take = s.port.payload(0, kind, args.len(), s.plan.action(action).params.len, extra_args.len());
            args.extend_from_slice(&extra_args[..take]);
""")
    replace(state, "            args.push(item);\n            args.push(before);", end, """            let take = s.port.payload(2, EventKind::Reorderdrop, args.len(), s.plan.action(action).params.len, 3);
            args.extend([item, before, record].into_iter().take(take));
""")
    replace(state, "            let declared = s.plan.action(action).params.len as usize;", end, """            let take = s.port.payload(1, kind, args.len(), s.plan.action(action).params.len, 2);
            args.extend([payload, input_record].into_iter().take(take));
""")


def install_canonical(hooks):
    replace(hooks, "        if options.force_opaque_seed {", "                if DATA {", """        self.port.canonical(&self.plan, self.state.as_ref(), options, out, opaque, work_items);
        let mut visit_map = BTreeMap::new();
        let mut ticket_map = BTreeMap::new();
        match self.state.as_ref() {
            None => (),
            Some(state) => {
                let p = &*self.plan;
                let router = self.route().and_then(|(routes, value)| routes.router(value));
                visit_map = self.port.canonical_routes(router, options.include_raw_epoch_seed, out);
""")
    replace(hooks, "                out.extend_from_slice(&(state.open_modals.len()", "\n            }\n        }\n        let reader = self.core.reader();",
            "                self.port.canonical_tail(&state.timers, out);")
    replace(hooks, "        let reader = self.core.reader();\n        let mut stack: Vec<(usize, SlotId)>", "        (visit_map, ticket_map)",
            "        self.port.canonical_scene(roots, &self.core.reader(), |id| self.node_site(id), out, work_items);\n")
    replace(hooks, "                if DATA {\n                    if let Some(data) = &state.data {\n                        out.push(1);",
            "                self.port.canonical_tail", """                self.port.canonical_cells(p, state, DATA, options.omit_cached_resources_seed, out, work_items);
                if let Some(data) = state.data.as_ref().filter(|_| DATA) {
                    ticket_map = data.canonical_encode(options.omit_cached_resources_seed, out);
                }
""")


def install_observer(hooks):
    replace(hooks, "impl<S: Scope> Scope for FailureObserver", "    fn component_prop(",
            """impl<S: Scope> FailureObserver<'_, S> {
    fn enter(&mut self, pc: usize, present: bool) -> Result<u8, Trap> {
        let reply = port::native::ffi::cp_session_enter(self.depth as u32, self.remaining, present).unwrap();
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K enter {},{},{} {reply}", self.depth, self.remaining, present as u8);
        }
        match reply {
            1 => Err(Trap::CallDepth { pc }),
            2 => Err(Trap::Malformed { pc }),
            3 => Err(Trap::IterationLimit { pc }),
            _ => {
                self.remaining = reply as u32;
                Ok((reply >> 32) as u8)
            }
        }
    }

    fn observe(&mut self, event: u64, index: usize) {
        let (target, wanted) = match self.target {
            FailureTarget::Head(i) => (1, i),
            FailureTarget::Tail(i) => (2, i),
            FailureTarget::Mutation(i) => (3, i),
        };
        let before = self.hit;
        self.hit = port::native::ffi::cp_session_observe(
            target, wanted as u64, event, index as u64, before,
        ).unwrap();
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K observe {target},{wanted},{event},{index},{} {}", before as u8, self.hit as u8);
        }
    }
}

impl<S: Scope> Scope for FailureObserver<'_, S> {
""")
    replace(hooks, "        use exact_core_eval::ResourcePart::{Failed, FailedMore, FailureMore};\n        self.hit",
            "        self.inner.resource(", "        self.observe(part as u64, index as usize);\n")
    for start, event in [
        ("self.target == FailureTarget::Head(index)", "9"),
        ("failed && self.target == FailureTarget::Mutation(index)", "10 + failed as u64"),
        ("self.target == FailureTarget::Mutation(index)", "12"),
    ]:
        replace(hooks, "        self.hit |= " + start, "\n", f"        self.observe({event}, index);")
    replace(hooks, "        for idx in (0..self.use_chain.len()).rev() {",
            "        self.inner.component_prop(", """        let mut ranges = Vec::with_capacity(4 * self.use_chain.len());
        for &id in self.use_chain {
            let u = plan.component_use(exact_plan::ComponentUsesId(id));
            let def = plan.component_def(u.def);
            ranges.extend([def.props.start as u64, def.props.len as u64, u.args.start as u64, u.args.len as u64]);
        }
        let pick = port::native::ffi::cp_session_argument(&ranges, derive).unwrap();
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K argument {derive} {pick}");
        }
        if pick != 0 {
            let idx = (pick >> 32) as usize - 1;
            let arg = plan.arg(exact_plan::ArgsId(pick as u32));
            if let Ok(steps) = exact_core_eval::lower(plan.code(arg.expr)) {
                let entered = self.enter(pc, true)?;
                let saved = self.use_chain;
                self.use_chain = &saved[..idx];
                let old = core::mem::replace(&mut self.depth, entered);
                let res = exact_core_eval::run(&steps, plan, self);
                self.depth = old;
                self.use_chain = saved;
                return res.map(Some);
            }
        }
""")
    replace(hooks, "        if self.depth == 64 {", "        let Ok(steps) = exact_core_eval::lower(self.plan.code(row.body))",
            """        let row = self.plan.derives.get(index as usize);
        let entered = self.enter(pc, row.is_some())?;
        let row = row.unwrap();
""")
    replace(hooks, "        self.depth += 1;", "\n",
            "        let old = core::mem::replace(&mut self.depth, entered);")
    replace(hooks, "        self.depth -= 1;", "\n", "        self.depth = old;")


def install_walk(hooks):
    replace(hooks, "        for &slot in slots {\n            let (node_id, ctx) = if let Some((id, ctx)) = self.occurrence(slot)",
            "\n        }\n        Ok(false)", """        for &slot in slots {
            let Some(node_id) = self.node_site(slot) else { continue };
            let ctx = self.occurrence(slot).map(|(_, ctx)| ctx);
            let uses = self.component_use_chain(slot);
            let node = p.node(node_id);
            let link = |parent: Option<exact_plan::NodesId>, arm: Option<exact_plan::ArmsId>| {
                [parent.map_or(0, |i| i.0 as u64 + 1), arm.map_or(0, |i| i.0 as u64 + 1)]
            };
            let mut cursor = [0; 10];
            cursor[1] = node.bindings.start as u64;
            cursor[2] = uses.len() as u64;
            cursor[3] = node.bindings.len as u64;
            cursor[4..6].copy_from_slice(&link(node.parent, node.arm));
            loop {
                let id = cursor[1] as u32;
                cursor[6..].fill(0);
                let code = match cursor[0] {
                    0 => None,
                    1 => {
                        let b = p.binding(exact_plan::BindingsId(id));
                        cursor[6..].copy_from_slice(&[b.kind as u64, b.id as u64,
                            exact_plan::BindingKind::Prop as u64, crate::vocab::PropId::TestId as u64]);
                        Some(b.expr)
                    }
                    2 => {
                        let n = p.node(exact_plan::NodesId(id));
                        cursor[4..6].copy_from_slice(&link(n.parent, n.arm));
                        None
                    }
                    3 => {
                        let r = p.arm(exact_plan::ArmsId(id)).region;
                        let row = p.region(r);
                        cursor[6] = p.is_component_region(r) as u64;
                        cursor[4..6].copy_from_slice(&link(row.parent, row.arm));
                        Some(row.subject)
                    }
                    4 => {
                        let u = p.component_use(exact_plan::ComponentUsesId(uses[id as usize]));
                        cursor[4..6].copy_from_slice(&link(u.parent, u.arm));
                        None
                    }
                    _ => unreachable!(),
                };
                let input = cursor;
                assert_eq!(self.port.call(68, &mut cursor), 0);
                if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
                    std::eprintln!("K visit {input:?} {:?}", &cursor[..7]);
                }
                if cursor[6] != 0 && eval_reads_failure::<DATA>(
                    p, state, &changes, ctx, &uses[..cursor[2] as usize], code.unwrap(), target,
                )? {
                    return Ok(true);
                }
                if cursor[0] == 0 { break; }
            }""")


def install_order(hooks):
    source = hooks.read_text()
    for signature in ("evaluate_canvas_surfaces", "replace_design_plan"):
        start = source.index("    pub fn " + signature + "(")
        end = source.index("\n    }", start)
        method = source[start:end]
        stack = method.index("let mut stack: Vec<SlotId>")
        loop = method.index("while let Some(slot) = stack.pop() {", stack)
        body = method.index("\n", loop)
        tail = method.index("let order = reader.child_order(slot);", body)
        close = method.index("\n        }" if signature == "evaluate_canvas_surfaces" else "\n            }", tail)
        method = (method[:stack] + "for slot in self.port.preorder(roots, &reader) {"
                  + method[body:tail].rstrip() + method[close:])
        source = source[:start] + method + source[end:]
    hooks.write_text(source)


def install_canvas(hooks):
    source = hooks.read_text()
    start = source.index("    pub fn evaluate_canvas_surfaces(")
    binding = source.index("            let (node_id, ctx)", start)
    end = source.index("\n        }\n        out", binding)
    hooks.write_text(source[:binding] + """
            let Some(id) = self.node_site(slot) else { continue };
            let row = p.node(id);
            let surface = row.surface.map(|sid| p.surface(sid));
            let name = surface.as_ref().map_or("", |v| p.str(v.name));
            let mut text = name.as_bytes().to_vec();
            let ends = drawers.iter().map(|drawer| {
                text.extend_from_slice(drawer.as_bytes());
                text.len() as u64
            }).collect::<Vec<_>>();
            let count = surface.as_ref().map_or(0, |v| v.args.len as u64);
            let stateful = self.state.as_ref().is_some() as u64;
            let mut request = self.port.surface(&text, &ends,
                [name.len() as u64, row.node_type as u64, surface.is_some() as u64, count, stateful, 0, 0]);
            let mut names = Vec::new();
            let mut values = Vec::new();
            loop {
                let (mode, index) = request;
                if mode == 0 { break; }
                if mode == 3 {
                    out.push((slot, name.to_owned(), names, values));
                    break;
                }
                let arg = p.surface_arg(surface.as_ref().unwrap().args.iter().nth(index).unwrap());
                names.push(p.str(arg.name).to_owned());
                let code = p.code(arg.expr);
                let evaluated = match mode {
                    1 => port::Port::surface_literal(p, code),
                    2 => exact_core_eval::lower(code).ok().and_then(|steps| {
                        let mut image = Image::<DATA>::new(self.state.as_ref().unwrap(), &changes);
                        if let Some((_, ctx)) = self.occurrence(slot) { image.context = ctx.clone(); }
                        exact_core_eval::run(&steps, p, &mut image).ok()
                    }),
                    _ => unreachable!(),
                };
                let result = if let Some(v) = evaluated { values.push(v); 1 } else { 2 };
                request = self.port.surface(&[], &[], [0, 0, 0, count, stateful, result, index as u64]);
            }""" + source[end:])


def install_window(directory):
    replace(directory / "turns.rs", "        if current == page {", "        if demands.is_empty()", """        let demands: alloc::collections::BTreeMap<usize, Demand> = self.port
            .window_rows(&self.plan, data.host_fact_rows(), current.bits(), page.bits())
            .into_iter().map(|i| (i, Demand::Refresh)).collect();
""")
    replace(directory / "turns.rs", "        if !DATA {\n            return Ok(false);\n        }\n        let refresh:", "        if refresh.is_empty()", """        let refresh: alloc::collections::BTreeMap<usize, Demand> = self.plan.resources.iter()
            .enumerate().filter(|(_, row)| self.port.refresh(self.plan.str(row.source), DATA, sources))
            .map(|(i, _)| (i, Demand::Refresh)).collect();
""")


def install_value_checks(path):
    source = path.read_text()
    for before, after, count in [
        ("        let mut next_size = None;", "        let checker = port::TypeCheck::default();\n        let mut next_size = None;", 1),
        ("match (cap, delivered::door(&reply, &self.core))", "match (cap, reply.as_ref())", 1),
        ("is_ok_and(|v| !v.conforms(&self.plan, ty))", """is_ok_and(|v| {
                    let refused = checker.check(&self.plan, 3, ty, v) == 4;
                    #[cfg(debug_assertions)]
                    self.core.table_work().count(|c| c.rows_visited += u64::from(checker.1.get()));
                    refused
                })""", 1),
        ("check_value(&self.plan, row.ty, &value, false)", "checker.write(&self.plan, row.ty, &value)", 1),
        ("if !v.conforms(&self.plan, ty) {", "if let code @ 1..=2 = checker.check(&self.plan, 2, ty, &v) {", 2),
        ("let cause = if v.typed(&self.plan, ty)", "let cause = if code == 2", 2),
    ]:
        if source.count(before) != count:
            raise ValueError(before)
        source = source.replace(before, after)
    path.write_text(source)


def install_fold(state, settle):
    replace(settle, "            let written: Vec<_> = candidate", "            let timer_updates", """            let mut written = Vec::new();
            for (&slot, next) in &candidate.changes {
                match port::journal_write(slot, self.plan.slots.len(), || &state.graph.slots[slot].value, next) {
                    None => break,
                    Some(true) => written.push(SlotsId(slot as u32)),
                    Some(false) => (),
                }
            }
""")
    replace(state, "fn admits(state: &State, plan: &Plan, writes:", "        return true;", """fn admits(state: &State, plan: &Plan, router_value: Option<&Value>) -> bool {
    let Some(value) = router_value else {
""")
    replace(settle, "            let mut final_writes = BTreeMap::new();", "                return Err(refuse(ActionError::RouterRefused", """            let mut locals = LocalWrites::new();
            for (id, value) in &writes {
                let row = self.plan.slot(*id);
                let name = self.plan.str(row.name);
                checker.write(&self.plan, row.ty, value)
                    .map_err(|e| refuse(ActionError::write(e, name), CoreFault::TypeMismatch))?;
            }
            let (final_writes, pos) = port::fold(writes, self.plan.router);
            let router_value = pos.map(|i| &final_writes[i].1);
            if !admits(state, &self.plan, router_value) {
""")
    replace(settle, "                        let next_val = final_writes.get(&slot)?;", "\n",
            "                        let next_val = router_value?;")
    replace(settle, "                                let mut check = BTreeMap::new();", "                                    return Err(refuse(",
            "                                if !admits(state, &self.plan, Some(&router)) {\n")


def install_spend(path):
    replace(path, "        let reply_outcome = match &reply", "        #[cfg(not(exact_core_no_std))]", """        let failure = reply.as_ref().and_then(|(_, value)| value.as_ref().err())
            .map(|cause| cause.message().map(str::to_owned));
""")
    replace(path, "            if matches!(result, Ok(_) | Err(CoreVerdict::Refused(_))) {",
            "                let cause = result", """            let verdict = match &result {
                Ok(_) => 0,
                Err(CoreVerdict::Refused(_)) => 1,
                Err(_) => 2,
            };
            let disposition = port::native::ffi::cp_session_spend(failure.is_some(), landed, verdict).unwrap();
            if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
                std::eprintln!("K spend {} {} {verdict} {disposition}", failure.is_some() as u8, landed as u8);
            }
            if disposition != 0 {
""")
    replace(path, "                let outcome = match (&result, &reply_outcome)", "                data.spent(",
            """                let outcome = match disposition {
                    1 => Ok(()),
                    2 => Err(failure.as_ref().unwrap().as_deref()),
                    3 => Err(None),
                    _ => unreachable!(),
                };
""")


def install_guard(path):
    replace(path, "                    let is_pre_guard_derive =", "                    if !is_pre_guard_derive", """                    let reads = binding.reads.iter().map(|&r| r as u64).collect::<Vec<_>>();
                    let independent = matches!(binding.target, Destination::Derive(..));
                    let is_pre_guard_derive = port::native::ffi::cp_session_before_guard(
                        independent, router_slot_idx.map_or(1 << 32, |i| i as u64),
                        hold_slot_idx.map_or(1 << 32, |i| i as u64), &reads).unwrap();
                    if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
                        std::eprintln!("K before guard {} {}", independent as u8, is_pre_guard_derive as u8);
                    }
""")
    replace(path, "                        match guards::evaluate_active_and_tabs::<DATA>(",
            "                            &self.plan,", """                        let verdict = guards::evaluate_active_and_tabs::<DATA>(
""")
    replace(path, "                            was_holding,\n                        ) {",
            "\n                    }\n                }\n            }\n            if did_reset", """                            was_holding,
                        );
                        let (kind, slot, router, reset) = match verdict {
                            guards::GuardEval::Refused => (0, None, None, false),
                            guards::GuardEval::Hold { hold_slot } => (1, hold_slot, None, false),
                            guards::GuardEval::Allow { hold_slot } => (2, hold_slot, None, false),
                            guards::GuardEval::Redirect { router, hold_slot, is_reset } =>
                                (3, hold_slot, Some(router), is_reset),
                        };
                        let admitted = router.as_ref().is_none_or(|r| admits(state, &self.plan, Some(r)));
                        let writes = port::native::ffi::cp_session_guard_writes(
                            kind, slot.is_some(), was_holding, reset, admitted).unwrap();
                        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
                            std::eprintln!("K guard {kind} {} {} {} {} {writes}",
                                slot.is_some() as u8, was_holding as u8, reset as u8, admitted as u8);
                        }
                        if writes & 1 != 0 {
                            return Err(refuse(ActionError::RouterRefused, CoreFault::InvalidPlan));
                        }
                        if writes & 8 != 0 {
                            candidate.stage(&state.graph, turn, router_slot.0 as usize, router.unwrap(),
                                &mut affected, exact_core_eval::equivalent)?;
                        }
                        if writes & 6 != 0 {
                            candidate.stage(&state.graph, turn, slot.unwrap().0 as usize, Value::Bool(writes & 2 != 0),
                                &mut affected, exact_core_eval::equivalent)?;
                        }
                        if writes & 16 != 0 {
                            did_reset = true;
                            settled_view.clear();
                        }""")


def install_intents(state, actions):
    replace(state, "    allowed: Option<(&'a Plan, exact_plan::WritesRange)>,", "    sends:", """    allowed: Option<(&'a Plan, exact_plan::WritesRange)>,
    declared: Vec<u64>,
    writes: Vec<(SlotsId, Value)>,
    demands: Vec<(usize, Demand)>,
""")
    replace(state, "            allowed: None,", "            sends:", """            allowed: None,
            declared: Vec::new(),
            writes: Vec::new(),
            demands: Vec::new(),
""")
    replace(actions, "            scope.allowed = Some((plan, row.writes));", "\n",
            """            scope.allowed = Some((plan, row.writes));
            scope.declared = row.writes.iter().map(|id| plan.write(id).slot.0.into()).collect();""")
    replace(actions, "                demands: scope.demands,", "\n", "                demands: port::demands(scope.demands),")
    replace(state, "        if !DATA\n            || self.state.data.is_none()\n            || !self.allowed", "        self.sends.push(",
            """        let slot = if DATA && self.state.data.is_some() {
            self.allowed.map_or(0, |(plan, _)| plan.mutations[index].slot.0)
        } else { 0 };
        if port::access(1, self.allowed.is_some(), DATA, self.state.data.is_some(), false, false,
                        slot, &self.declared) != 0 {
            return Err(Trap::Malformed { pc });
        }
""")
    replace(state, "        let Some((plan, _)) = self.allowed else {", "        self.commands.push(",
            """        if port::access(2, self.allowed.is_some(), DATA, false, false, false, 0, &[]) != 0 {
            return Err(Trap::Malformed { pc });
        }
        let plan = self.allowed.unwrap().0;
""")
    replace(state, "        if !DATA || self.allowed.is_none() {", "        Ok(())", """        if port::access(3, self.allowed.is_some(), DATA, false, false, false, 0, &[]) != 0 {
            return Err(Trap::Malformed { pc });
        }
        self.demands.push((index, demand));
""")
    replace(state, "        if !self\n            .allowed", "        #[cfg(not(exact_core_no_std))]", """        let root = self.state.graph.slots.get(slot.0 as usize).is_some_and(|s| s.cell.is_some());
        let local = !root && self.context.owner_slot(slot.0).is_some();
        match port::access(0, self.allowed.is_some(), DATA, false, root, local, slot.0, &self.declared) {
            0 => (),
            13 => return Err(Trap::WriteNotDeclared { pc, slot: slot.0 }),
            19 => return Err(Trap::BadScope { pc, depth: 0 }),
            code => panic!("write admission status {code}"),
        }
""")


def install_live_time(root, state, turns):
    # Preserve the original live_time unit tests. Give the provider
    # access to the clocks exports of the same session ABI.
    path = root / "src/live_time.rs"
    original = path.read_text()
    marker = "#[cfg(test)]\nmod tests"
    assert original.count(marker) == 1
    provider = Path(__file__).resolve().parents[3] / "clocks/oracle/adapter/live_time.rs"
    source = provider.read_text()
    assert source.count("clock_abi as k") == 1
    path.write_text(source.replace("clock_abi as k", "state::clock_abi as k")
                    + "\n" + original[original.index(marker):])
    replace(state, "mod port;", "\n", "mod port;\npub(crate) use port::native::ffi as clock_abi;")
    for start, next_context, skipped in [
        ("    pub fn set_time_context(", "Some(&next_ctx)", "false"),
        ("    pub(super) fn tick_live_times(", "None", "Vec::new()"),
    ]:
        source = turns.read_text()
        body = source.index("        let Some(state)", source.index(start))
        end = source.index("        let mut names =", body)
        code = f"""        let live = self.state.as_ref().and_then(|s| s.live_times.as_deref());
        if !super::port::time_stage(live.map(|lt| &lt.context), {next_context}) {{
            return Ok({skipped});
        }}
        let state = self.state.as_mut().unwrap();
        let lt = state.live_times.as_deref().unwrap();
"""
        turns.write_text(source[:body] + code + source[end:])


def install_settings(directory):
    replace(directory / "mount.rs", "    if let Some(store) = &state.settings {", "    #[cfg(exact_core_no_std)]", """    {
        let slot = SlotsId(index as u32);
        let mut row = [port::setting_row(plan, slot)];
        if port::settings("restore", state.settings.is_some(), &mut row) != 0 {
            let id = SlotsId(row[0] as u32);
            let value = state.settings.as_ref().unwrap().load(plan, id)?;
            let check = port::TypeCheck::default();
            let status = check.check(plan, 2, plan.slot(id).ty, &value);
            return (status == 0).then_some(value);
        }
    }
""")
    replace(directory / "settlement.rs", "            for &id in &written {\n                let row = self.plan.slot(id);",
            "\n        }\n        Ok(self.rested(written))", """            let mut rows: Vec<_> = written.iter().map(|&id| port::setting_row(&self.plan, id)).collect();
            let n = port::settings("save", true, &mut rows);
            for &slot in &rows[..n] {
                let id = SlotsId(slot as u32);
                store.save(&self.plan, id, &state.graph.slots[id.0 as usize].value);
            }""")


def install_viewport(directory):
    shutil.copyfile(Path(__file__).with_name("viewport.rs"), directory / "viewport.rs")
    mount = directory / "mount.rs"
    replace(mount, "    let points = inputs", "    let port = port::Port::new();", """    let insets = inputs.insets;
    let initial_env = inputs.layout_env;
    let (points, viewport_sample) = port::initial_viewport(
        space, &inputs, crate::AdmissionHost::CURRENT.uikit_viewport(links.style_column),
    );
""")
    turns = directory / "turns.rs"
    for path in [directory / "boot.rs", turns]:
        replace(path, "u32::try_from((space.width / 64).max(0)).unwrap_or(0)", ";",
                "super::port::native::ffi::cp_session_split_pixels(space.width).unwrap()")
    replace(turns, "[space.width as f32 / 64., space.height as f32 / 64.]", ",\n",
            "super::port::layout_points(space)")
    replace(turns, "                    let next = exact_core_data::viewport::Sample", "\n                })",
            "                    super::port::resize(sample, &points.map(f32::to_bits), host.points())")
    replace(turns, "sample.resize(viewport_sample, host.points())", "\n",
            "super::port::resize(sample, &super::port::sample_words(&viewport_sample), host.points()))")


def install_mount(path):
    replace(path, "    let pages = if DATA && SELECT", "    let mut state = State {", """    let mutations = delivered::mutations::<DATA, SELECT>(p);
    let links_mask = u64::from(links.data.is_some_and(|d| d.members))
        | u64::from(links.data.is_some_and(|d| d.schedule)) << 1;
    let [pages, first_mutation, capacity, joins, schedule, ..] = port::graph([
        p.slots.len() as u64, p.derives.len() as u64, p.resources.len() as u64,
        p.resource_pages.len() as u64, failure_readers.len() as u64, mutations as u64,
        used.get("resources.each").copied().unwrap_or(0) as u64, DATA as u64,
        u64::from(SELECT), links_mask,
    ]);
    let pages = usize::try_from(pages).unwrap();
    let (root_order, dependent_joins) =
        crate::code::derive_order::<DATA, SELECT>(p, joins != 0)?;
    let checker = port::TypeCheck::default();
""")
    replace(path, "        mutation_start: p.slots.len()", "        order_members:",
            """        mutation_start: usize::try_from(first_mutation).unwrap(),
        graph: Bindings::new(usize::try_from(capacity).unwrap()),
""")
    replace(path, "        schedule: DATA && SELECT", "\n", "        schedule: schedule != 0,")
    check = "checker.check(p, 2, row.ty, "
    source = path.read_text()
    for before, after in [
        ("        if row.owner.is_some() {", """        let phase = port::initializer(p, i, false);
        if phase == 1 {"""),
        ("        if row.late {", "        if phase == 2 {"),
        ("if Some(SlotsId(i as u32)) == p.router {", "if phase == 3 {"),
        ("if !row.late {", "if port::initializer(p, i, true) == 0 {"),
        ("if !init_value.conforms(p, row.ty) {", "if let code @ 1..=2 = " + check + "&init_value) {"),
        ("if init_value.typed(p, row.ty) {", "if code == 2 {"),
        ("&& live_val.conforms(p, row.ty)", "&& " + check + "live_val) == 0"),
        ("if !value.conforms(p, row.ty) {\n                if value.typed(p, row.ty) {",
         "if let code @ 1..=2 = " + check + "&value) {\n                if code == 2 {"),
        ("if !value.conforms(p, row.ty) {", "if " + check + "&value) != 0 {"),
    ]:
        assert source.count(before) == 1, before
        source = source.replace(before,after)
    path.write_text(source)


def install_boot_order(path):
    # Both guarded phases use the same Rust callbacks. K has already
    # decided which side of the guard each vertex belongs to.
    source = path.read_text()
    start = source.index("        let mut deferred_derives = BTreeSet::new();")
    middle = source.index("        // Phase 2: enforce route guards", start)
    final = source.index("        for index in deferred_order {", middle)
    end = source.index("\n    }\n    for (i, row) in p.slots.iter().enumerate()", final)
    phase = source[final:end]
    assert phase.count("for index in deferred_order {") == 1
    execute = phase.replace("for index in deferred_order {",
                            "for &id in phase {\n            let index = usize::try_from(id).unwrap();")
    # Keep one copy of the callback code in a local macro. Both
    # invocations access the same borrowed graph and question book.
    begin = """        let (ordered, cut) = port::boot_order(
            p, DATA, router_slot_idx, hold_slot_idx, &guard_res, root_order,
        );
        macro_rules! evaluate_roots {
            ($phase:expr) => {{
                let phase: &[u64] = $phase;
"""
    finish = """
            }};
        }
        evaluate_roots!(&ordered[..cut]);
"""
    path.write_text(source[:start]+begin+execute+finish+source[middle:final]
                    +"        evaluate_roots!(&ordered[cut..]);"+source[end:])


def install_forward(state, directory):
    shutil.copyfile(Path(__file__).with_name("forward.rs"), directory / "forward.rs")
    replace(state, "mod port;", "\n", "mod port;\nmod forward;")
    replace(state, "        // Resolve framed component action-prop", "                let code = self.plan.code(self.plan.arg(arg_id).expr);", """        let (tables, defs, uses) = forward::frame_bytes(&self.plan);
        let mut depth = 0;
        loop {
            let mut msg = [defs, uses, u64::from(action.0), depth, 0, 0];
            match port::forward(&tables, &mut msg) {
                0 if msg[0] == 0 => break,
                0 if msg[0] == 1 => (),
                3 => return Err(ActionError::Event(EventError::Argument(Trap::CallDepth { pc: 0 }))),
                code => panic!("component action lookup {code}"),
            }
            let enclosing = snapshot.context.enclosing_component_use();
            let (use_key, def) = enclosing.as_ref().map_or((u64::MAX, 0), |(id, _)| {
                let row = self.plan.component_use(exact_plan::ComponentUsesId(*id));
                (u64::from(*id) + 1, u64::from(row.def.0))
            });
            msg = [defs, uses, u64::from(action.0), depth, use_key, def];
            match port::forward(&tables, &mut msg) {
                0 => (),
                9 => return Err(ActionError::UnknownAction(action)),
                code => panic!("component action binding {code}"),
            }
            snapshot.context = enclosing.unwrap().1;
            depth = msg[1];
            if msg[0] == 2 { continue; }
            assert_eq!(msg[0], 3);
            let curried = exact_plan::ArgsRange { start: msg[3] as u32, len: msg[4] as u32 };
            let mut combined = Vec::with_capacity(curried.len as usize + args.len());
            for arg_id in curried.iter() {
""")
    replace(state, "            action = ua.target;", "\n", "            action = ActionsId(msg[2] as u32);")


def install_urls(state, directory):
    wire = Path(__file__).resolve().parents[3] / "vendor/engine/core-route/oracle/adapter/wire.rs"
    shutil.copyfile(wire, directory / "wire.rs")
    settle = directory / "settlement.rs"
    replace(settle, "            // Pre-commit `openWindow` validation", "            let clock =", """            for (name, args) in &mut commands {
                port::window_url(&self.plan, state.routes.as_ref(), name, args)
                    .map_err(|_| refuse(ActionError::RouterRefused, CoreFault::InvalidPlan))?;
            }
""")
    replace(settle, """            if did_reset && !self.plan.route_guards.is_empty() {
                commands.retain""", "            turn_did_reset =", """            commands.retain(|(cmd,_)| port::retain_window(cmd, did_reset, !self.plan.route_guards.is_empty()));
""")
    with state.open("a") as stream:
        stream.write("""
impl Session {
    pub fn cp_window_check(
        plan: &Plan, routes: Option<&exact_core_eval::routes::Routes>,
        name: &str, args: &mut [Value], reset: bool, guards: bool,
    ) -> Result<bool,()> {
        port::window_url(plan, routes, name, args)?;
        Ok(port::retain_window(name, reset, guards))
    }
}
""")


def install_answers(directory):
    shutil.copyfile(Path(__file__).with_name("answer_pages.rs"), directory / "answer_pages.rs")
    path = directory / "settlement.rs"
    replace(path, "                let owed = data\n                    .pending_failures()\n                    .iter()\n                    .filter_map(|(target, _, cause)| match *target {\n                        crate::WorkTarget::Resource", "            for (id, value) in final_writes", """                let owed = data.pending_failures();
                let mut live_reply = reply;
                let mut live_member = member_reply;
                let live = live_reply.as_ref().map(|r|crate::WorkTarget::Resource(r.0))
                    .or_else(|| live_member.as_ref().map(|r|crate::WorkTarget::Member{family:r.0,id:r.1}));
                for request in port::answer_order(SELECT, &self.plan, owed, live) {
                    let i = request as u32 as usize;
                    let kind = request >> 32;
                    if kind == 4 {
                        let (family, id, answer) = if i == owed.len() {
                            live_member.take().unwrap()
                        } else {
                            let (crate::WorkTarget::Member{family, id}, _, cause) = &owed[i] else { unreachable!() };
                            (*family,*id,Err(cause.clone()))
                        };
                        let question = data.member_answer(family, id, answer, questions.remove(&family));
                        data::stage_question::<SELECT>(
                            &self.plan, state, turn, &mut candidate, &mut affected, family, &question,
                        )?;
                        questions.insert(family, question);
                        continue;
                    }
                    let (resource, answer) = if i == owed.len() {
                        live_reply.take().unwrap()
                    } else {
                        let (crate::WorkTarget::Resource(id), _, cause) = &owed[i] else { unreachable!() };
                        (*id,Err(cause.clone()))
                    };
                    settled_view.insert(resource);
                    if kind == 3 {
                        let mut scope = Image::<DATA>::new(state, &candidate.changes);
                        scope.questions = Some(&questions);
                        let run = state.run.ok_or(CoreFault::InvalidPlan)?;
                        let question = data.page_answer(resource, &self.plan, run, &mut scope, answer)
                            .map_err(|e| refuse(ActionError::Trap(e.at(ReadSite::Resource(resource))), CoreFault::InvalidPlan))?;
                        data::stage_question::<SELECT>(
                            &self.plan, state, turn, &mut candidate, &mut affected, resource, &question,
                        )?;
                        questions.insert(resource, question);
                    } else {
                        let stage = match kind {
                            1 => data::stage_reply,
                            2 => delivered::staged::<SELECT>(),
                            _ => unreachable!(),
                        };
                        stage(&self.plan, state, turn, &mut candidate, &mut affected, resource, answer)?;
                    }
                }
            }
""")


def install_effects(path):
    replace(path, "            let timer_updates = if const { SELECT & crate::TIMERS", "                timers::gate_step", """            let tasks = port::native::ffi::cp_session_prepare(
                SELECT, DATA, state.timers.len() as u64, questions.len() as u64, mutation_changes.is_some(),
            ).unwrap();
            if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
                std::eprintln!("K prepare {SELECT} {} {} {} {} {tasks}", DATA as u8,
                    state.timers.len(), questions.len(), mutation_changes.is_some() as u8);
            }
            let timer_updates = if tasks & 1 != 0 {
""")
    replace(path, "            let work = if !DATA || (questions", "                None", """            let work = if tasks & 2 == 0 {
""")
    replace(path, "            let needs_pane_styles =", "                if let Some(geom) = state.split_geometry", """            let styles = |overwritten| port::native::ffi::cp_session_styles(
                self.plan.route_splits.len() as u64, staged_router.is_some(), demands.len() as u64,
                state.split_saved_styles.modal_bounds.len() as u64,
                state.split_saved_styles.saved.len() as u64, overwritten,
            ).unwrap();
            let first = styles(0);
            let lookup = (first == 2).then(|| state.split_saved_styles.any_saved_pane_overwritten(turn));
            let decision = lookup.map_or(first, |value| styles(1 + u32::from(value)));
            if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
                std::eprintln!("K styles {} {} {} {} {} {} {} {decision}",
                    self.plan.route_splits.len(), staged_router.is_some() as u8, demands.len(),
                    state.split_saved_styles.modal_bounds.len(), state.split_saved_styles.saved.len(),
                    lookup.unwrap_or(false) as u8, lookup.is_some() as u8);
            }
            if decision == 1 {
""")
    replace(path, "            let effects = (!commands.is_empty()", "            .then(||", """            let effects = port::native::ffi::cp_session_effects(
                commands.len() as u64, timer_updates.len() as u64, live_times.is_some(),
            ).unwrap();
            if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
                std::eprintln!("K effects {} {} {} {}", commands.len(),timer_updates.len(),
                    live_times.is_some() as u8, effects as u8);
            }
            let effects = effects
""")


def install_agenda(path):
    source = path.read_text()
    for before, after, count in [
        ("            // Phase 1 & 2 for guarded plans", """            let agenda = port::Agenda::begin(
                state.session_port.as_ref().unwrap(), state.graph.bindings.len(),
            )?;
            // Phase 1 & 2 for guarded plans""", 1),
        ("                let mut deferred = Vec::new();\n", "", 1),
        ("while let Some(index) = affected.pop_first() {", "while let Some(index) = agenda.next(&mut affected)? {", 2),
        ("deferred.push(index);", "agenda.defer(index)?;", 1),
        ("affected.extend(deferred);", "agenda.resume()?;", 1),
        ("            turn.table_work().count(|c| c.bindings_run", "            drop(agenda);\n            turn.table_work().count(|c| c.bindings_run", 1),
    ]:
        assert source.count(before)==count, before
        source=source.replace(before,after)
    path.write_text(source)


def install_region_work(path):
    replace(path, "                let mut changed: BTreeSet", "                let windows = if const", """                let (changed, plain_hit) = port::region_changes(
                    candidate.changes.keys().copied(), clock_changed, clock,
                    region.rows.is_none().then_some(&region.reads),
                )?;
""")
    replace(path, "                    None => changed.iter().any", "                    let mut image", """                    None => plain_hit,
                };
                let request = port::native::ffi::cp_session_region(SELECT, DATA, reads_changed,
                    !locals.is_empty(), windows.is_some(), !self.plan.resource_pages.is_empty(),
                    !questions.is_empty()).unwrap();
                if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
                    std::eprintln!("K region gate {SELECT} {DATA} {reads_changed} {} {} {} {} {request}",
                        !locals.is_empty(), windows.is_some(), !self.plan.resource_pages.is_empty(), !questions.is_empty());
                }
                if request != 0 {
""")
    replace(path, "                        page_append: if const { DATA", "                            Some(append::appended)", """                        page_append: if request & 2 != 0 {
""")
    replace(path, "                        member_questions: if DATA", "                            state.data.as_deref()", """                        member_questions: if request & 4 != 0 {
""")
    replace(path, "                    if reads_changed || !outer.is_empty()", "                                rows.as_ref(),", """                    let render = port::native::ffi::cp_session_render(reads_changed, !outer.is_empty(),
                        region.rows.is_some(), program.is_some()).unwrap();
                    if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
                        std::eprintln!("K region render {reads_changed} {} {} {} {render}",
                            !outer.is_empty(), region.rows.is_some(), program.is_some());
                    }
                    if render != 0 {
                        let kept = match render {
                            1 => {
                                let (k, rows) = region.rows.as_ref().unwrap();
                                let program = program.as_ref().unwrap();
                                (k.fns.turn)(
""")
    replace(path, "                            .map(|patch| (*k, patch)),", "                            _ => None,", """                            .map(|patch| (*k, patch))
                            }
""")
