"""Extract the original write closures and resource refresh constructor."""
from pathlib import Path
import shutil


def fixtures(pin, work):
    src = pin / "engine/core-plan/src"
    state = (src / "state.rs").read_text()
    start = state.index("#[derive(Default)]\nstruct ActionIntents {")
    (work / "stock_intents.rs").write_text(state[start:state.index("\n}", start)+2])
    turns = (src / "state/turns.rs").read_text()
    start = turns.index("fn refresh_rows(")
    (work / "stock_refresh.rs").write_text(turns[start:turns.index("\n}", start)+2])
    for name, file, marker in [("writes", "hooks", "pub fn write_slots("),
                               ("head", "scheduled", "crate::Due::Queue(index) =>")]:
        body = (src / f"state/{file}.rs").read_text()
        start = body.index("Ok(ActionIntents {", body.index(marker))
        (work / f"stock_{name}.rs").write_text(body[start:body.index("})", start)+2])
    shutil.copy(Path(__file__).with_name("write_reference.rs"), work)
    action = (src / "state/actions.rs").read_text()
    start = action.index("Ok(ActionIntents {")
    (work / "stock_action_output.rs").write_text(action[start:action.index("})", start)+2])
