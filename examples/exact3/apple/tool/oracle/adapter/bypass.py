"""Trace the real generated calls and reject an early return at each adapter entry."""
from pathlib import Path
import json
import os
import re
import subprocess
import tempfile
from .overlay import base, tool, work, tree, isolated

runtime = {
    "is_gesture_commit": "false",
    "plan_uses_gesture_commits": "false",
    "emit_pan": "",
    "emit_textarea_type": "",
    "emit_control_hooks": "",
}
header = "gesture_bridge_c_header"

def seed(text, name, value):
    signature = "main" if name == header else name
    pattern = r"(fn " + signature + r"\([^{}]+?\)\s*(?:-> bool )?\{)" if signature != "main" else r"(fn main\(\) \{)"
    change = ' if std::env::var_os("AT_BYPASS").as_deref() == Some(std::ffi::OsStr::new("' + name + '")) { return ' + value + '; }'
    altered, count = re.subn(pattern, lambda m: m[1] + change, text)
    if count != 1:
        raise ValueError("missing adapter entry " + name)
    return altered

def verify(binary, expected, entries, fixture_failures=(), wire_failures=None):
    def invoke(bypass):
        result = subprocess.run([binary], cwd=tree, capture_output=True,
                                env=dict(isolated(), AT_BYPASS=bypass))
        if result.returncode:
            # These fixture assertions follow an emitted bad answer.
            # A panic before a differing row is never a detection.
            image = (bypass in fixture_failures and b"at_scene.in:" in result.stderr
                     and b"button-if" in result.stderr)
            wire = (wire_failures and bypass in wire_failures
                    and b"at_wake.in:" in result.stderr
                    and b"assertion `left == right` failed" in result.stderr
                    and wire_failures[bypass] in result.stderr)
            if (not (image or wire) or result.returncode != 101 or expected.startswith(result.stdout)):
                raise RuntimeError(f"unexpected failure for {bypass}: {result.stderr[-420:]!r}")
        trace = result.stderr.decode().splitlines()
        return result.stdout, {name: trace.count("K at_" + name) for name in entries}
    original, counts = invoke("")
    if original != expected or not all(counts.values()):
        raise RuntimeError(f"adapter did not replay the reference through K: {counts}")
    for name in entries:
        data, muted = invoke(name)
        if data == expected or muted[name]:
            raise RuntimeError(f"undetected adapter bypass: {name}")
    return counts

def check():
    generated = (work / "abi/apple_tool.rs").read_text()
    # Add observations after the FFI call in an isolated binding. The crate
    # tests and the generated production bindings stay byte-for-byte intact.
    instrumented, count = re.subn(r"(let st = unsafe \{ laser_(at_\w+)\(.*?;)",
                                 lambda m: m[1] + ' eprintln!("K ' + m[2] + '");', generated)
    if count != 6:
        raise RuntimeError("unexpected generated ABI")
    with tempfile.TemporaryDirectory(dir=work) as folder:
        trace = Path(folder)
        (trace / "bindings.rs").write_text(instrumented)
        bridge = (base / "bridge.rs").read_text().replace(
            'concat!(env!("AT_WORK"), "/abi/apple_tool.rs")', '"bindings.rs"')
        (trace / "bridge.rs").write_text(bridge)
        (trace / "header.rs").write_text(seed((base / "header.rs").read_text(), header, ""))
        subprocess.run(["rustc", "--edition=2021", "header.rs", "-L", f"native={work}",
                        "-l", "static=at", "-o", "header"], cwd=trace, check=True)
        counts = verify(trace / "header", (work / "gesture.h").read_bytes(), [header])
        for module in ["gesture_hooks", "control_hooks"]:
            code = (base / (module + ".rs")).read_text()
            for name, value in runtime.items():
                if "fn " + name + "(" in code:
                    code = seed(code, name, value)
            (trace / (module + ".rs")).write_text(code)
        example = tool / "examples/at_adapter.rs"
        reference = Path("oracle/reference.rs").read_text().replace("../src/build/", str(trace) + "/", 2)
        example.write_text(f'#[path = "{trace}/bridge.rs"] mod at_bridge;\n' + reference)
        try:
            cmd = ["cargo", "build", "--offline", "--locked", "-p", "exact-apple-tool",
                   "--example", "at_adapter", "--message-format=json"]
            result = subprocess.run(cmd, cwd=tree, text=True, capture_output=True)
            lines = [json.loads(line) for line in result.stdout.splitlines()]
            errors = [line["message"]["rendered"] for line in lines if line["reason"] == "compiler-message"]
            (work / "bypass.log").write_text(result.stderr + "\n".join(errors))
            if result.returncode:
                raise RuntimeError((work / "bypass.log").read_text()[-2000:])
            binary, = [line["executable"] for line in lines if line.get("executable")
                       and line["target"]["name"] == "at_adapter"]
            counts.update(verify(binary, Path("oracle/vectors.jsonl").read_bytes(), runtime))
        finally:
            example.unlink()
    print("Rejected adapter bypasses", len(counts), counts, flush=True)
    return dict(command=" ".join(cmd), observed_calls=counts, bypasses_refused=len(counts))
