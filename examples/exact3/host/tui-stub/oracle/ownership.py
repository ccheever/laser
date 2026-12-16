"""Runtime coverage of private host helpers, including replacing a real answer."""
import os
from pathlib import Path
import subprocess
import audit


def wake_controls(tmp, target):
    # Replacing the returned descriptor with zero must leave a live FD for
    # BorrowedFd. Supply a blocking /dev/null as FD 0 in a private child.
    exe = target / "debug/examples/harvest"
    controls = []
    for name in ("tui_wake", "tui_wake_fd"):
        audit.start(tmp)
        p = subprocess.run([exe], env=dict(os.environ, TUI_SUBSTITUTE=name),
                           stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=30)
        assert (tmp / "calls/substituted").read_text() == name
        assert name in audit.observe(tmp) and p.returncode and "panicked" in p.stderr, (name, p.stderr)
        controls.append(dict(command=f"TUI_SUBSTITUTE={name} $CARGO_TARGET_DIR/debug/examples/harvest </dev/null",
                             exit=p.returncode))
    return controls


def helpers(tmp, target, cargo, run):
    cargo("check", "--features", "net", "--lib")
    cargo("rustc", "--example", "helper_probe", "--", "-Copt-level=3")
    exe=target/"debug/examples/helper_probe"
    audit.start(tmp)
    expected=run(exe)
    cases,fixed=map(int,expected.split())
    required={"tui_build_payload","tui_serve_name","tui_surface_mount","tui_policy_make","tui_policy_has",
              "tui_serve_credit","tui_helper_literal","tui_helper_view","tui_helper_next"}
    seen=audit.observe(tmp)
    assert cases==12466 and fixed==64 and seen==required,seen^required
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
    return dict(observations=cases,fixed=fixed,generated=n,bundles=n,kernel_payloads=n,calls=sorted(seen),
                controls=controls, wake_replacements=wake_controls(tmp, target),
                retirement=retirement(tmp, target, cargo, run))


def retirement(tmp, target, cargo, run):
    # The feature enables the actual message and VM types. The probe
    # supplies channel endpoints and never starts a listener or runtime.
    cargo("build", "--features", "net", "--example", "retirement")
    exe = target / "debug/examples/retirement"
    audit.start(tmp)
    expected = run(exe)
    cases, admissions, outbound = map(int, expected.split())
    required = {"tui_serve_retire", "tui_serve_admit", "tui_serve_outbound"}
    assert cases == 540 and admissions == 32 and outbound == 30
    assert audit.observe(tmp) == required
    vectors = run(exe, "vectors")
    assert vectors == Path("serve/oracle/outbound.lsrk").read_text()
    count = vectors.count("if tui_serve_outbound(")
    assert count == 29
    controls = []
    for mode, marker in (("TUI_BYPASS", "bypassed"), ("TUI_SUBSTITUTE", "substituted")):
        for name in sorted(required):
            audit.start(tmp)
            p = subprocess.run([exe], env=dict(os.environ, **{mode:name}),
                               text=True, capture_output=True, timeout=30)
            assert (tmp / "calls" / marker).read_text() == name
            assert (name in audit.observe(tmp)) == (mode == "TUI_SUBSTITUTE")
            assert p.returncode and "panicked" in p.stderr, (mode, name, p.stdout, p.stderr)
            controls.append(dict(command=f"{mode}={name} $CARGO_TARGET_DIR/debug/examples/retirement",
                                 exit=p.returncode))
    return dict(observations=cases, admissions=admissions, outbound=outbound,
                outbound_vectors=count, calls=sorted(required), controls=controls)
