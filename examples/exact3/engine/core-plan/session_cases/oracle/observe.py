"""Probe the original branches and the actual K answers at matching points.

Both copies keep the tests byte-identical. The reference observations come
from the original predicates and results, never from the native K replies.
"""
from pathlib import Path


def change(path, old, new):
    text = path.read_text()
    if text.count(old) != 1:
        raise ValueError(f'{path.name}: expected one site for {old}')
    path.write_text(text.replace(old, new))


def before(path, anchor, code):
    change(path, anchor, code + '\n' + anchor)


def install(crate, adapted):
    folder = crate / "src/state"
    state = folder.with_suffix(".rs")
    with state.open("a") as stream:
        stream.write("\n" + Path(__file__).with_name("observe.rs").read_text())
    mount = folder / "mount.rs"
    actions = folder / "actions.rs"
    settle = folder / "settlement.rs"
    if adapted:
        old = 'if !session.port.launch(now_ms, links.style_column.is_some(), stateful_flag, SELECT) {'
        expr = old[4:-2]
        change(mount, old, f'''let active = {expr};
        session_cases("mount", &[SELECT as u64, stateful_flag as u64, active as u64]);
        if !active {{''')
        port = folder / "port.rs"
        end = "params.len() as u64, &mut call.0,\n    ).unwrap();"
        change(port, end, end + """
    super::session_cases("action", &[action.0.into(), p.actions.len() as u64, range.len.into(),
        params.len() as u64, match phase { 1 | 2 => 0, code => code.into() }]);""")
        before(state, "        assert_eq!(self.port.call(16, &mut msg), 0);", "        let old = self.now_ms;")
        before(state, "        msg[1] = result.is_ok() as u64;", "        let sampled = f64::from_bits(msg[0]);")
    else:
        old = 'if SELECT & crate::STATEFUL == 0 || !stateful_flag {'
        change(mount, old, f'''let skip = {old[3:-2]};
        session_cases("mount", &[SELECT as u64, stateful_flag as u64, (!skip) as u64]);
        if skip {{''')
        old = 'if params.len() != row.params.len as usize {'
        change(actions, old, f'''let wrong = {old[3:-2]};
        session_cases("action", &[id.0 as u64, plan.actions.len() as u64, row.params.len as u64,
                                  params.len() as u64, if wrong {{ 11 }} else {{ 0 }}]);
        if wrong {{''')
    before(state, '        result\n    }\n    fn invocation(', '''
        session_cases("sample", &[old.to_bits(), now.is_some() as u64, now.unwrap_or_default().to_bits(),
                      sampled.to_bits(), result.is_ok() as u64, self.now_ms.to_bits()]);''')
    if adapted:
        check = 'let status = checker.check(&self.plan, 1, row.ty, value);'
        change(settle, check, check + """
                session_cases_write(&self.plan, row.ty, value, &match status {
                    0 => Ok(()),
                    1 => Err(exact_core_eval::ValueError::Type),
                    2 => Err(exact_core_eval::ValueError::NonFinite),
                    3 => Err(exact_core_eval::ValueError::StringTooLong),
                    other => panic!("unexpected write status {other}"),
                });""")
    else:
        expr = 'check_value(&self.plan, row.ty, &value, false)'
        change(settle, expr, f"""{expr}.inspect_err(|e| session_cases_write(&self.plan, row.ty, &value, &Err(e.clone())))
                    .inspect(|_| session_cases_write(&self.plan, row.ty, &value, &Ok(())))""")
    if not adapted:
        # Bind each original predicate once. Pass its answer back to the original branch.
        text = settle.read_text()
        timer = text.split("let timer_updates = if ", 1)[1].split("\n            {", 1)[0]
        skip = text.split("let work = if ", 1)[1].split(" {", 1)[0]
        change(settle, "let timer_updates = if " + timer, f'''let timer_gate = {timer};
            let no_work = {skip};
            let tasks = timer_gate as u64 + 2 * (!no_work) as u64;
            let timer_updates = if timer_gate''')
        change(settle, "let work = if " + skip, "let work = if no_work")
        gate = "reads_changed || !locals.is_empty() || windows.is_some()"
        # Record both callback predicates from the original Rust and feed
        # those same decisions to the original branches.
        page = text.split('page_append: if ', 1)[1].split('Some(append::appended)', 1)[0].rstrip()
        member = 'DATA && !questions.is_empty()'
        change(settle, 'page_append: if ' + page, 'page_append: if want_page {')
        change(settle, 'member_questions: if ' + member, 'member_questions: if want_member')
        change(settle, 'if ' + gate + ' {', f'''let request = {gate};
                let want_page = request && ({page[:-1].rstrip()});
                let want_member = request && ({member});
                let answer = request as u32 + 2 * want_page as u32 + 4 * want_member as u32;
                if request {{''')
        outer = 'reads_changed || !outer.is_empty()'
        change(settle, "if " + outer + " {", f'''let render = if {outer} {{
                    match (&region.rows, &program) {{ (Some(_), Some(_)) => 1, _ => 2 }}
                }} else {{ 0 }};
                if render != 0 {{''')
        expr = text.split("let effects = ", 1)[1].split("\n            .then(", 1)[0]
        change(settle, "let effects = " + expr, f'''let effects = {expr};
            let effects = effects''')
        before(settle, '        let reply_outcome = match &reply {',
               '        let failed_reply = reply.as_ref().is_some_and(|(_, v)| v.is_err());')
        before(settle, '            if matches!(result, Ok(_) | Err(CoreVerdict::Refused(_))) {', '''
            let verdict = match &result { Ok(_) => 0, Err(CoreVerdict::Refused(_)) => 1, Err(_) => 2 };
            if verdict == 2 { session_cases("spend", &[failed_reply as u64, landed as u64, verdict, 0]); }''')
        before(settle, '                data.spent(cap, cause, outcome);', '''
                let disposition = if result.is_err() { 3 } else if outcome.is_err() { 2 } else { 1 };
                session_cases("spend", &[failed_reply as u64, landed as u64, verdict, disposition]);''')
    else:
        before(settle, '            if disposition != 0 {', '''
            session_cases("spend", &[failure.is_some() as u64, landed as u64, verdict as u64, disposition as u64]);''')
    before(settle, 'let timer_updates = if ', '''
            session_cases("prepare", &[SELECT as u64, DATA as u64, state.timers.len() as u64,
                          questions.len() as u64, mutation_changes.is_some() as u64, tasks as u64]);''')
    before(settle, 'let effects = effects\n', '''
            session_cases("effects", &[commands.len() as u64, timer_updates.len() as u64,
                          live_times.is_some() as u64, effects as u64]);''')
    before(settle, 'if request != 0 {' if adapted else 'if request {', '''
                session_cases("region", &[SELECT as u64, DATA as u64, reads_changed as u64,
                              (!locals.is_empty()) as u64, windows.is_some() as u64,
                              (!self.plan.resource_pages.is_empty()) as u64, (!questions.is_empty()) as u64,
                              answer as u64]);'''.replace('answer as u64', 'request as u64' if adapted else 'answer as u64'))
    rows = 'region.kept()' if adapted else 'region.rows'
    before(settle, 'if render != 0 {', f'''
                    session_cases("render", &[reads_changed as u64, (!outer.is_empty()) as u64,
                                  {rows}.is_some() as u64, program.is_some() as u64, render as u64]);''')
    # This fixture calls the private window selector without booting a session.
    signature = 'pub(super) fn windowed_parent<const SELECT: u32>(plan: &Plan, parent: exact_plan::NodesId) -> bool {'
    change(mount, signature, signature + '''
        let answer = observed_parent::<SELECT>(plan, parent);
        session_cases_parent(plan, parent, SELECT, answer);
        answer
    }
    fn observed_parent<const SELECT: u32>(plan: &Plan, parent: exact_plan::NodesId) -> bool {''')
