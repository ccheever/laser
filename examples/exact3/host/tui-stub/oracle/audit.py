"""Require a successful runtime call to every TUI entry point.

Only the Rust bindings under the scratch build directory are instrumented.
The K archive and the original crate's test sources stay unchanged.
"""
import os
from pathlib import Path
import re
import resource
import shutil
import subprocess


def start(tmp):
    folder = tmp / "calls"
    if folder.exists():
        shutil.rmtree(folder)
    folder.mkdir()
    os.environ["TUI_CALLS"] = str(folder)


def observe(tmp):
    return {p.name for p in (tmp / "calls").iterdir()}


def instrument(tmp, module="tui.rs"):
    path = tmp / module
    src = path.read_text()
    required = set(re.findall(r"^pub fn (tui_\w+)\(", src, re.M))
    assert required

    def mark(match):
        name = match[2]
        # Never pass an invalid descriptor to the BorrowedFd probe. Even
        # an exact Rust projection must fail the call-site audit.
        # Zero is the live crypto profile. Use the sqlite tag to exercise
        # the caller's dependence on this result in the default build.
        wrong = "2" if name == "tui_profile" else "Default::default()"
        bypass = "read_fd" if name == "tui_wake_fd" else wrong
        return match[1] + f"""
    if std::env::var("TUI_BYPASS").as_deref()==Ok("{name}") {{
        let dir=std::env::var_os("TUI_CALLS").unwrap();
        std::fs::write(std::path::Path::new(&dir).join("bypassed"),b"{name}").unwrap();
        return Ok({bypass});
    }}
""" + match[3] + f"""
    static ONCE: std::sync::Once=std::sync::Once::new();
    ONCE.call_once(|| {{
        let dir=std::env::var_os("TUI_CALLS").unwrap();
        std::fs::write(std::path::Path::new(&dir).join("{name}"),b"returned").unwrap();
    }});
    if std::env::var("TUI_SUBSTITUTE").as_deref()==Ok("{name}") {{
        let dir=std::env::var_os("TUI_CALLS").unwrap();
        std::fs::write(std::path::Path::new(&dir).join("substituted"),b"{name}").unwrap();
        return Ok({wrong});
    }}"""

    src, count = re.subn(
        r"(^pub fn (tui_\w+)\([^}]+?)(    let st = unsafe [^\n]+\n    LaserError::from_status\(st\)\?;)",
        mark, src, flags=re.M,
    )
    assert count == len(required)
    path.write_text(src)
    return required


def verify(expected, stock, tests, probes):
    assert not stock and not expected.issubset(stock)
    assert expected == probes, f"harvest missed {expected - probes}"
    assert tests and tests.issubset(expected)
    return dict(integration_tests=sorted(tests), probe_calls=sorted(probes),
                stock_substitution_refused=True)


def bypass(tmp, expected, answers):
    exe = Path(os.environ["CARGO_TARGET_DIR"]) / "debug/examples/harvest"
    refused = {}
    resource.setrlimit(resource.RLIMIT_CORE, (0, resource.getrlimit(resource.RLIMIT_CORE)[1]))
    for name in sorted(expected):
        start(tmp)
        p = subprocess.run([exe], text=True, capture_output=True, timeout=30,
                           env=dict(os.environ, TUI_BYPASS=name))
        assert (tmp / "calls/bypassed").read_text() == name
        seen = observe(tmp)
        assert name not in seen
        assert p.returncode or p.stdout != answers or not expected.issubset(seen)
        refused[name] = ("process failure" if p.returncode else
                         "answer mismatch" if p.stdout != answers else "missing K call")
    return dict(command="TUI_BYPASS=<entry> $CARGO_TARGET_DIR/debug/examples/harvest",
                refused=len(refused), results=refused)
