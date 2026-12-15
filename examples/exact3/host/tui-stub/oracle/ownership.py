"""Runtime coverage of private host helpers, including replacing a real answer."""
import os
from pathlib import Path
import subprocess
import audit


def helpers(tmp, target, cargo, run):
    cargo("check", "--features", "net", "--lib")
    cargo("rustc", "--example", "helper_probe", "--", "-Copt-level=3")
    exe=target/"debug/examples/helper_probe"
    audit.start(tmp)
    expected=run(exe)
    cases,fixed=map(int,expected.split())
    required={"tui_build_payload","tui_serve_name","tui_surface_mount","tui_policy_make","tui_policy_has",
              "tui_helper_literal","tui_helper_view","tui_helper_next"}
    seen=audit.observe(tmp)
    assert cases>0 and fixed>0 and seen==required,seen^required
    other,n=map(int,run(exe,"generate").split())
    assert other==cases and n>=1_000_000
    controls=[]
    for mode in ("TUI_BYPASS","TUI_SUBSTITUTE"):
        for name in sorted(required):
            audit.start(tmp)
            p=subprocess.run([exe],env=dict(os.environ,**{mode:name}),text=True,capture_output=True,timeout=30)
            marker="bypassed" if mode=="TUI_BYPASS" else "substituted"
            assert (tmp/"calls"/marker).read_text()==name
            assert (name in audit.observe(tmp)) == (mode=="TUI_SUBSTITUTE")
            assert p.returncode or p.stdout!=expected,(mode,name,"comparison accepted a replacement")
            controls.append(dict(command=f"{mode}={name} $CARGO_TARGET_DIR/debug/examples/helper_probe",
                                 exit=p.returncode))
    return dict(observations=cases,fixed=fixed,generated=n,bundles=n,kernel_payloads=n,calls=sorted(seen),controls=controls)
