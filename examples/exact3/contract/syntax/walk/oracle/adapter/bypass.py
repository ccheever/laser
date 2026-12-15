"""Inject one early return at a time into the temporary FFI wrappers."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys

fallbacks = {
    "cs_binds_is_empty": "true",
    "cs_binds_at": "u32::MAX",
    "cs_binds_contains": "false",
    "cs_walk_arm": "Default::default()",
    "cs_walk_fixed_pop": "CsResult { status: 0, value: u32::MAX }",
    "cs_walk_pop": "u32::MAX",
    "cs_walk_collect": "0",
    "cs_step_span": "0",
    "cs_span_request": "Default::default()",
    "cs_visit_spans": "0",
    "cs_spans_commit": "true",
    "cs_walk_dispatch": "u32::MAX",
    "cs_walk_map_step": "CsResult { status: u32::MAX, value: 0 }",
}


def inject():
    src = Path("work/contract/syntax/src")
    calls = set(re.findall(r"k::(cs_\w+)\(", "".join((src/f).read_text() for f in ["walk.rs", "spans.rs"])))
    assert calls == set(fallbacks), calls.symmetric_difference(fallbacks)
    s = Path("abi/walk.rs").read_text()
    s = s.replace("pub mod ffi {", """pub mod ffi {
fn bypass(name: &str) -> bool {
    static SKIP: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    SKIP.get_or_init(|| std::env::var("CS_WALK_SKIP").ok()).as_deref() == Some(name)
}""")
    for name, value in fallbacks.items():
        head = re.search(rf"pub fn {name}\(.*?\{{", s).group()
        s = s.replace(head, head + f'\nif bypass("{name}") {{ return Ok({value}); }}')
    Path("checked.rs").write_text(s)


def compare():
    exe, = [a["executable"] for a in map(json.loads, open("probe.json"))
            if a.get("executable") and a["target"]["name"] == "walk_probe"]
    expected = Path("reference.txt").read_bytes()
    assert expected and subprocess.check_output([exe]) == expected
    for direction in ("front", "back"):
        outcomes = []
        for cmd in (["./driver", "probe"], [exe]):
            failed = subprocess.run(cmd, capture_output=True, timeout=10,
                                    env={**os.environ, "CS_WALK_FIXED": direction})
            assert failed.returncode != 0, cmd
            message = re.search(rb"index out of bounds: [^\n]+", failed.stderr)
            assert message, failed.stderr
            outcomes.append(message.group())
        assert outcomes[0] == outcomes[1], outcomes
        print("matched panic", direction)
    # Whole parsed files from the harvested suite, visited through the
    # adapter (K order, K rekeying) and through stock Rust.
    env = {**os.environ, "CS_WALK_INPUTS": "capture/inputs.bin"}
    stock = subprocess.run(["./driver", "probe"], capture_output=True, timeout=600, env=env)
    ported = subprocess.run([exe], capture_output=True, timeout=600, env=env)
    assert stock.returncode == 0 and ported.returncode == 0, (stock.stderr[-2000:], ported.stderr[-2000:])
    assert stock.stdout == ported.stdout, "harvested visit differs"
    line = stock.stdout.decode().splitlines()[-1]
    assert line.startswith("harvested files ") and " files 0 " not in line, line
    print(line)
    for name in fallbacks:
        try:
            p = subprocess.run([exe], capture_output=True, timeout=60,
                               env={**os.environ, "CS_WALK_SKIP": name})
        except subprocess.TimeoutExpired:
            print("rejected", name, "timeout")
            continue
        assert p.returncode != 0 or p.stdout != expected, name
        print("rejected", name, "exit" if p.returncode else "different output")


{"inject": inject, "compare": compare}[sys.argv[1]]()
