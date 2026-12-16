"""Install the command drivers after projecting the public Rust ABI types."""
from pathlib import Path
import re


def install(path):
    # Retain only Rust ABI declarations and external VM imports. All
    # bodies, including constructors, come from the checked-in adapter.
    src = path.read_text()
    parts = [src[src.index("use ibex_heap"):src.index("use std::cell::RefCell;")],
             "use std::cell::RefCell;\nuse crate::tui_abi::ffi;",
             src[src.index("use std::sync::atomic"):src.index("use std::sync::{Arc, Mutex};")],
             "use std::sync::{Arc, Mutex};"]
    for typ in ("FailureOrigin", "ReloadPhase", "ReloadDiagnostic", "OverlayMode",
                "ReloadStatus", "ReloadResult", "KernelMetricsEntry",
                "KernelOverrideSnapshot", "WorkerReloadEvent", "GenerationEntry"):
        part, = re.findall(r'(?m)^#\[(?:derive|cfg)\(.*\)\]\npub (?:struct|enum) '
                           + typ + r' \{[\s\S]*?^\}', src)
        assert "fn " not in part
        parts.append(part)
    for constant in ("OP_HOT_UNSUB_STATUS", "OP_WRAP_SET_TIMEOUT", "OP_WRAP_SET_INTERVAL",
                     "PROMISE_REJECTED_STATE"):
        part, = re.findall(r"(?m)^const " + constant + r": u16 = [0-9]+;", src)
        parts.append(part)
    parts.append('#[cfg(all(unix, feature = "dev-reload"))]\npub use crate::ipc;')
    for name in ("context", "hot", "labels", "metrics", "native", "shape", "status",
                 "boot", "dispatch", "retire", "retain", "ring"):
        parts.append(Path("oracle/adapter", name + ".rs").read_text())
    path.write_text("\n".join(parts))


def controls(tmp, target, answers):
    import audit
    import os
    import subprocess
    import resource
    from sources import MODULES, implementation
    from reload_units import sources
    import surface_units
    files = [implementation(k) for k in MODULES if k != "wake"]
    files.extend(surface_units.sources())
    files.append(Path("surface/storage/messages.lsrk"))
    files.append(Path("serve/inert.lsrk"))
    files.extend(p for p in sources() if p.stem != "facade")
    calls = {name for p in files for name in
             re.findall(r"(?m)^@export_abi\npub fn (tui_\w+)\(", p.read_text())}
    assert calls and calls <= audit.observe(tmp), calls - audit.observe(tmp)
    resource.setrlimit(resource.RLIMIT_CORE, (0, resource.getrlimit(resource.RLIMIT_CORE)[1]))
    exe = target / "debug/examples/harvest"
    refused = []
    for mode, marker in (("TUI_BYPASS","bypassed"), ("TUI_SUBSTITUTE","substituted")):
        for name in sorted(calls):
            audit.start(tmp)
            p = subprocess.run([exe], env=dict(os.environ, **{mode:name}),
                               timeout=60, capture_output=True, text=True)
            assert (tmp/"calls"/marker).read_text() == name
            assert (name in audit.observe(tmp)) == (mode == "TUI_SUBSTITUTE")
            assert p.returncode or p.stdout != answers, (mode, name)
            refused.append(dict(command=f"{mode}={name} $CARGO_TARGET_DIR/debug/examples/harvest",
                                exit=p.returncode))
    return dict(calls=sorted(calls), controls=refused)
