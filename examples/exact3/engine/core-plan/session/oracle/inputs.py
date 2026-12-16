"""Use the clock-limit test's original component and delta sequence."""
from pathlib import Path
import os
import json
import re
import shutil


def fixtures(rust, work):
    src = rust / "engine/core-plan"
    work_tests = (src / "src/state_work_tests.rs").read_text()
    case = work_tests.split("fn property_publication_visits_only_the_changed_binding() {",1)[1]
    build = case[:case.index("        let plan = compile(&source);")]
    (work / "publication_case.rs").write_text("{" + build + """
        let plan=contract::compile(&source).unwrap();
        run(&plan,0,&[Value::str("after")]);
    }
}""")
    state_pin = (Path(os.environ["RUST_TREE"]) / "engine/core-plan/src/state.rs").read_text()
    start = state_pin.index("#[derive(Clone, Copy)]\nstruct Derived {")
    (work / "derived_records.rs").write_text(state_pin[start:state_pin.index("enum Destination {", start)])
    mount_pin = (Path(os.environ["RUST_TREE"]) / "engine/core-plan/src/state/mount.rs").read_text()
    start = mount_pin.index("            Derived {\n                slot,")
    alias = mount_pin[start:mount_pin.index("\n        } else {", start)]
    (work / "derived_alias.rs").write_text(alias.replace("crate::PAGINATED", "exact_core_plan::PAGINATED"))
    start = state_pin.index("            let mut combined = Vec::with_capacity(ua.curried.len")
    stop = state_pin.index("            action = ua.target;", start)
    (work / "curry_reference.rs").write_text("{\n" + state_pin[start:stop] + "}\n")
    # Keep both pending-failure filters and the live position in their
    # original order. Integer tokens stand in for the borrowed payloads.
    original = (Path(os.environ["RUST_TREE"])/"engine/core-plan/src/state/settlement.rs").read_text()
    first = original.index("            let mut settled_view = state.settled_guard_resources.clone();")
    last = original.index("            if let (true, Some(mutations))", first)
    (work / "guard_begin.rs").write_text(original[first:last].strip().replace(
        "let mut settled_view =", "{ let mut settled_view =") + "\nsettled_view }\n")
    first = original.index("                                if is_reset {")
    last = original.index("\n                                }", first)
    (work / "guard_redirect.rs").write_text(original[first:last] + "\n}\n")
    for name, line in [("insert", "settled_view.insert(resource);"),
                       ("publish", "state.settled_guard_resources = next_settled_guard_resources;")]:
        assert original.count(line) == 1
        (work / f"guard_{name}.rs").write_text("{" + line + "}")
    # Preserve the pin's control flow and error construction. The
    # providers in door.rs return controlled observations and track calls.
    def span(start, end):
        a = original.index(start)
        return original[a:original.index(end, a)]
    # Bindings use the original match, trap tagging, theme and error
    # filter. A scalar marks the theme callback without a scene loan.
    shutil.copy(Path(__file__).with_name("bindings.rs"), work)
    shutil.copy(Path(__file__).parent / "adapter/binding_wire.rs", work)
    ask = span("                if let (true, Destination::Resource(resource))", "                    let resource = *resource;")
    scope = span("                if state.order_members {\n                    if let Destination::Derive",
                 "                let outcome = eval(state.run, &binding.body,")
    (work / "binding_scope.rs").write_text("{\n" + ask + "return 0x100000000; }\n" + scope + "scope.deriving.into() }")
    left = original.index("                let value = match outcome {\n                    Err(e)")
    body = original[left:original.index("                journal.append", left)]
    delivery = span("                match binding.target {\n                    Destination::Resource(_) => unreachable!",
                    "                        if let Err(err) = crate::field::publish::<SELECT>(")
    (work / "binding_outcome.rs").write_text("{\n" + body + delivery.replace("&self.plan", "&()") + """
                        Ok(value.unwrap_or(2).into())
                    }
                    Destination::Style(..) => Ok(4),
                    Destination::Derive(..) => Ok(5),
                }
    }""")
    reject = span("                            if !(SELECT & crate::CONTROLS", "\n                        }")
    (work / "binding_error.rs").write_text("{\n" + reject.replace("crate::CONTROLS", "exact_core_plan::CONTROLS") + "\nOk(()) }")
    state = span("        if SELECT & crate::STATEFUL == 0", "        let mut next_size")
    state = state.replace("self.state.parts_mut()", "self.state.as_mut().map(|s| (s, ()))")
    state = state.replace("let (state, font)", "self.plan.trace.note(1); let (state, _font)")
    door = span("        let (cap, reply) = if DATA", "        let reply_outcome")
    door = door.replace("delivered::door(&reply, &self.core)", "reply.as_ref()")
    door = door.replace("let data = state.data", "self.plan.trace.note(2); let data = state.data")
    account = span("        let account_landed = match", "        let operation =")
    routes = span("            let (reply, mutation_reply, member_reply)", "            let mutation_changes")
    body = (state + door + account + routes).replace("SELECT", "select").replace("DATA", "data_on")
    body = body.replace("crate::STATEFUL", "exact_core_plan::STATEFUL").replace("crate::WorkTarget", "WorkTarget")
    (work / "door_reference.rs").write_text("{\n" + body + """
        let route = match (reply.is_some(),mutation_reply.is_some(),member_reply.is_some()) {
            (false,false,false)=>14, (false,true,false)=>15, (true,false,false)=>16, (false,false,true)=>17,
            _=>panic!("multiple targets"),
        };
        Ok((route,account_landed.is_some()))
    }
""")
    # Keep the conditions and their order. Replace typed assignments
    # and provider calls with recording operations in this stock probe.
    finish = span("        if result.is_err() {\n            if let Some(prev) = pane_styles_before", "        Ok(self.rested(written))")
    finish = finish[:finish.index("        let commit =")] + "        trace.push(12);\n" + finish[finish.index("        #[cfg(not(exact_core_no_std))]\n        if let Some(store) = &state.settings"):]
    finish = finish[:finish.index("            for &id in &written")] + "            trace.push(13);\n        }\n"
    for old, new in [
        ("state.split_saved_styles = prev;", "trace.push(1);"),
        ("#[cfg(not(exact_core_no_std))]\n        if let Some(hook) = &state.action_hook", "if host && let Some(_) = hook"),
        ("hook.borrow_mut().commit_concluded(result.is_err());", "trace.push(if result.is_err() {3} else {2});"),
        ("let (prepared, written)", "let (_, _)"),
        ("const { SELECT & crate::ROOT_FONT != 0 }", "select & exact_core_plan::ROOT_FONT != 0"),
        ("font.size = size;", "trace.push(6);"),
        ("#[cfg(not(exact_core_no_std))]\n        {", "if host {"),
        ("state.pending_direct_slots.clear();", "trace.push(7);"),
        ("state.data.as_mut()", "book.as_mut()"),
        ("data.note_account_answer(resource, &value);", "trace.push(8);"),
        ("state.last_turn_reset = turn_did_reset;", "trace.push(if turn_did_reset {10} else {9});"),
        ("state.settled_guard_resources = next_settled_guard_resources;", "trace.push(11);"),
        ("#[cfg(not(exact_core_no_std))]\n        if let Some(store) = &state.settings", "if host && let Some(_) = store"),
    ]:
        assert finish.count(old)==1, old
        finish=finish.replace(old,new)
    (work / "finish_reference.rs").write_text("{\n"+finish+"        trace.push(14);\n        Ok(())\n}\n")
    def condition(prefix):
        return original.split(prefix,1)[1].split(" {\n",1)[0].strip()
    prepare = condition("if reads_changed || !locals")
    assert prepare==".is_empty() || windows.is_some()"
    prepare = "reads_changed || !locals"+prepare
    render = "reads_changed || !outer"+condition("if reads_changed || !outer")
    page = original.split("page_append: if ",1)[1].split("Some(append::appended)",1)[0].strip().removesuffix("{").strip()
    page = page.replace("const { DATA && SELECT & crate::PAGINATED != 0 }", "(data && select & exact_core_plan::PAGINATED != 0)").replace("self.plan.resource_pages","pages")
    member = condition("member_questions: if ").replace("DATA","data")
    (work / "region_reference.rs").write_text("""
fn gate(select:u32,data:bool,reads_changed:bool,local:bool,available:bool,page:bool,ask:bool) -> u32 {
    let locals=&[();1][..local as usize];
    let windows=(select & exact_core_plan::WINDOWS != 0 && available).then_some(());
    let pages=&[();1][..page as usize];
    let questions=&[();1][..ask as usize];
    if """ + prepare + """ {
        1 + 2 * (""" + page + """) as u32 + 4 * (""" + member + """) as u32
    } else {0}
}
fn render(reads_changed:bool,written:bool,rows:bool,program:bool) -> u32 {
    let outer=&[();1][..written as usize];
    if """ + render + """ {
        match (rows.then_some(()),program.then_some(())) { (Some(_),Some(_))=>1,_=>2 }
    } else {0}
}
""")
    # Retain short circuiting and count the query into the real turn.
    # The independent oracle uses a Cell in place of that callback.
    timer = original.split("let timer_updates = if ",1)[1].split("\n            {",1)[0]
    timer = timer.replace("const { SELECT & crate::TIMERS != 0 }","(select & exact_core_plan::TIMERS != 0)")
    work_gate = original.split("let work = if ",1)[1].split(" {\n",1)[0].replace("DATA", "data")
    styles = original.split("let needs_pane_styles = ",1)[1].split(";",1)[0].replace("self.plan.","plan.")
    effects = original.split("let effects = ",1)[1].split(".then(",1)[0].strip()
    before = original[original.index("            before_settlement(turn, state)?;"):]
    before = before[:before.index("            let staged_router")]
    before = before.replace("crate::vocab::PropId::Popover as u16", "0u16")
    (work / "effects_reference.rs").write_text("""
fn before_reference(n: usize, reject: usize, fail: bool) -> (u64, u64, u64) {
    use exact_plan::Value;
    struct Probe { validate_dialog_commands: bool }
    struct Turn { calls: u64, checks: u64 }
    impl Turn {
        fn has_dialog_target(&mut self, id: &str, _:u16) -> bool {
            self.checks+=1;
            id=="present"
        }
    }
    enum CoreFault { InvalidPlan, Refused }
    let turn=&mut Turn { calls: 0, checks: 0 };
    let state=&Probe {validate_dialog_commands:true};
    let commands = (0..n).map(|i| (String::from("showModal"),
        vec![Value::str(if i==reject {"missing"} else {"present"})])).collect::<Vec<_>>();
    let before_settlement = |t:&mut Turn, _:&Probe| {
        t.calls+=1;
        if fail {Err(CoreFault::Refused)} else {Ok(())}
    };
    let result=(|| {
""" + before + """
        Ok(())
    })();
    (turn.calls,turn.checks,match result {
        Ok(()) => 0, Err(CoreFault::Refused) => 1, Err(CoreFault::InvalidPlan) => 2
    })
}

struct State {
    timers: Vec<()>,
    split_saved_styles: Styles,
}
struct Styles {
    modal_bounds: Vec<()>,
    saved: Vec<()>,
    overwritten: bool,
}
impl Styles {
    fn any_saved_pane_overwritten(&self, turn:&std::cell::Cell<u64>) -> bool {
        turn.set(turn.get()+1);
        self.overwritten
    }
}
struct SplitPlan { route_splits: Vec<()> }
fn reference(select:u32, data:bool, input:&[u64]) -> (u64,u64,u64,u64) {
    let count = |n:usize| vec![();input[n] as usize];
    let flag = |n:usize| (input[n]!=0).then_some(());
    let state = State { timers:count(0), split_saved_styles:Styles {
        modal_bounds: count(6), saved: count(7), overwritten: input[8]!=0,
    }};
    let questions=count(1);
    let mutation_changes=flag(2);
    let plan=SplitPlan { route_splits:count(3) };
    let staged_router=flag(4);
    let demands=count(5);
    let commands=count(9);
    let timer_updates=count(10);
    let live_times=flag(11);
    let turn=&std::cell::Cell::new(0);
    let gate="""+timer+""";
    let skip="""+work_gate+""";
    let apply="""+styles+""";
    let allocate="""+effects+""";
    (gate as u64+2*(!skip) as u64, turn.get(), apply as u64, allocate as u64)
}
""")
    filters = original.split("                let owed = data\n")[1:]
    assert len(filters)==2
    resources, members = [block[:block.index("});")+3].replace(".pending_failures()", "")
                          .replace("crate::WorkTarget", "WorkTarget") for block in filters]
    page = original[original.index("                    if SELECT & crate::PAGINATED", original.index("owed.chain(live)")):]
    page = page[:page.index("let mut scope")].replace("crate::PAGINATED", "PAGINATED").replace(
        "self\n                            .plan","plan").replace("SELECT","select")
    (work / "reply_order.rs").write_text("""
fn reference(plan:&Plan, select:u32, input:&[(WorkTarget,u64,usize)], has:bool) -> Vec<u64> {
    let (data, tail)=input.split_at(input.len()-has as usize);
    let mut result=Vec::new();
    let owed = data
""" + resources + """
    let live=tail.first().and_then(|&(target,_,pos)|match target {
        WorkTarget::Resource(r)=>Some((r,Err::<(),usize>(pos),true)),
        _=>None,
    });
    for (resource, answer, is_live) in owed.chain(live) {
        let kind:u64 =
""" + page + """
            3
        } else if is_live { 2 } else { 1 };
        result.push((kind<<32) | answer.unwrap_err() as u64);
    }
    let owed = data
""" + members + """
    let member_reply=tail.first().and_then(|&(target,_,pos)|match target {
        WorkTarget::Member{family,id}=>Some((family,id,Err::<(),usize>(pos))),
        _=>None,
    });
    for (_,_,answer) in owed.chain(member_reply) {
        result.push((4<<32)|answer.unwrap_err() as u64);
    }
    result
}
""")
    shutil.copy(Path(__file__).with_name("adapter") / "answer_pages.rs",work)
    route_input=(src/"src/tests.rs").read_text().split('let route_src = r#"',1)[1].split('"#;',1)[0]
    (work / "urls.contract").write_text(route_input)
    shutil.copy(Path(__file__).resolve().parents[2] / "vendor/engine/core-route/oracle/adapter/wire.rs", work)
    settle=(src/"src/state/settlement.rs").read_text()
    if "port::window_url" in settle:
        (work / "url_reference.rs").write_text("""
{
    if !exact_core_plan::Session::cp_window_check(plan, routes, name, &mut commands[0].1, reset, guards)? {
        commands.clear();
    }
}
""")
    else:
        start=settle.index("            if let Some(routes) = state.routes.as_ref()",settle.index("// Pre-commit"))
        validation=settle[start:settle.index("            let clock =",start)].replace("state.routes.as_ref()", "routes")
        start=settle.index('            if did_reset && !self.plan.route_guards.is_empty() {\n                commands.retain')
        filtering=settle[start:settle.index("            turn_did_reset =",start)].replace("did_reset && !self.plan.route_guards.is_empty()", "reset && guards")
        (work / "url_reference.rs").write_text("{\n"+validation+filtering+"}\n")
    link = (rust / "engine/core-link/tests/components.rs").read_text()
    framed = link.split("fn slice_b_framed_components_execute_natively_and_match_inline_parity()", 1)[1]
    (work / "forward.contract").write_text(framed.split('let app_src = r#"', 1)[1].split('"#;', 1)[0])
    clock = (src / "tests/state.rs").read_text().split("fn the_clock_limit_holds_with_and_without_state()",1)[1]
    declared, = re.findall(r'("component App(?:\\.|[^"\\])*")', clock)
    (work / "state.contract").write_text(json.loads(declared))
    deltas = re.findall(r"s\.advance\(([^)]+)\)", clock)
    assert deltas and "MAX - 1." in clock and "/apps/hello/app.contract" in clock
    (work / "deltas.rs").write_text("[" + ",".join(deltas) + "]")
    routes = (src / "tests/routes.rs").read_text()
    route = re.search(r'contract::compile\(("routes nav(?:\\.|[^"\\])*")\)', routes)
    (work / "route.contract").write_text(json.loads(route[1]))
    source = (src / "tests/expressions.rs").read_text()
    numeric = source.split("fn division_is_ieee_and_a_non_finite_quotient_refuses_the_turn()", 1)[1]
    contract, = re.findall(r'let source = r#"(.*?)"#;', numeric, re.S)
    (work / "division.contract").write_text(contract)
    timers = (src / "src/state/timers.rs").read_text()
    rekey = timers.split("fn reschedule_live_due_preserves_rekeyed_repeating_timer_phase()", 1)[1]
    contract = re.search(r'contract::compile\(\s*r#"(.*?)"#', rekey, re.S)
    (work / "rekey.contract").write_text(contract[1])
    pages = (src / "src/state/list/work_tests/page_tests.rs").read_text()
    feed, = re.findall(r'const FEED: &str = r#"(.*?)"#;', pages, re.S)
    (work / "page.contract").write_text(feed)
    visible = pages.split("fn a_visible_failure_read_must_match_the_failed_end_of_the_feed()", 1)[1]
    (work / "visible.contract").write_text(visible.split('r#"', 1)[1].split('"#;', 1)[0])
    hooks = (src / "src/state/hooks.rs").read_text()
    if "self.port.component_chain(" in hooks:
        # The overlay exposes the private method for direct differential reads.
        chain = "fn read_chain(s:&Session,_:&Plan,id:SlotId)->Vec<u32>{s.component_use_chain(id)}"
    else:
        start = hooks.index("    fn component_use_chain(")
        end = hooks.index("\n    }", start) + len("\n    }")
        method = hooks[start:end]
        chain = ("struct OriginalChain<'a>{core:&'a exact_core::CoreSession,plan:&'a Plan}\n"
                 "impl OriginalChain<'_> {\n" + method + "\n}\n"
                 "fn read_chain(s:&Session,p:&Plan,id:SlotId)->Vec<u32>{"
                 "OriginalChain{core:s.core(),plan:p}.component_use_chain(id)}")
    (work / "chain.rs").write_text(chain + "\n")
    # Exercise the actual guard prefix independently of the lowered
    # evaluator. Even in the overlay, take this oracle from the pin.
    # Extract the pinned disposition policy without constructing an
    # artificial ticket or modifying the product's private interface.
    settlement = (Path(os.environ["RUST_TREE"]) / "engine/core-plan/src/state/settlement.rs").read_text()
    original_state=(Path(os.environ["RUST_TREE"])/"engine/core-plan/src/state.rs").read_text()
    start=original_state.index("fn admits(state: &State, plan: &Plan, writes:")
    original=original_state[start:original_state.index("\n}",start)+2]
    first=settlement.index("            if !admits(state, &self.plan, &final_writes)")
    last=settlement.index("            if const { SELECT & crate::ROOT_FONT",first)
    (work/"original_route.rs").write_text(original+"""
impl Session {
    fn check(&self,state:&State,final_writes:BTreeMap<SlotsId,Value>,
             action_did_reset:bool) -> Result<bool,()> {
""" + settlement[first:last] + """
        Ok(did_reset)
    }
}
""")
    shutil.copy(Path(__file__).with_name("route_gate.rs"),work/"route_gate.rs")
    first=settlement.index("            let mutation_changes = if DATA")
    last=settlement.index("            // Check router admission",first)
    (work/"original_mutation.rs").write_text("""
impl Session {
    #[allow(unused_mut,unused_variables)]
    fn check<const DATA:bool>(&self,state:&State,mut writes:Vec<(u32,Value)>,
        demands:&mut BTreeMap<usize,Demand>)->Result<(),u64> {
        let (sends,head,mutation_reply)=((),(),());
""" + settlement[first:last] + """
        Ok(())
    }
}
""")
    shutil.copy(Path(__file__).with_name("mutation_step.rs"),work/"mutation_step.rs")
    first=settlement.index("            for (id, value) in final_writes")
    last=settlement.index("            let mut names =",first)
    clock=settlement.index("            let clock_changed = state.now_ms")
    read=settlement.index("            let mut affected =",clock)
    (work/"original_candidate.rs").write_text("""
fn changed(state:&State)->bool {
""" + settlement[clock:read] + """
    clock_changed
}
impl Session {
    fn apply(&self,state:&State,final_writes:BTreeMap<SlotsId,u64>,
             candidate:Writes,context:Context)->Result<(),u32> {
        let (turn,mut affected,mut locals)=((),(),());
""" + settlement[first:last] + """
        Ok(())
    }
}
""")
    shutil.copy(Path(__file__).with_name("candidate_stage.rs"),work/"candidate_stage.rs")
    first=settlement.index("            if const { SELECT & crate::ROOT_FONT")
    last=settlement.index("            let clock =",first)
    (work/"original_precommit.rs").write_text("""
fn original<const SELECT:u32>(state:&State,font:&Option<Box<Font>>,
              supplied:&mut Vec<Command>,seen:&mut u64)->Result<(),u64>{
    let mut commands=std::mem::take(supplied);
    let mut next_size=None;
    let (turn,mut journal)=((),());
    let result=(|| {
""" + settlement[first:last] + """
        Ok(())
    })();
    *supplied=commands;
    *seen=next_size.unwrap_or(0);
    result
}
""")
    shutil.copy(Path(__file__).with_name("precommit.rs"),work/"precommit.rs")
    first=settlement.index("                if let Some(router_slot) = self.plan.router")
    last=settlement.index("                        match guards::evaluate_active_and_tabs",first)
    (work/"original_guard_view.rs").write_text("""
impl Session {
    fn read(&self,candidate:&Candidate,state:&State,hold_slot_idx:Option<usize>)->Option<(Value,bool)>{
""" + settlement[first:last] + """
                return Some((router_val,was_holding));
            }
        }
        None
    }
}
""")
    shutil.copy(Path(__file__).with_name("guard_view.rs"),work/"guard_view.rs")
    marker="    for (i, row) in p.slots.iter().enumerate() {"
    assert mount_pin.count(marker)==2
    for late, first in enumerate((mount_pin.index(marker),mount_pin.rindex(marker))):
        end=mount_pin.index("\n    }",first)+6
        (work/f"original_init_step_{late}.rs").write_text("{\n"+mount_pin[first:end]+"\n}")
    for i,(start,end) in enumerate((
        ("    for (i, row) in p.derives.iter().enumerate().filter", "    for (i, row) in p.slots.iter().enumerate()"),
        ("    for row in &p.actions {","    let mut links = links;"),
    )):
        first=mount_pin.index(start)
        code=mount_pin[first:mount_pin.index(end,first)].replace("crate::TIMERS","exact_core_plan::TIMERS")
        (work/f"original_program_{i}.rs").write_text("{"+code+"}")
    region_pin=(Path(os.environ["RUST_TREE"])/"engine/core-plan/src/regions.rs").read_text()
    first=region_pin.index("impl crate::Links {",region_pin.index("fn check<"))
    code=region_pin[first:region_pin.index("\n}",first)+2]
    (work/"original_regboot_links.rs").write_text(code.replace("crate::","").replace("vocab::","exact_core_plan::vocab::"))
    first=mount_pin.index("        let link = links\n            .selected_regions")
    code=mount_pin[first:mount_pin.index("        let base = link.kept.map",first)]
    (work/"original_regboot_mount.rs").write_text("{"+code.replace("crate::","")+
        "Ok([(link.shape)().into(),link.direct.into(),keyed.is_some().into(),windows.is_some().into(),positions.into()])}")
    first=mount_pin.index("            let b = p.binding(index);",mount_pin.index("    let mut fields = Vec::with_capacity(order.len());"))
    code=mount_pin[first:mount_pin.index("\n        }\n        fields.push(bindings);",first)]
    (work/"original_fieldboot.rs").write_text("{"+code.replace("crate::","")+"}")
    first=mount_pin.index("                let target = if let Some(forms) = forms {")
    code=mount_pin[first:mount_pin.index("\n            }\n            if let Some((parent, cut, ..)) = &region",first)]
    (work/"original_publish_step.rs").write_text("{"+code.replace("crate::","")+"}")
    first=mount_pin.index("            if let Some((parent, cut, ..)) = &region {")
    code=mount_pin[first:mount_pin.index("\n            Ok(())",first)]
    (work/"original_attach_loop.rs").write_text("{"+code+"}")
    first=mount_pin.index("            let parent = owner.ok_or(CoreFault::InvalidPlan)?;",first)
    code=mount_pin[first:mount_pin.index("                    let (mut windows, landing) =",first)]
    # Stop at the requested provider. The window path also needs its kept link.
    first=mount_pin.index("region_links.kept.ok_or(",first)
    kept=mount_pin[first:mount_pin.index(",",first)]
    (work/"original_attach_finish.rs").write_text("{"+code.replace("crate::WINDOWS","WINDOWS")+
        kept+"; 3 }, _=>2 }; Ok((program,parent))}")
    first=mount_pin.index("        if let Some(columns) = links.selected_columns::<SELECT>() {")
    body=mount_pin[first:mount_pin.index("\n    };",first)]
    (work/"original_bootfinish_stage.rs").write_text("{"+body.replace("Ok((work, live_times))","Ok::<_,u32>((work, live_times))")+"}")
    first=mount_pin.index("    if let Some(live_times) = live_times {",first)
    (work/"original_bootfinish_install.rs").write_text("{"+mount_pin[first:mount_pin.index("    session.state = if const",first)]+"}")
    links_pin=(Path(os.environ["RUST_TREE"])/"engine/core-plan/src/links.rs").read_text()
    first=links_pin.index("impl RouteLinks {")
    code=links_pin[first:links_pin.index("\n}",first)+2]
    (work/"original_router_admits.rs").write_text(code.replace("exact_core_eval::routes::Routes","Routes").replace("exact_plan::Value","u32"))
    first=mount_pin.index("    let (routes, router) = if p.router.is_some() {")
    code=mount_pin[first:mount_pin.index("    let lower = links.body;",first)]
    (work/"original_router_launch.rs").write_text("{"+code+
        "assert_eq!(routes.is_some(),check.is_some());Ok([routes.is_some().into(),router.unwrap_or_default().into(),journal.len() as u64])}")
    admission_pin=(Path(os.environ["RUST_TREE"])/"engine/core-plan/src/admission_support.rs").read_text()
    first=admission_pin.index("pub fn needs_data(")
    (work/"original_sourcegate.rs").write_text(admission_pin[first:admission_pin.index("\n}",admission_pin.index("pub fn uses_data("))+2])
    first=mount_pin.index("        data: if !DATA || !crate::uses_data(p, used) {")
    code=mount_pin[first:mount_pin.index("    let changes = BTreeMap::new();",first)]
    (work/"original_seed_step.rs").write_text("{let mut state=State{"+code.replace("crate::","")+"Ok(state)}")
    reload_pin=(Path(os.environ["RUST_TREE"])/"engine/core-plan/src/state/terminal_reload.rs").read_text()
    first=reload_pin.index("pub(super) fn match_carried_resource")
    (work/"original_resource.rs").write_text(reload_pin[first:reload_pin.index("\n}",first)+2])
    shutil.copy(Path(__file__).with_name("resource_step.rs"),work)
    first=reload_pin.index("pub(super) fn filter_open_modals(")
    (work/"original_modal_step.rs").write_text(reload_pin[first:reload_pin.index("\n}",first)+2].replace("crate::literal_value","literal_value"))
    selection_pin=(Path(os.environ["RUST_TREE"])/"engine/core-plan/src/state/selection.rs").read_text()
    first=selection_pin.index("pub fn direct(")
    (work/"original_direct.rs").write_text(selection_pin[first:selection_pin.index("\n}",first)+2])
    first=mount_pin.index("        let row = &p.derives[index];")
    code=mount_pin[first:mount_pin.index("\n    };",first)]
    (work/"original_rootderive.rs").write_text("{"+code.replace("crate::PAGINATED","PAGINATED")+"}")
    first=selection_pin.index("pub fn needs_session(")
    (work/"original_setup_selection.rs").write_text(selection_pin[first:selection_pin.index("\n}",first)+2].replace("crate::Counts","Counts"))
    first=mount_pin.index("            if SELECT & crate::BORDERS != 0 {")
    border=mount_pin[first:mount_pin.index(",\n            root_font::readers",first)]
    first=mount_pin.index("    let core = &mut session.core;")
    callbacks=mount_pin[first:mount_pin.index("    let driver = selection::build_layout_driver",first)]
    first=mount_pin.index("    let stateful_flag = needs_session(")
    operands=mount_pin[first:mount_pin.index("    let layout = translate::scene",first)]
    first=mount_pin.index("                p.node(order[i])")
    named=mount_pin[first:mount_pin.index("\n            })",first)]
    code="{let borders="+border+";"+callbacks+"core.mark(5);"+operands+"let named="+named+";"+(
        "[borders.is_some().into(),core.0,session.styles.map_or(0,|v|1+u64::from(v)),named.into()]}")
    (work/"original_setup.rs").write_text(code.replace("crate::",""))
    shutil.copy(Path(__file__).with_name("setup_step.rs"),work)
    shutil.copy(Path(__file__).with_name("rootderive_step.rs"),work)
    shutil.copy(Path(__file__).with_name("modal_step.rs"),work)
    shutil.copy(Path(__file__).with_name("seed_step.rs"),work)
    shutil.copy(Path(__file__).with_name("sourcegate_step.rs"),work)
    shutil.copy(Path(__file__).with_name("router_step.rs"),work)
    shutil.copy(Path(__file__).with_name("bootfinish_step.rs"),work)
    shutil.copy(Path(__file__).with_name("attach_step.rs"),work)
    shutil.copy(Path(__file__).with_name("publish_step.rs"),work)
    shutil.copy(Path(__file__).with_name("fieldboot_step.rs"),work)
    shutil.copy(Path(__file__).with_name("regboot_step.rs"),work)
    shutil.copy(Path(__file__).with_name("program_step.rs"),work)
    shutil.copy(Path(__file__).with_name("init_step.rs"),work)
    first = mount_pin.index("        let value = if CARRY {")
    last = mount_pin.index("\n        state\n            .graph", first)
    (work / "original_carry_slot.rs").write_text("""
fn original<const CARRY:bool>(p:&Plan,mut carry:Option<&mut Seed>)->Value{
    let i=41;
    let row=Row{name:0,ty:0};
    let init_value=Value(7);
""" + mount_pin[first:last] + """
    value
}
""")
    shutil.copy(Path(__file__).with_name("carry_slot.rs"), work)
    first = mount_pin.index("    if state.route_guards.is_empty() {")
    last = mount_pin.index("\n    for (i, row) in p.slots.iter().enumerate()", first)
    (work / "original_boot_step.rs").write_text("""
fn original<const DATA:bool,const CARRY:bool>(p:&Plan,mode:u64)->[u64;5]{
    const SELECT:u32=0;
    p.log.set(0);
    let mut state=State{route_guards:if p.flags&1!=0 {vec![0]}else{vec![]},
        graph:Graph{slots:[Slot{value:0},Slot{value:0}]}};
    let kept_seed=(p.flags&2!=0).then_some(&Kept);
    let mut seed=Seed{carry:(),report:Report{carried_resources:0}};
    let mut carry=(p.flags&8!=0).then_some(&mut seed);
    let root_order:Vec<usize>=match mode{1=>vec![0,1],2=>vec![],3=>vec![3,1,0,2],_=>vec![0,2,3,1]};
    let mut questions=Questions::new();
    let changes=();
    let mut journal=();
    let core=&mut ();
    let result=(||->Result<(),u64>{
""" + mount_pin[first:last] + """
        Ok(())
    })();
    [result.err().unwrap_or(0),p.log.get(),state.graph.slots[0].value,state.graph.slots[1].value,
     seed.report.carried_resources]
}
""")
    shutil.copy(Path(__file__).with_name("boot_step.rs"), work)
    design=(Path(os.environ["RUST_TREE"])/"engine/core-plan/src/state/hooks.rs").read_text()
    first=design.index("                if let Some((id, ctx)) = self.occurrence(slot)", design.index("    pub fn replace_design_plan("))
    last=design.index("                let order = reader.child_order(slot);",first)
    (work/"original_design.rs").write_text("""
impl Design {
    fn resolve(&self,slot:u32)->Vec<(u32,NodesId,Option<u64>)>{
        let mut mounted_slots=Vec::new();
""" + design[first:last] + """
        mounted_slots
    }
}
""")
    shutil.copy(Path(__file__).with_name("design_site.rs"),work/"design_site.rs")
    first=design.index("        let baked = next_styles",last)
    last=design.index("\n    }",first)
    (work/"original_design_turn.rs").write_text("""
impl Session {
    fn apply<const SELECT:u32>(&mut self,next_styles:Option<Option<Styles>>,plan:u64,links:Links,
                updates:Vec<Update>,dynamic:Vec<Update>)->Result<(),String>{
""" + design[first:last] + """
    }
}
""")
    shutil.copy(Path(__file__).with_name("design_turn.rs"),work/"design_turn.rs")
    begin = settlement.index("        let reply_outcome =")
    end = settlement.index("        #[cfg", begin)
    consume = settlement.index("            if matches!(result, Ok(_) | Err(CoreVerdict::Refused(_)))")
    cause = settlement.index("                let cause = result", consume)
    decide = settlement.index("                let outcome = match (&result, &reply_outcome)")
    spent = settlement.index("                data.spent(", decide)
    (work / "spent.rs").write_text("""
fn original_spend(failed: bool, landed: bool, verdict: u64) -> u64 {
    use exact_core::{CoreVerdict, CoreFault, RefusalCause};
    let answer = if failed { Err(exact_core_data::Failure::unspecified()) } else { Ok(()) };
    let reply = Some(((), answer));
    let result = match verdict {
        0 => Ok(()),
        1 => Err(CoreVerdict::Refused(RefusalCause::Fault(CoreFault::InvalidPlan))),
        _ => Err(CoreVerdict::ResourceExhausted),
    };
""" + settlement[begin:end] + settlement[consume:cause] + settlement[decide:spent] + """
        match outcome { Ok(()) => 1, Err(Some(_)) => 2, Err(None) => 3 }
    } else { 0 }
}
""")
    # Keep both original decisions intact. The small test receiver
    # supplies the guard verdict and records calls to candidate.stage.
    start = settlement.index("                    let is_pre_guard_derive =")
    stop = settlement.index("                    if !is_pre_guard_derive", start)
    arms = settlement.index("                            guards::GuardEval::Refused =>")
    close = settlement.index("\n                    }\n                }\n            }\n            if did_reset", arms)
    (work / "guard.rs").write_text("""
fn original_before(derive: bool, router_slot_idx: Option<usize>, hold_slot_idx: Option<usize>, reads: &[usize]) -> bool {
    enum Destination { Derive(()), Other }
    struct Binding<'a> { target: Destination, reads: &'a [usize] }
    let binding = Binding { target: if derive { Destination::Derive(()) } else { Destination::Other }, reads };
""" + settlement[start:stop] + """
    is_pre_guard_derive
}
mod guard_test {
    use super::{Value, SlotsId, ActionError};
    use exact_core::CoreFault;
    use std::collections::BTreeMap;
    mod guards {
        use super::{Value,SlotsId};
        pub enum GuardEval {
            Refused, Hold { hold_slot: Option<SlotsId> }, Allow { hold_slot: Option<SlotsId> },
            Redirect { router: Value, hold_slot: Option<SlotsId>, is_reset: bool },
        }
    }
    struct Stages(u64);
    impl Stages {
        fn stage<F>(&mut self, _: &(), _: (), id: usize, value: Value, _: &mut (), _: F) -> Result<(),CoreFault> {
            self.0 |= match (id, value) {
                (1, Value::Bool(true)) => 2,
                (1, Value::Bool(false)) => 4,
                (2, Value::Unit) if self.0 == 0 => 8,
                _ => panic!("guard write out of order"),
            };
            Ok(())
        }
    }
    struct Probe { plan: () }
    struct Input { graph: (), admitted: bool }
    fn admits(state: &Input, _: &(), slots: &BTreeMap<SlotsId,Value>) -> bool {
        assert_eq!(slots.get(&SlotsId(2)), Some(&Value::Unit));
        state.admitted
    }
    impl Probe {
        fn writes(&self, kind: u64, slot: bool, was_holding: bool, is_reset: bool, admitted: bool) -> Result<u64,CoreFault> {
            let router_slot = SlotsId(2);
            let hold_slot = slot.then_some(SlotsId(1));
            let mut settled_view = vec![1];
            let mut did_reset = false;
            let turn = ();
            let mut affected = ();
            let state = &Input { graph: (), admitted };
            let mut candidate = Stages(0);
            let refuse = |_:ActionError, fault| fault;
            let verdict = match kind {
                0 => guards::GuardEval::Refused,
                1 => guards::GuardEval::Hold { hold_slot },
                2 => guards::GuardEval::Allow { hold_slot },
                _ => guards::GuardEval::Redirect { router: Value::Unit, hold_slot, is_reset }
            };
            match verdict {
""" + settlement[arms:close] + """
            assert_eq!(did_reset, settled_view.is_empty());
            Ok(candidate.0 | ((did_reset as u64) << 4))
        }
    }
    pub fn writes(kind: u64, flags: u64) -> u64 {
        Probe { plan: () }.writes(kind, flags&1!=0, flags&2!=0, flags&4!=0, flags&8!=0).unwrap_or(1)
    }
}
""")
    # Reuse the four validation prefixes verbatim. A tiny receiver
    # supplies the declared writes, root cells and component owner.
    image = (Path(os.environ["RUST_TREE"]) / "engine/core-plan/src/state.rs").read_text().split("impl<const DATA: bool> Scope for Image", 1)[1]
    # Keep both callback bodies intact. The small test receiver
    # supplies a graph loan and records whether the original asked
    # for the forward source or a page projection.
    def callback(name):
        start = image.index("    fn " + name + "(")
        return image[start:image.index("\n    }", start)+6]
    (work / "data_callbacks.rs").write_text(
        "impl<const DATA:bool> Reader<'_, DATA> {\n" +
        "\n".join(callback(name) for name in ["mutation", "mutation_failure", "resource_failure", "resource"]) +
        "\n}\n")
    (work / "image.rs").write_text("""
mod image {
    use exact_plan::SlotsId;
    use exact_core_eval::Trap;
    use std::{cell::Cell,collections::{BTreeMap,BTreeSet}};
    type Value = u32;
    use exact_core::demand::{CellId, bindings::{Bindings, Source}};
    type Graph = Bindings<Value, (), ()>;
    enum Alias { Slot, Projection(()) }
    struct Derived { slot:SlotsId, alias:Option<Alias> }
    struct Data(Cell<bool>);
    impl Data {
        fn projected(&self, _:usize, _:usize, _:Option<()>) -> Option<Value> {
            self.0.set(true);
            None
        }
    }
    struct State {
        graph:Graph, derives:Vec<Option<Derived>>, data:Option<Data>,
        pending_direct_slots:Vec<(SlotsId, Value)>
    }
    struct Context(Option<Value>);
    impl Context {
        fn owner_slot(&self, _:u32) -> Option<((),&Value)> { self.0.as_ref().map(|v| ((),v)) }
    }
    struct Image<'a,const DATA:bool> {
        state: State, reads:BTreeSet<usize>, changes:&'a BTreeMap<usize,Value>,
        context:Context, questions:Option<()>, deriving:u32,
    }
    impl<'a,const DATA:bool> Image<'a,DATA> {
""" + callback("slot") + "\n" + callback("derive") + """
        fn new(bits:u64, changes:&'a BTreeMap<usize,Value>) -> Self {
            Self {
                state:State {
                    graph: {
                        let mut graph = Graph::new(8);
                        if bits&5!=0 {
                            graph.slots.push(Source {cell:(bits&1==0).then_some(CellId(0)),value:2});
                        }
                        graph
                    },
                    derives:Vec::new(), data:Some(Data(Cell::new(false))),
                    pending_direct_slots:if bits&16!=0 {vec![(SlotsId(0),3)]} else {vec![]},
                },
                reads:BTreeSet::new(),
                changes,
                context:Context((bits&2!=0).then_some(1)), questions:None, deriving:u32::MAX,
            }
        }
    }
    pub fn read(bits:u64) -> u64 {
        let changes=if bits&8!=0 {BTreeMap::from([(0,2)])} else {BTreeMap::new()};
        let mut img = Image::<true>::new(bits, &changes);
        let value = img.slot(SlotsId(0), 9);
        assert_eq!(img.reads.contains(&0), bits&5==4);
        match value {
            Ok(v) => v.into(),
            Err(Trap::BadScope {pc:9,depth:0}) => 19,
            Err(Trap::Malformed {pc:9}) => 8,
            Err(e) => panic!("read {e:?}"),
        }
    }
    pub fn subscriptions() {
        for id in 0..8 {
            for bits in 0..32u64 {
                let mut changes = BTreeMap::from([(8, 4), (15, 4)]);
                if bits&8!=0 { changes.insert(id, 4); }
                let mut image = Image::<true>::new(bits, &changes);
                for i in 0..id {
                    image.state.graph.slots.insert(0, Source {cell:Some(CellId(i)), value:2});
                }
                if let Some((key,_)) = image.state.pending_direct_slots.first_mut() {
                    *key = SlotsId(id as u32);
                }
                image.reads.extend([1, 3, 5, 0x100000001, usize::MAX]);
                let mut keys = image.reads.iter().map(|&i| i as u64).collect::<Vec<_>>();
                let size = keys.len() as u64;
                keys.extend(changes.keys().map(|&i| i as u64));
                let source = match image.slot(SlotsId(id as u32), 9) {
                    Ok(v) => v.into(),
                    Err(Trap::BadScope {pc:9,depth:0}) => 19,
                    Err(Trap::Malformed {pc:9}) => 8,
                    Err(e) => panic!("read {e:?}"),
                };
                let mut out = vec![source, image.reads.len() as u64];
                out.extend(image.reads.iter().map(|&i| i as u64));
                super::record("image_reads", 127, "", &keys, &[id as u64, bits&!8, size], 0, &out);
            }
        }
    }
    fn lookup<const DATA:bool>(id:u32, deriving:u32, kind:u64) -> u64 {
        let changes=BTreeMap::new();
        let mut img = Image::<DATA>::new(4,&changes);
        img.deriving = deriving;
        img.state.derives.resize_with(3,||None);
        if kind != 3 {
            img.state.derives[id as usize] = Some(Derived {
                slot:SlotsId(0),
                alias:match kind {0=>None,1=>Some(Alias::Slot),_=>Some(Alias::Projection(()))},
            });
        }
        match img.derive(id, 9) {
            Ok(2) => u64::from(img.reads.contains(&7)) | (u64::from(img.state.data.unwrap().0.get()) << 1),
            Err(Trap::Malformed {pc:9}) => 8,
            other => panic!("alias {other:?}"),
        }
    }
    pub fn derive(id:u32, deriving:u32, kind:u64, linked:bool) -> u64 {
        if linked {lookup::<true>(id,deriving,kind)} else {lookup::<false>(id,deriving,kind)}
    }
}
""")
    def prefix(name, end):
        body = image.split(f"    fn {name}(", 1)[1].split("Result<(), Trap> {", 1)[1]
        return body[:body.index(end)]
    (work / "access.rs").write_text("""
mod access {
    use exact_plan::SlotsId;
    use exact_core_eval::Trap;
    struct Row {slot: SlotsId}
    struct Plan {mutations: [Row;1], writes: Vec<Row>}
    impl Plan { fn write(&self, id:usize)->&Row { &self.writes[id] } }
    #[derive(Copy,Clone)]
    struct Range(usize);
    impl Range { fn iter(self)->std::ops::Range<usize> {0..self.0} }
    struct Graph { slots: Vec<Cell> }
    struct Cell { cell: Option<()> }
    struct State { graph:Graph, data:Option<()> }
    struct Context(bool);
    impl Context { fn owner_slot(&self, _:u32)->Option<()> {self.0.then_some(())} }
    struct Image<'a> { allowed:Option<(&'a Plan,Range)>, state:State, context:Context }
    impl Image<'_> {
        fn check<const DATA:bool>(&self, kind: u64) -> Result<(),Trap> {
            let pc = 7;
            let index = 0;
            let slot = SlotsId(2);
            match kind {
                0 => {
""" + prefix("store", "        #[cfg(") + """
                }
                1 => {
""" + prefix("send", "        self.sends.push") + """
                }
                2 => {
""" + prefix("command", "        self.commands.push") + """
                    let _ = plan;
                }
                _ => {
""" + prefix("demand", "        self.demands") + """
                }
            }
            Ok(())
        }
    }
    pub fn run(kind: u64, bits: u64, writes: &[u64]) -> u64 {
        let p = Plan { mutations:[Row{slot:SlotsId(2)}],
            writes:writes.iter().map(|&id|Row{slot:SlotsId(id as u32)}).collect() };
        let image = Image { allowed: (bits&1!=0).then_some((&p,Range(writes.len()))),
            state:State{graph:Graph{slots:(0..3).map(|_| Cell{cell:(bits&8!=0).then_some(())}).collect()},
                data:(bits&4!=0).then_some(())}, context:Context(bits&16!=0) };
        let answer = if bits&2!=0 {image.check::<true>(kind)} else {image.check::<false>(kind)};
        match answer {
            Ok(()) => 0,
            Err(Trap::WriteNotDeclared{slot:2, pc:7}) => 13,
            Err(Trap::BadScope{depth:0, pc:7}) => 19,
            Err(Trap::Malformed{pc:7}) => 8,
            Err(e) => panic!("unexpected scope trap {e:?}"),
        }
    }
}
""")
    pinned = (Path(os.environ["RUST_TREE"]) / "engine/core-plan/src/state/hooks.rs").read_text()
    start = pinned.index("        if self.depth == 64", pinned.index("    fn derive(&mut self,"))
    end = pinned.index("        let Ok(steps)", start)
    enter = pinned.index("        self.depth += 1;", end)
    (work / "budget.rs").write_text("""
use exact_core_eval::Trap;
struct Budget<'a> { plan: &'a Plan, depth: u8, remaining: u32 }
impl Budget<'_> {
    fn enter(&mut self, index: u32, pc: usize) -> Result<(), Trap> {
""" + pinned[start:end] + pinned[enter:pinned.index("\n", enter)] + """
        let _ = row;
        Ok(())
    }
}
""")
    pin = Path(os.environ["RUST_TREE"])
    mount = (pin / "engine/core-plan/src/state/mount.rs").read_text()
    landed = (src / "src/state/landed_tests.rs").read_text()
    window = landed.split("fn an_unselected_window_never_reads_the_parent_bindings()", 1)[1]
    contract = re.search(r'contract::compile\(\s*("component App(?:\\.|[^"\\])*")', window)
    (work / "parent.contract").write_text(json.loads(contract[1]))
    if "self.port.component_chain(" in hooks:
        parent = """
pub fn windowed_parent<const SELECT:u32>(p:&Plan,id:NodesId)->bool {
    exact_core_plan::Session::cp_window_parent::<SELECT>(p,id)
}
"""
    else:
        lists = (src / "src/lists.rs").read_text()
        parent = """
use exact_schema::{NodeType, PropId};
use exact_plan::{BindingsRow, BindingKind, Value};
use exact_core_plan::AdmissionSite;
"""
        for marker in ["fn option(", "fn bindings(", "fn binding_sites(", "pub(crate) fn enabled("]:
            start = lists.index(marker)
            parent += lists[start:lists.index("\n}", start)+2].replace("crate::literal_value", "exact_core_plan::literal_value") + "\n"
        start=mount.index("pub(super) fn windowed_parent")
        parent += mount[start:mount.index("\n}",start)+2].replace("crate::WINDOWS", "exact_core_plan::WINDOWS").replace("crate::lists::enabled", "enabled")
    (work / "parent_reference.rs").write_text(parent)
    boot = (pin / "engine/core-plan/src/state/boot.rs").read_text()
    body = mount[mount.index("    let points = inputs"):mount.index("    let mut session = Session {")]
    for expr, param in [("crate::AdmissionHost::CURRENT.uikit_viewport(links.style_column)", "ios"),
                        ("inputs.body.points()", "body")]:
        assert body.count(expr) == 1
        body = body.replace(expr,param)
    width, = re.findall(r"^    +let width_px = .*?;", boot, re.M)
    # Give the original resize methods recording Turn and data providers.
    turns=(Path(os.environ["RUST_TREE"])/"engine/core-plan/src/state/turns.rs").read_text()
    start=turns.index("    pub fn resize_session(")
    end=turns.index("\n    }",start)+6
    (work/"original_resize_reply.rs").write_text("impl Session {\n"+turns[start:end]+"\n}")
    shutil.copy(Path(__file__).with_name("resize_reply.rs"),work)
    state=(pin/"engine/core-plan/src/state.rs").read_text()
    start=state.index("    pub fn set_split_geometry(")
    end=state.index("\n    }",start)+6
    (work/"original_split_store.rs").write_text("impl Session {\n"+state[start:end]+"\n}")
    shutil.copy(Path(__file__).with_name("split_store.rs"),work)
    methods=[]
    for name in ("set_intrinsic_size", "set_intrinsic_sizes", "set_covered_headers"):
        start=state.index("    pub fn "+name+"(")
        methods.append(state[start:state.index("\n    }",start)+6])
    (work/"original_layout_step.rs").write_text("impl Session {\n"+"\n".join(methods)+"\n}")
    shutil.copy(Path(__file__).with_name("layout_step.rs"),work)
    start=state.index("    pub fn dispatch(")
    end=state.index("    fn invocation(",start)
    (work/"original_event_step.rs").write_text("impl Session {\n"+state[start:end]+"\n}")
    shutil.copy(Path(__file__).with_name("event_step.rs"),work)
    methods=[]
    for signature in ("    fn position(", "    pub fn for_each_test_identifier("):
        start=state.index(signature)
        methods.append(state[start:state.index("\n    }",start)+6].replace("exact_core::keyed::text::named", "named"))
    (work/"original_region_position.rs").write_text("impl Session {\n"+"\n".join(methods)+"\n}")
    shutil.copy(Path(__file__).with_name("region_position.rs"),work)
    edits=[]
    for name in ("resize_sample_using","resize_env_sample"):
        pos=turns.index("    pub fn "+name+"(")
        edits.append(turns[pos:turns.index("\n    }",pos)+6].replace("exact_core::Turn<'_>", "Turn")
                     .replace("exact_core::CoreFault", "Fault"))
    (work/"resize_original.rs").write_text("impl<const DATA:bool> Session<DATA> {\n"+"\n".join(edits)+"\n}")
    shutil.copy(Path(__file__).with_name("resize_cases.rs"),work/"resize_cases.rs")
    methods=[]
    for name in ("update_terminal_surface", "refresh_terminal_sources", "host_facts",
                 "set_window_page", "update_host_facts"):
        pos=turns.index("    pub fn "+name+"(")
        methods.append(turns[pos:turns.index("\n    }",pos)+6].replace(
            "crate::live_time::TimeContext::from_host_facts(&next)", "next.epoch_at_zero"))
    (work/"original_host.rs").write_text("impl<const DATA:bool> Session<'_,DATA> {\n"+"\n".join(methods)+"\n}")
    shutil.copy(Path(__file__).with_name("host_changes.rs"),work/"host_changes.rs")
    pos=turns.index("    pub fn set_time_context(")
    end=turns.index("    /// Freeze the reader",pos)
    live=turns[pos:end].replace("crate::live_time::TimeContext", "TimeContext")
    (work/"original_time.rs").write_text("impl Session {\n"+live+"\n}")
    shutil.copy(Path(__file__).with_name("time_turn.rs"),work/"time_turn.rs")
    pos=turns.index("    pub fn set_modal_container_bounds(")
    font_pin = (pin / "engine/core-plan/src/state/root_font.rs").read_text()
    a = font_pin.index("#[derive(Clone, Copy, PartialEq)]")
    b = font_pin.index("    fn parse(",a)
    c = font_pin.index("    fn resolve(",b)
    d = font_pin.index("pub(super) struct RootFont",c)
    e = font_pin.index("    pub(super) fn resized(",d)
    (work / "original_font_store.rs").write_text(
        font_pin[a:b] + font_pin[c:d] + "impl<const SELECT:u32> MountedState<SELECT> {\n" +
        font_pin[e:].replace("crate::ROOT_FONT", "exact_core_plan::ROOT_FONT"))
    admission = (pin / "engine/core-plan/tables/admission.in").read_text()
    command, = re.findall(r"^const ROOT_FONT_COMMAND: .*?;", admission, re.M)
    begin = font_pin.index("    pub(super) fn stage(")
    end = font_pin.index("\n}", begin)
    stage = font_pin[begin:end].replace("crate::support::ROOT_FONT_COMMAND", "ROOT_FONT_COMMAND")
    stage = stage.replace("crate::untyped", "exact_core_plan::untyped").replace("Turn<'_>", "Turn")
    (work / "original_font_command.rs").write_text(
        command + "\nimpl Size {\n" + font_pin[b:c] + "}\nimpl RootFont {\n" + stage + "\n}\n")
    shutil.copy(Path(__file__).with_name("font_store.rs"), work)
    hooks=(pin/"engine/core-plan/src/state/hooks.rs").read_text()
    cells=(pin/"engine/core-plan/src/state/data.rs").read_text()
    start=cells.index("pub(super) fn mutation_cell(")
    original="mod data {\n"+cells[start:cells.index("\n}",start)+2]+"\n}\n"
    original+="impl<const DATA:bool> Session<DATA> {\n"
    for name in ("resource_snapshot","mutation_snapshot","resource_tail"):
        start=hooks.index("    pub fn "+name+"(")
        original+=hooks[start:hooks.index("\n    }",start)+6]+"\n"
    (work/"original_snapshot_step.rs").write_text(original+"}\n")
    shutil.copy(Path(__file__).with_name("snapshot_step.rs"),work)
    start=cells.index("    pub(super) fn failure_cell(")
    original="impl State {\n"+cells[start:cells.index("\n    }",start)+6]+"\n}\n"
    original+="impl<const DATA:bool,const SELECT:u32> Session<DATA,SELECT> {\n"
    start=hooks.index("    fn failed_resource(")
    last=hooks.index("    pub fn failed_resources(",start)
    original+=hooks[start:hooks.index("\n    }",last)+6].replace("crate::PAGINATED","exact_core_plan::PAGINATED")
    (work/"original_failure_step.rs").write_text(original+"\n}\n")
    shutil.copy(Path(__file__).with_name("failure_step.rs"),work)
    methods=[]
    for name in ("resource_asked_by_name","resource_by_name","resource_settled_value","enable_accounts","account_seal"):
        start=hooks.index("    pub fn "+name+"(")
        methods.append(hooks[start:hooks.index("\n    }",start)+6])
    (work/"original_book_step.rs").write_text("impl<const DATA:bool> Session<DATA> {\n"+"\n".join(methods)+"\n}")
    shutil.copy(Path(__file__).with_name("book_step.rs"),work)
    start=cells.index("pub(super) fn mutation_cell(")
    original="mod data {\n"+cells[start:cells.index("\n}",start)+2]+"\n}\n"
    start=hooks.index("    pub fn failure_read_target(")
    method=hooks[start:hooks.index("\n    }",start)+6].replace("crate::vocab","exact_core_plan::vocab")
    (work/"original_read_step.rs").write_text(original+"impl<const DATA:bool> Session<DATA> {\n"+method+"\n}\n")
    shutil.copy(Path(__file__).with_name("read_step.rs"),work)
    methods=[]
    for name in ("component_prop","derive"):
        start=hooks.index("    fn "+name+"(",hooks.index("impl<S: Scope> Scope for FailureObserver"))
        methods.append(hooks[start:hooks.index("\n    }",start)+6])
    start=hooks.index("fn eval_reads_failure<")
    (work/"original_observer_step.rs").write_text("impl<const D:bool> FailureObserver<'_,D> {\n"
        +"\n".join(methods)+"\n}\n"+hooks[start:hooks.index("\n}",start)+2])
    shutil.copy(Path(__file__).with_name("observer_step.rs"),work)
    start=hooks.index("                if DATA {",hooks.index("    pub fn canonical_encode("))
    end=hooks.index("                out.extend_from_slice(&(state.open_modals.len()",start)
    (work/"original_encode_step.rs").write_text("{\n"+hooks[start:end]+"}\n")
    shutil.copy(Path(__file__).with_name("encode_step.rs"),work)
    methods=[]
    for name in ("set_action_hook","needs_geometry"):
        start=hooks.index("    pub fn "+name+"(")
        methods.append(hooks[start:hooks.index("\n    }",start)+6].replace("crate::Counts","Counts"))
    (work/"original_hook_step.rs").write_text("impl Session {\n"+"\n".join(methods)+"\n}")
    shutil.copy(Path(__file__).with_name("hook_step.rs"),work)
    start=hooks.index("        for (slot, node_id, ctx) in &mounted_slots {")
    end=hooks.index("        let baked = next_styles",start)
    scan=hooks[start:end].replace("crate::","").replace("exact_plan::BindingKind","BindingKind")
    (work/"original_design_scan.rs").write_text("{\n"+scan+"}\n")
    shutil.copy(Path(__file__).with_name("design_scan.rs"),work)
    start=hooks.index("    pub fn set_slots_direct(")
    method=hooks[start:hooks.index("\n    }",start)+6]
    (work/"original_batch_step.rs").write_text("impl Session {\n"+method+"\n}")
    shutil.copy(Path(__file__).with_name("batch_step.rs"),work)
    start=hooks.index("                let slot_count = p.slots.len();",hooks.index("    pub fn canonical_encode("))
    end=hooks.index("                if let (Some(routes), Some(r_slot))",start)
    (work/"original_header_step.rs").write_text("{\n"+hooks[start:end]+"}\n")
    shutil.copy(Path(__file__).with_name("header_step.rs"),work)
    splits = (pin / "engine/core-plan/src/state/splits.rs").read_text()
    start=splits.index("    fn apply(")
    apply=splits[start:splits.index("\n    }",start)+6].replace("Turn<'_>", "Turn")
    start=splits.index("    plan.str(route.detents)")
    fit=splits[start:splits.index("\n}",start)].replace("plan.str(route.detents)", "text")
    units,=re.findall(r"^            let units = (.*);$",splits,re.M)
    (work/"original_pane_props.rs").write_text(
        "impl Pane {\n"+apply+"\n}\nfn fit(text:&str)->bool{\n"+fit+"\n}\n"+
        "fn units(w:u32)->i32{"+units+"}\n")
    shutil.copy(Path(__file__).with_name("pane_props.rs"),work)
    a = splits.index("    let active_groups: alloc::collections::BTreeSet<u32> = projected")
    b = splits.index("    let sites = turn.split_sites",a)
    (work / "original_pane_prune.rs").write_text("{ extern crate alloc;\n" + splits[a:b] + "}")
    (work/"original_bounds.rs").write_text("impl Session {\n"+turns[pos:turns.index("\n    }",pos)+6]+"\n}")
    shutil.copy(Path(__file__).with_name("bound_map.rs"),work/"bound_map.rs")
    (work / "viewport_reference.rs").write_text("""
fn original(inputs:&SessionInputs,space:Constraints,ios:bool,body:f32) -> ([f32;2],Sample,u32) {
""" + body + width + """
    (points,viewport_sample,width_px)
}
""")
    shutil.copy(pin / "apps/web-fixture/viewport-pointer/app.contract",work / "viewport.contract")
    shutil.copy(Path(__file__).with_name("adapter") / "viewport.rs",work / "viewport.rs.projection")
    # Keep the capacity arithmetic, scheduling and join predicates
    # from the pinned mount, substituting only their projected inputs.
    tables = mount[mount.index("    let pages = if DATA"):mount.index("    let mutations = delivered::")]
    first, = re.findall(r"^        mutation_start: (.*),$",mount,re.M)
    capacity, = re.findall(r"^        graph: Bindings::new\((.*)\),$",mount,re.M)
    joins, = re.findall(r"^        (DATA && links.data.is_some_and.*?resources.each.*?),$",mount,re.M|re.S)
    schedule, = re.findall(r"^        schedule: (.*),$",mount,re.M)
    graph = tables + f"    [{first}, {capacity}, ({joins}) as usize, ({schedule}) as usize]"
    for old,new in [
        ("p.resources.len()", "resources"), ("p.slots.len()", "slots"),
        ("p.derives.len()", "derives"), ("p.resource_pages.len()", "page_count"),
        ("failure_readers.len()", "readers"), ("links.data.is_some_and(|d| d.members)", "members"),
        ("links.data.is_some_and(|d| d.schedule)", "linked"),
        ('used.get("resources.each").is_some_and(|&n| n > 1)', "each > 1"),
        ("crate::PAGINATED","exact_core_plan::PAGINATED"), ("crate::SCHEDULED","exact_core_plan::SCHEDULED"),
    ]:
        assert old in graph, old
        graph=graph.replace(old,new)
    (work / "graph_reference.rs").write_text("""
#[allow(non_snake_case)]
fn original_graph(facts: [u64;10]) -> [u64;5] {
    let [slots,derives,resources,page_count,readers,mutations,each,data,selection,mask]=facts.map(|v|v as usize);
    let (DATA,SELECT,members,linked)=(data!=0,selection as u32,mask&1!=0,mask&2!=0);
""" + graph.replace("    [", "    [pages, ") + ".map(|v| v as u64)\n}\n")
    # Compile the real guarded boot dependency scan against independent
    # bodies. Stop at the same first undecodable instruction as mount.
    start=mount.index("            let mut reader = exact_plan::bytes::Reader::new(p.code(row.body));")
    end=mount.index("            if depends_post_guard {",start)
    (work / "post_reference.rs").write_text("""
fn after_guard(body:&[u8], router_slot_idx:Option<u32>, hold_slot_idx:Option<u32>,
               guard_res:&std::collections::BTreeSet<usize>,
               deferred_derives:&std::collections::BTreeSet<usize>) -> bool {
    use exact_plan::Opcode;
""" + mount[start:end].replace("p.code(row.body)","body") + """
    depends_post_guard
}
""")
    settings = (src / "src/state/settings_tests.rs").read_text()
    settings = settings[settings.index("use alloc::sync::Arc;"):]
    for old, new in [
        ("use alloc::sync::Arc;", "use std::sync::Arc;"),
        ("impl hooks::RootSettings", "impl RootSettings"),
        ("#[test]\nfn root_settings_arrive_before_initializers_and_follow_accepted_changes()", "pub fn run()"),
        ("crate::tests::DYNAMIC", "exact_core_link::dynamic(StyleColumn::Web)"),
    ]:
        assert settings.count(old) == 1
        settings = settings.replace(old, new)
    # Take the observed boot image before the first action. Query a
    # separate instance of the same store for the proposed values, so
    # the fixture's side-effect counters still reflect the real session.
    action = "    s.action(ActionsId(0), &[]).unwrap();"
    assert settings.count(action) == 1
    settings = settings.replace(action, """
    let candidates = Store::default();
    let outcomes: Vec<_> = store.reads.lock().unwrap().iter().map(|name| {
        let slot = id(name);
        let value = candidates.load(&plan, slot);
        let checked = value.as_ref().is_some_and(|v| v.conforms(&plan, plan.slot(slot).ty));
        let accepted = s.slot(slot) != clean.slot(slot);
        if accepted { assert_eq!(s.slot(slot), value.as_ref()); }
        (u64::from(value.is_some())+u64::from(checked), u64::from(accepted))
    }).collect();
""" + action)
    # Record the store's actual requests after all original assertions.
    settings = settings.rstrip().removesuffix("}") + """
    let mask = |slot: SlotsId| {
        let row = plan.slot(slot);
        u64::from(slot.0) | (u64::from(row.persist) << 32) | (u64::from(row.owner.is_some()) << 33)
    };
    let loads: Vec<_> = (0..plan.slots.len()).map(|i| mask(SlotsId(i as u32))).collect();
    let saves = [mask(id("size")), mask(id("other"))];
    let mut read = vec![outcomes.len() as u64];
    read.extend(store.reads.lock().unwrap().iter().map(|name| u64::from(id(name).0)));
    record("settings_restore", 86, "", &loads, &[1], 0, &read);
    let writes = store.writes.lock().unwrap();
    record("settings_save", 86, "", &saves, &[1], 0, &[1, u64::from(id(&writes[0].0).0)]);
    let flow = "settings_flow";
    record(flow, 0, "", &[], &[0,1,1,u32::MAX as u64], 0, &[0,1]);
    record(flow, 123, "", &[], &[1], 0, &[]);
    record(flow, 124, "", &loads, &[1,0], 0, &[1,read[1],0]);
    for (i,&slot) in read[1..].iter().enumerate() {
        let (status, accepted) = outcomes[i];
        let next = read.get(i+2);
        record(flow,125,"",&loads,&[1,slot,status],0,
            &[u64::from(next.is_some()),next.copied().unwrap_or(slot),accepted]);
    }
    let saved = u64::from(id(&writes[0].0).0);
    record(flow,124,"",&saves,&[2,0],0,&[0]);
    record(flow,124,"",&saves,&[2,1],0,&[2,saved,0]);
    record(flow,125,"",&saves,&[1,saved,0],0,&[0,saved,2]);
}
"""
    (work / "setting_test.rs").write_text(settings)
    shutil.copy(pin / "engine/core-plan/src/state/boot.rs", work / "stock_boot.rs")
    state = (pin / "engine/core-plan/src/state.rs").read_text()
    first = state.index("fn eval(\n    run: Option<crate::RunLink>")
    (work / "stock_eval.rs").write_text(state[first:state.index("\n}", first)+2] + "\n")
    shutil.copy(Path(__file__).with_name("run_reference.rs"), work)
    actions = (pin / "engine/core-plan/src/state/actions.rs").read_text()
    sends = actions[actions.index("            if DATA {"):actions.index("            Ok(ActionIntents {")]
    (work / "stock_sends.rs").write_text("""
struct SendProbe { sends: Vec<exact_core_data::Send> }
fn validate<const DATA: bool>(scope: &SendProbe) -> Result<(), exact_core_plan::ActionError> {
    use exact_core_plan::ActionError;
""" + sends + """
    Ok(())
}
""")
    timers = (pin / "engine/core-plan/src/state/timers.rs").read_text()
    key = timers[timers.index("pub(super) enum TimerKey"):timers.index("/// Virtual 60 Hz")]
    table = timers[timers.index("pub(super) struct TimerSlot"):timers.index("pub(super) fn init")]
    apply = timers[timers.index("pub(super) fn apply("):]
    (work / "stock_timers.rs").write_text("#[derive(Clone, Debug)]\n" + key + table + apply[:apply.index("\n}")+2])
    shutil.copy(Path(__file__).parent / "adapter/timer_wire.rs", work)
    timers = (pin / "engine/core-plan/src/state/timers.rs").read_text()
    fmt, = re.findall(r'format!\("timer boot: [^"]+"\)', timers)
    (work / "timer_debug.rs").write_text("fn timer_debug(e: TimerActionError) -> String { " + fmt + " }")
    shutil.copy(Path(__file__).with_name("timer_reference.rs"), work)
    clock = (pin / "engine/core-plan/src/live_time.rs").read_text()
    begin = clock.index("#[derive(Clone, Default)]\nstruct LiveNode {")
    end = clock.index("    /// Observe staged property writes", begin)
    (work / "stock_clock.rs").write_text(clock[begin:end] + "}\n")
    shutil.copy(Path(__file__).with_name("clock_reference.rs"), work)
    mounted = state[state.index("impl MountedRegion {"):state.index("    /// Render every occurrence:")]
    mounted += state[state.index("    fn install_region("):state.index("struct PreparedEffects {")]
    (work / "stock_mounted.rs").write_text(mounted.replace("crate::WINDOWS", "WINDOWS"))
    shutil.copy(Path(__file__).with_name("mounted_reference.rs"), work)
    if __package__:
        from . import style_inputs, write_inputs, state_inputs
    else:
        import style_inputs, write_inputs, state_inputs
    style_inputs.fixtures(pin, work)
    write_inputs.fixtures(pin, work)
    state_inputs.fixtures(pin, work)
    maximum, = re.findall(r"^pub const MAX_CLOCK: .*?;", state, re.M)
    (work / "max_clock.rs").write_text(maximum + "\n")
    for name in ["harvest.rs", "boot_reference.rs", "queues.rs", "turns.rs", "live.rs", "site.rs", "canonical.rs", "components.rs", "visits.rs", "order.rs", "parameters.rs", "pages.rs", "gates.rs", "intents.rs", "reads.rs", "settings.rs", "viewport_cases.rs", "viewport.rs", "mount.rs", "boot_order.rs", "parent.rs", "marked.rs", "forward_cases.rs", "changes.rs", "urls.rs", "answers.rs", "door.rs", "data_reads.rs", "curry.rs", "guard_sets.rs", "derive_table.rs", "effects.rs","agenda.rs","region_work.rs","leaf.rs","receipts.rs","pack_values.rs","values.rs"]:
        shutil.copy(Path(__file__).with_name(name), work)
    shutil.copy(Path(__file__).with_name("adapter") / "params.rs", work)
    shutil.copy(Path(__file__).with_name("adapter") / "forward.rs", work)
    shutil.copy(Path(__file__).with_name("adapter") / "written.rs", work)
    shutil.copy(Path(__file__).with_name("adapter") / "number_pages.rs", work)
    shutil.copy(Path(__file__).with_name("adapter") / "window.rs", work)


def harvest(run, rust, work):
    fixtures(rust, work)
    return project(run, rust, work, False) + project(run, rust, work, True)


def dependencies(run, rust, appkit):
    flags = ["--cfg", "cp_appkit"] if appkit else []
    wrapper = Path(__file__).with_name("appkit_host.py").resolve() if appkit else None
    log = run(2, "cargo", "build", "--locked", "--offline", "--message-format=json-render-diagnostics",
              "-p", "exact-core-link", "-p", "contract", cwd=rust, wrapper=wrapper)
    files = [Path(f) for line in log.splitlines() if line.startswith("{")
             for f in json.loads(line).get("filenames", []) if f.endswith((".rlib", ".so", ".dylib"))]
    for name in ["contract", "exact_num", "exact_plan", "exact_schema", "exact_core", "exact_core_data", "exact_core_eval", "exact_core_regions", "exact_core_plan", "exact_core_link"]:
        matches = [p for p in files if re.fullmatch("lib" + name + "(-[a-f0-9]+)?.rlib", p.name)]
        if len(matches) != 1:
            raise ValueError(f"{name} produced {matches}")
        flags.extend(["--extern", f"{name}={matches[0]}"])
    return [*flags, *sorted({f"-Ldependency={p.parent}" for p in files})]


def project(run, rust, work, appkit):
    flags = dependencies(run, rust, appkit)
    run(2, "rustc", "--edition=2024", *flags,
        work / "harvest.rs", "-o", work / "harvest", cwd=rust)
    if not appkit:
        run(2, "./harvest", "--boot-check")
        run(2, "./harvest", "--style-check")
    normal = run(2, "./harvest")
    if appkit:
        return normal
    return normal + run(2, "./harvest", "--mixed-check") + run(2, "./harvest", "--scope-check")


def generated(run, rust, work):
    flags = dependencies(run, rust, False)
    if __package__:
        from . import cli_loans
    else:
        import cli_loans
    cli_loans.check(run, rust, work, flags, os.environ["LASER"])
    if __package__:
        from . import style_inputs
    else:
        import style_inputs
    style_inputs.scan(rust, work)
    shutil.copy(Path(__file__).with_name("generate.rs"), work)
    for name in ("action_generate.rs", "command_generate.rs", "call_generate.rs"):
        shutil.copy(Path(__file__).with_name(name), work)
    run(2, "rustc", "--edition=2024", "-Copt-level=2", *flags, work / "generate.rs",
        "-L", work / "abi", "-lstatic=session", "-o", work / "generate", cwd=rust)
    return list(map(int, run(2, "./generate").split()))
