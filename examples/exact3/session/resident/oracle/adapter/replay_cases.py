"""Rerun each passing case alone, with a fresh per-process binding trace."""
import json
import os
from pathlib import Path
import shutil
from results import assigned


def replay_cases(tree, dest, run, report):
    results = assigned((dest/"adapted-exact-session.log").read_text())
    p = run("cargo","test","--offline","--locked","-p","exact-session","--lib",
            "--test","notes_slice","--no-run","--message-format=json",cwd=tree)
    executables = {}
    for line in p.stdout.splitlines():
        if not line.startswith("{"): continue
        msg = json.loads(line)
        if msg.get("executable"):
            executables[msg["target"]["name"]] = msg["executable"]
    base = dest/"case-hits"
    if base.exists(): shutil.rmtree(base)
    base.mkdir()
    traces = {}
    for path, cases in results.items():
        if path.endswith("/fixtures.rs"): continue
        prefix = ""
        if "/src/" in path:
            prefix = "state::tests::" + ("audit_regressions::" if "audit_regressions" in path else "")
        target = executables["exact_session" if prefix else "notes_slice"]
        seen = {}
        for name,status in cases.items():
            if status != "ok": continue
            hits = base/name
            hits.mkdir()
            p = run(target,"--exact",prefix+name,"--test-threads=1",cwd=tree/"session",
                    env={**os.environ,"RESIDENT_TRACE":str(hits)},check=False,timeout=180)
            assert p.returncode==0 and "1 passed" in p.stdout, (name,p.stdout[-1200:],p.stderr[-800:])
            seen[name] = sorted(h.name for h in hits.iterdir())
        traces[path] = seen
        print(path,"individual K traces",sum(bool(v) for v in seen.values()),"of",len(cases),flush=True)
    report["case_hits"] = traces

    # Re-run the two reviewed paths in the original test executable too.
    # Faulted executions cannot supply a clean per-case or suite hit.
    checks = [
        ("audit_regressions::holds_presented_updates_seen_presented_selection_staleness_and_replay",
         "ses_resident_may_drain", "revisions engine 0"),
        ("answer_authorization_counts_held_and_archived_lookups",
         "tickets.lookup", "assertion `left == right` failed"),
    ]
    negative = base/"negative"
    negative.mkdir()
    refused = {}
    for case, binding, reason in checks:
        name = "state::tests::"+case
        for mode in ("skip", "change"):
            fault = mode+"/"+binding
            p = run(executables["exact_session"], "--exact", name, "--test-threads=1",
                    cwd=tree/"session", check=False, timeout=180,
                    env={**os.environ, "RESIDENT_TRACE":str(negative), "RESIDENT_FAULT":fault})
            assert p.returncode and "1 failed" in p.stdout and reason in p.stdout+p.stderr, (fault,p.stdout,p.stderr)
            refused[fault] = name
    report["original_case_faults_refused"] = refused
