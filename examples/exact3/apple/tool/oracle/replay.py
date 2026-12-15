"""Make each test consume the pinned Rust result without inspecting the K."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

SOURCES = ["append", "gesture_hooks", "control_hooks"]
DEPS = ["types.lsrk", "vendor/base/fields.lsrk", "vendor/base/cursor.lsrk"]

def inputs():
    return [json.loads(s) for s in Path("oracle/vectors.jsonl").read_text().splitlines()]

def assemble(folder):
    for dep in DEPS:
        shutil.copyfile(dep, folder / Path(dep).name)
    return '\n'.join(Path(f"controls/{name}.lsrk").read_text() for name in SOURCES)

def literal(data):
    return 'b"' + ''.join(f'\\x{x:02x}' for x in data) + '"'

def writer(row, i):
    kind = row["writer"]
    name, labels = {
        "header": ("at_gesture_bridge_c_header", []),
        "pan": ("at_emit_pan", ["layout_pan"]),
        "editor": ("at_emit_textarea_type", ["growing_textarea"]),
        "control": ("at_emit_control_hooks", ["select_control", "captured_shown",
                                               "canvas_field_events", "date_picker"]),
    }[kind]
    flags = row.get("flags", [])
    assert len(flags) == len(labels)
    args = ''.join(f"{k}: {str(v).lower()}, " for k,v in zip(labels, flags))
    expected = row["bytes"].encode("ascii")
    def call(var, start):
        return f"{name}({args}start: {start}, edit dst: {var}.as_mut_slice())"
    end = 2 + len(expected)
    # The first call must preserve the entire short destination. Reuse the
    # same input on exact fit and with a spare byte after the publication.
    return f'''pub fn test_at_{i}() -> bool:
	facets fuel
	var small: FixedArray[u8, {end-1}]=fixed_new()
	if {call("small", 2)}!=-{end}: return false
	for i in 0..<{end-1}:
		if small[i]!=0: return false
	var buf: FixedArray[u8, {end}]=fixed_new()
	buf[0]=123
	buf[1]=234
	if {call("buf", 2)}!={end}: return false
	if buf[0]!=123 or buf[1]!=234: return false
	if not buf.as_slice().eq_at(2, b{json.dumps(row["bytes"])}): return false
	var spare: FixedArray[u8, {end-1}]=fixed_new()
	spare[{end-2}]=42
	if {call("spare", 0)}!={end-2}: return false
	return spare[{end-2}]==42
'''

def replay(rows):
    tests = []
    for i, row in enumerate(rows):
        if 'writer' in row:
            tests.append(writer(row,i))
            continue
        if 'event' in row:
            call = f"at_is_gesture_commit({row['event']})"
        else:
            call = f"at_plan_uses_gesture_commits({literal(row['events'])})"
        tests.append(f"pub fn test_at_{i}() -> bool:\n\treturn {call}=={str(row['commit']).lower()}\n")
    return '\n'.join(tests)

if __name__ == "__main__":
    with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as tmp:
        folder = Path(tmp)
        path = folder / "replay.lsrk"
        path.write_text(assemble(folder) + '\n' + replay(inputs()))
        env = os.environ.copy()
        if env.get("AT_SDKROOT"):
            env["SDKROOT"] = env["AT_SDKROOT"]
        subprocess.run([env["LASER"], "test", str(path)], env=env, check=True)
