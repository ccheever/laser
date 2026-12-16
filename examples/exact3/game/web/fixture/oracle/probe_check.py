"""Keep the pinned typed component and renderer glue, replace the three decisions."""
from pathlib import Path
import hashlib
import subprocess
import runpy


def compare(g, libs, src, reference):
    w, env, run = g["work"], g["env"], g["run"]
    result = runpy.run_path("oracle/dispatch.py")["build"](w, run, "test")
    env["DISPATCH_ABI"] = str(w/"dispatch.rs")
    text = src.read_text()
    for original, replacement in [
        ("match args.panic_at {", "match setup_fault(args.panic_at) {"),
        ("104 => {", "1 => {"), ("105 => {", "2 => {"),
        ('if args.panic_at == 102 {\n            panic!("{}tail-fix", "λ".repeat(550));\n        }',
         'probe_tick(args.panic_at);'),
        ("let mode = w.resource::<ProbeMode>().0;", "let mode = probe_look(w.resource::<ProbeMode>().0);"),
        ("mode == 100", "mode == 1"), ("mode == 101", "mode == 2"), ("mode == 103", "mode == 3"),
    ]:
        assert text.count(original) == 1, original
        text = text.replace(original, replacement)
    adapted = w/"probe_game.rs"
    adapted.write_text(text+"\n"+Path("oracle/adapter/probes.rs").read_text())
    exe = w/"probe_game"
    g["rustlib"]("refusal_probes", adapted, libs, False)
    g["rustc"]("oracle/probe.rs", exe, libs, ["-L","native="+str(w),"-l","static=dispatch"])
    env.pop("PROBE_FAULT", None)
    env.pop("PROBE_RESTORE", None)
    assert run(exe) == reference, "K changed the refusal trace"
    verified = []
    try:
        for site, mode in [("setup",104), ("tick",102), ("look",100)]:
            env["PROBE_FAULT"] = site
            # Missing the selected refusal makes the harness fail its
            # expected status assertion, before printing the full trace.
            failure = subprocess.run([exe], text=True, capture_output=True, env=env)
            g["evidence"]["commands"].append(["PROBE_FAULT="+site+" $WORK/probe_game",failure.returncode])
            assert failure.returncode == 101, failure.stderr
            assert "assertion `left == right` failed: "+str(mode)+" " in failure.stderr, failure.stderr
            assert reference.startswith(failure.stdout)
            env["PROBE_RESTORE"] = "1"
            assert run(exe) == reference, site
            del env["PROBE_RESTORE"]
            verified.append(site)
    finally:
        env.pop("PROBE_FAULT", None)
        env.pop("PROBE_RESTORE", None)
    result["controlled_sites"] = verified
    result["trace_sha256"] = hashlib.sha256(reference.encode()).hexdigest()
    result["sessions"] = len(reference.splitlines())
    g["evidence"]["dispatch"] = result
    print(result)
