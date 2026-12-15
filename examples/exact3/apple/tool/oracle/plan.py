"""Exercise both storage forms of the unchanged exact-plan table accessors."""
from pathlib import Path
import os
import subprocess
import tempfile
from replay import inputs, literal, assemble

def program():
    dependency = Path("vendor/plan")
    files = ["types", "generated/constants", "schema/wire", "schema/rows", "generated/typed"]
    rows = '\n'.join((dependency / (name + ".lsrk")).read_text() for name in files)
    return 'from "apple_tool.lsrk" import at_is_gesture_commit\n' + rows + '\n' + Path("controls/plan.lsrk").read_text()

def fixtures():
    blocks = []
    for row in inputs():
        if "events" not in row:
            continue
        data = b''.join(bytes([event]) + bytes(12) for event in row["events"])
        blocks.append(f'''pub fn test_at_plan_{len(blocks)}() -> bool:
	return at_plan_fixture(wire: {literal(data)}, expected: {str(row["commit"]).lower()})
''')
    return len(blocks), '''
fn at_plan_fixture(wire: Slice[u8], expected: bool) -> bool:
	facets no_gc, fuel
	var cells: Arena[u64]=arena_new(0)
	var t=plan_rows_new(PLAN_LAYOUT_HANDLERS)
	if not plan_rows_lent(edit t:, data: wire, span: PlanBytes(offset: 0, len: wire.len), layout: PLAN_LAYOUT_HANDLERS): return false
	if at_plan_table_uses_gesture_commits(t:, cells:, data: wire)!=expected: return false
	if not plan_rows_materialize(edit t:, edit cells:, data: wire, layout: PLAN_LAYOUT_HANDLERS, limit: PLAN_NONE): return false
	return at_plan_table_uses_gesture_commits(t:, cells:, data: wire)==expected

''' + '\n'.join(blocks)

if __name__ == "__main__":
    with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as tmp:
        folder = Path(tmp)
        env = os.environ.copy()
        if env.get("AT_SDKROOT"):
            env["SDKROOT"] = env["AT_SDKROOT"]
        path = folder / "plan_replay.lsrk"
        (folder / "apple_tool.lsrk").write_text(assemble(folder))
        path.write_text(program() + fixtures()[1])
        subprocess.run([env["LASER"], "test", str(path)], env=env, check=True)
