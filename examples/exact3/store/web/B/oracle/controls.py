"""Bypass one generated row binding in each independent scratch build."""
import json
from pathlib import Path
import re
import subprocess as sp


def control_bindings(text, entries):
    # Record every output of the real agreement run, including edits to
    # mutable loans. A correct-answer bypass gets these values without
    # invoking its export. Only a successful foreign call sets a bit.
    def instrument(m):
        name, args, result, body = m.groups()
        bit = entries.index(name)
        assert f"laser_{name}(" in body
        params = re.findall(r"(\w+): &mut \[u\d+\]", args)
        capture = ", ".join(["out_ret"] + params)
        fmt = ", ".join(["{:?}"] * (1 + len(params)))
        record = f'crate::called({bit}); println!("TRACE {name} [{fmt}]", {capture});'
        assert body.count("Ok(out_ret)") == 1
        return m[0].replace("Ok(out_ret)", record + "\n    Ok(out_ret)")

    signature = r"(?ms)^pub fn (sw_rows_\w+)\(([^\n]*)\) -> Result<(\w+), LaserError> \{(.*?)^\}"
    instrumented, count = re.subn(signature, instrument, text)
    assert count == len(entries) and 0 < count < 64
    return instrumented + f"\npub const EXPECTED: u64 = {(1 << count) - 1};\n"


def replay(text, entry, outputs):
    start = text.index("pub fn " + entry + "(")
    brace = text.index("{", start)
    end = text.index("\n}", brace)
    params = re.findall(r"(\w+): &mut \[u\d+\]", text[start:brace])
    cases = []
    for i, record in enumerate(outputs):
        assert len(record) == len(params)+1
        edits = "".join(f"{key}.copy_from_slice(&{items});" for key, items in zip(params, record[1:]))
        cases.append(f"{i} => {{ {edits} Ok({json.dumps(record[0])}) }},")
    assert cases
    body = 'match crate::step() {\n' + '\n'.join(cases) + '\n_ => panic!("unexpected call") }'
    return text[:brace+1] + body + text[end:]


def controls(d, run, env):
    text = (d/"rows.rs").read_text()
    adapter = Path("oracle/adapter/rows.rs").read_text()
    entries = sorted(set(re.findall(r"k::(sw_rows_\w+)\(", adapter)))
    assert set(entries) == set(re.findall(r"^pub fn (sw_rows_\w+)\(", text, re.M))
    instrumented = control_bindings(text, entries)
    exe = d / "control"
    binding = d / "control.rs"
    env["ROW_BINDINGS"] = str(binding)

    def build(source):
        binding.write_text(source)
        run("rung3", "rustc", "--edition=2021", "--test", "oracle/adapter/control.rs",
            "-Lnative="+str(d), "-lstatic=rows", "-o", exe)

    build(instrumented)
    baseline = run("rung3", exe, "--nocapture")
    assert "test agreement ... ok" in baseline
    traces = {entry: [] for entry in entries}
    for entry, output in re.findall(r"^TRACE (\w+) (.+)$", baseline, re.M):
        traces[entry].append(json.loads(output))
    for entry in entries:
        # Keep the original wrong-answer control. A cursor must exhaust
        # on bypass to avoid returning the same row forever.
        value = "u32::MAX" if entry in ["sw_rows_at", "sw_rows_next", "sw_rows_seek"] else "Default::default()"
        start = instrumented.index("{", instrumented.index("pub fn " + entry + "("))
        end = instrumented.index("\n}", start)
        build(instrumented[:start] + "{ Ok(" + value + ")" + instrumented[end:])
        p = sp.run([exe], capture_output=True, timeout=30)
        assert p.returncode and b"test agreement ... FAILED" in p.stdout, entry
        assert b"missing K call" not in p.stdout, entry

        build(replay(instrumented, entry, traces[entry]))
        p = sp.run([exe], capture_output=True, timeout=30)
        assert p.returncode and b"test agreement ... FAILED" in p.stdout, entry
        # All comparisons to the original Rust must have completed.
        assert b"missing K call" in p.stdout, (entry, p.stdout[-600:])
    print("Refused adapter bypasses", len(entries), "defaults and", len(entries), "matching answers", flush=True)
    env["ROW_BINDINGS"] = str(d/"rows.rs")
    return dict(exports=len(entries), refused_defaults=len(entries), refused_replays=len(entries),
                bypasses_refused=entries, matching_answer_bypasses_refused=entries,
                calls={name: len(records) for name, records in traces.items()})
