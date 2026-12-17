"""@ref LLP 0046.044.004#trial — whole callers on the original arguments."""
import json
import subprocess

from live import HERE, LASER, require


def compare(src, graph, cases, name, why=None, limit=None):
    cmd = [LASER, "test-region", src, graph, "--replay", cases, "--exact-body",
           "--caller", name, "--json"]
    if limit:
        cmd.extend(["--exact-step-limit", str(limit)])
    test = subprocess.run(cmd, capture_output=True, text=True)
    p = json.loads(test.stdout)
    if why:
        require(test.returncode == 1 and not p["passed"] and why in p["error"], p)
        print("caller refusal", why, flush=True)
        return
    require(test.returncode == 0 and p["passed"] and p["test_only"] and not p["selectable"]
            and not p["proved"] and p["caller"] == name and p["expected_cases"] == p["cases"]
            and not p["termination_only"] and p["exact_step_limit"] == (limit or 10_000_000), p)
    print("caller", name, p["cases"], p["region_calls"], p["cases_without_calls"],
          p["steps"], p["guarded_peak_steps"], p["exact_step_bound"],
          p["linked_exact_blake3"], p["caller_c_blake3"], flush=True)
    return p


def thresholds():
    # 403 and 404 straddle ten million for an all-row cap.
    # Extra cases straddle the two dimensions in affordable().
    # With no uses all converge on pass one, with both columns empty.
    none = (1 << 32) - 1
    for rows, handlers in [(403,0), (404,0), (1024,0), (1025,0), (2,1024), (2,1025)]:
        stop = 2 * handlers
        graph = [none, none, 0, stop] + [none, none, stop, stop] * (rows-1)
        edges = [4, 0] * handlers
        z = [0] * (rows*4)
        show = lambda xs: json.dumps(xs, separators=(",", ":"))
        before = " ".join(map(show, (graph, edges, z, z, z, z)))
        yield f"{before} 9999 => 1 {show(z)} {show(z)}\n"


def check(w, reference):
    source = w / "composed.lsrk"
    source.write_text((w / "capped.lsrk").read_text() + (HERE / "quick.lsrk").read_text())
    graph = HERE / "solver_indexed.lsrm"
    cases = w / "calls.cases"
    original = "".join((w / (name+".cases")).read_text()
                       for name in ("solver", "invalid", "tight"))
    cases.write_text(original)
    for caller, bound in [("limited",706301), ("quick",7737341)]:
        p = compare(source, graph, cases, caller)
        require((p["cases"],p["region_calls"],p["cases_without_calls"]) == (722,718,4),p)
        require(p["steps"] == 3327827 and p["exact_step_bound"] == bound,p)
        for key in ("linked_exact_blake3", "credit_proof_blake3", "linked_trial_blake3"):
            require(p[key] == reference[key], key)
    cases.write_text("".join(thresholds()))
    p = compare(source, graph, cases, "quick")
    require(p["cases"] == p["region_calls"] == 6 and p["exact_step_bound"] == 9972680,p)

    d = HERE.parents[1] / "direct" / "holdouts"
    source.write_text((d / "swaps.lsrk").read_text() + (d / "twice.lsrk").read_text())
    swaps = d / "swaps.lsrm"
    calls = d / "twice.cases"
    p = compare(source, swaps, calls, "twice", limit=74)
    require((p["cases"],p["region_calls"],p["cases_without_calls"]) == (6,9,1),p)
    require(p["guarded_peak_steps"] == 52 and p["exact_step_bound"] == 74,p)
    compare(source, swaps, calls, "twice", "call 2, hardware case 1: cumulative streaming budget", 73)
    lines = calls.read_text().splitlines()
    cases.write_text(lines[-1] + "\n")
    compare(source, swaps, cases, "twice", "no calls reached")
    cases.write_text(lines[0] + "\n")
    # Doing nothing twice returns the same final bytes on this input.
    broken = w / "discard.lsrm"
    text = swaps.read_text()
    broken.write_text(text[:text.index("    str x11")] + text[text.index("    subs x3"):])
    compare(source, broken, cases, "twice", "call 1:")
