"""Install the command drivers after projecting the public Rust ABI types."""
from pathlib import Path
from integrate import replace_between


def install(path):
    code = path.read_text()
    code = replace_between(code, "pub fn cancel_staging_timers(", "/// Bounded 8-entry",
                           Path("oracle/adapter/retire.rs").read_text())
    code = replace_between(code, "pub fn install_hot_reload_api(", "type Log =",
                           Path("oracle/adapter/boot.rs").read_text())
    code = replace_between(code, "fn dispatch_hot_native(", "fn boot_action(",
                           Path("oracle/adapter/dispatch.rs").read_text())
    path.write_text(code)


def controls(tmp, target, answers):
    import audit
    import os
    import subprocess
    calls = {"tui_retire", "tui_retire_message", "tui_boot","tui_dispatch"}
    assert calls <= audit.observe(tmp)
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
