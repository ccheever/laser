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
    require(test.returncode == 0 and p["passed"], p)
    # @ref LLP 0047.010.004#what-ran — a second occurrence of the
    # 23-word merge and its return share the first linked body.
    direct = p["source_words"]
    if p["direct_leaf_blake3"] == "82742f7b09f9ef277cdd1c2ed0283f99ddbaed083c4ba24700ac017974b09268":
        require(direct == p["exact_body_words"] == 173 and not p["call_refinement_proved"]
                and [s["bl_word"] for s in p["private_calls"]] == [99, 103], p)
        direct = 149
    require(p["test_only"] and not p["selectable"]
            and not p["proved"] and p["caller"] == name and p["expected_cases"] == p["cases"]
            and p["direct_site_checked"] and p["direct_linked_words"] == direct
            and p["direct_leaf_blake3"] != p["linked_exact_blake3"]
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

    # A scalar result aliases its input. All of the caller-visible
    # bits are unchanged but the physical X register has high bits set.
    source.write_text("""fn keep(x:u32)->u32:
  facets no_gc, fuel
  return x

fn relay(x:u32)->u64:
  facets no_gc, fuel
  let y=keep(x:)
  return as_u64(y)
""")
    word = w / "word.lsrm"
    word.write_text("machine arm64 keep:\n  bind w15=x\n  returns w15\n  start:\n    ret\n")
    cases.write_text("0 => 0\n1 => 1\n4294967295 => 4294967295\n")
    p = compare(source, word, cases, "relay")
    require(p["direct_linked_words"] == 1 and p["region_calls"] == 3, p)
    word.write_text(word.read_text().replace("returns w15", "returns w9")
                    .replace("    ret", "    lsr w9,w15,#0\n    ret"))
    p = compare(source, word, cases, "relay")
    require(p["direct_linked_words"] == 2 and p["region_calls"] == 3, p)

    d = HERE.parents[1] / "direct" / "holdouts"
    source.write_text((d / "swaps.lsrk").read_text() + (d / "twice.lsrk").read_text())
    pressure = compare(d / "pressure.lsrk", d / "pressure.lsrm",
                       d / "pressure.cases", "load_all")
    require(pressure["region_calls"] == 2 and pressure["direct_linked_words"] == 5, pressure)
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
