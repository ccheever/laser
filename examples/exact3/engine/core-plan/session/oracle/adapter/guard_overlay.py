"""Lend settled resource membership from CpSession to the guard evaluator."""
from pathlib import Path
import shutil


def install_bank(state, directory, replace):
    def edit(path, old, new, n=1):
        body = path.read_text()
        assert body.count(old) == n, (path, old)
        path.write_text(body.replace(old, new))

    shutil.copyfile(Path(__file__).with_name("guard_bank.rs"), directory / "guard_bank.rs")
    edit(directory / "port.rs", 'include!("action_bridge.rs");',
         'include!("guard_bank.rs");\ninclude!("action_bridge.rs");')
    edit(state, "    settled_guard_resources: BTreeSet<usize>,\n", "")
    guards = directory / "guards.rs"
    edit(guards, "settled: &BTreeSet<usize>", "settled: &super::port::GuardView<'_>", 3)
    for path in state, guards:
        edit(path, "&state.settled_guard_resources,", "&state.session_port.as_ref().unwrap().guard_view(),")
    edit(directory / "data.rs", "state.settled_guard_resources.insert(resource);",
         """state.session_port.as_ref().unwrap().guard_view().insert(resource)
                .map_err(|e| format!("resource {resource}: {e:?}"))?;""")
    settle = directory / "settlement.rs"
    edit(settle, "let mut next_settled_guard_resources = state.settled_guard_resources.clone();",
         "let mut guard_turn = port::GuardTurn::new(state.session_port.as_ref().unwrap());")
    replace(settle, "            let mut settled_view = state.settled_guard_resources.clone();",
            "            if let (true, Some(mutations))", """            let settled_view = guard_turn.begin(did_reset, !self.plan.route_guards.is_empty())?;
""")
    edit(settle, "settled_view.insert(resource);", "settled_view.insert(resource)?;")
    edit(settle, "            next_settled_guard_resources = settled_view;\n", "")
