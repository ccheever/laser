"""@ref LLP 0046.044.003#revision — independent cases for induction and resets."""
import json

from indexed_trials import refuse
from live import HERE, require


def overlap(w, run):
    # Use the original K and complete Rust corpus. Replace the
    # post-index cursor by a two-word ascending record number.
    d = HERE.parents[1] / "direct" / "holdouts"
    body = (d / "overlap2.lsrm").read_text()
    for old, new in [
        ("lsr w1, w1, #0", "mov x11, #0"),
        ("ldp w7, w8, [x0], #8", "add x12, x0, x11, lsl #2\n    ldp w7, w8, [x12]"),
        ("subs x1, x1, #2", "add x11, x11, #2\n    cmp w11, w1"),
    ]:
        require(body.count(old) == 1, old)
        body = body.replace(old, new)
    path = w / "overlap_indexed.lsrm"
    path.write_text(body)
    run(d / "overlap2.lsrk", path, "overlap2", 19534, indexed=True)


def split(w):
    # Recompute the proposed time inequality from dimensions only.
    # No status, observed pass count, path, or edit enters this split.
    bounded, larger = [], []
    for line in (w / "solver.cases").read_text().splitlines(keepends=True):
        graph, edges, *_, limit = map(json.loads, line.split(" => ")[0].split())
        n, m = len(graph) // 4, len(edges) // 2
        bound = 42 + 41*n + 9*m + limit*n*(61 + 30*m)
        (bounded if bound <= 10_000_000 else larger).append(line)
    require((len(bounded), len(larger)) == (449, 72), "bound split")
    (w / "bounded.cases").write_text("".join(bounded))
    (w / "larger.cases").write_text("".join(larger))


def reject(w):
    # Use empty inputs for which none of these errors affect the answer.
    # Require a negative kernel decision, not a timeout or a failed replay.
    bad = w / "changed-loop.lsrm"
    empty = w / "empty-loop.cases"
    empty.write_text("[] [] [] [] [] [] 0 => 0 [] []\n")
    solver = (HERE / "solver_indexed.lsrm").read_text()
    for name, old, new in [
        ("stale carry", "    cmp w13, w15\n    b.hs invalid",
         "    cbnz w14, stale\n    cmp w13, w15\n  stale:\n    b.hs invalid"),
        ("unpaid reset", "  pass:", "    cbnz w7, reset\n  pass:"),
        ("skipped xor", "    eor x10, x8, x6",
         "    mov x10, #0\n    cbnz w7, test\n    eor x10, x8, x6\n  test:"),
        ("odd edge", "    tbnz w13, #0, invalid\n    cmp w13, w15",
         "    tbnz w13, #1, invalid\n    cmp w13, w15"),
    ]:
        require(solver.count(old) == 1, name)
        altered = solver.replace(old, new)
        if name == "unpaid reset":
            altered = altered.replace("    lsr w9, w7, #0", "  reset:\n    lsr w9, w7, #0")
        bad.write_text(altered)
        refuse(HERE / "carry.lsrk", bad, empty, "streaming proof failed")
        print("loop refusal", name, flush=True)


def check(w, run):
    overlap(w, run)
    rows = HERE / "initial_rows.lsrk"
    indexed = HERE / "initial_indexed.lsrm"
    run(rows, indexed, "scan", 113, indexed=True)
    run(rows, indexed, "rows", 146, indexed=True)
    split(w)
    source = HERE / "carry.lsrk"
    graph = HERE / "solver_indexed.lsrm"
    run(source, graph, "bounded", 449, indexed=True)
    run(source, graph, "invalid", 25, indexed=True)
    refuse(source, graph, w / "larger.cases", "streaming budget 32")
    print("loop refusal default time ceiling", flush=True)
    # @ref LLP 0046.044.003#limit-revision — unchanged instruction
    # evidence across the entire corpus, under the stress envelope.
    result = run(source, graph, "solver", 521, indexed=True, ceiling=1 << 42)
    require(result["exact_step_bound"] == 10_250_218_086, result)
    revised = pass_experiment(w, run)
    require(revised["steps"] == result["steps"], "unexpected change in solver steps")
    reject(w)
    import caller_trials
    caller_trials.check(w, result)


def pass_experiment(w, run):
    # @ref LLP 0046.044.003#pass-experiment — this is a new caller.
    # Only the captured, valid, initially empty solver inputs qualify.
    # Preserve the original Rust answer and both complete output arrays.
    import subprocess
    model = HERE / "PassLimit.lean"
    check = subprocess.check_output(["lean", "-j2", "-DwarningAsError=true", model],
                                    cwd=HERE.parents[2] / "lean/LaserCheck", text=True)
    require(check.strip() == "'PassLimit.settled' depends on axioms: [propext, Classical.choice, Quot.sound]", check)
    from pass_trials import native_caps
    cases = (w / "solver.cases").read_text().splitlines()
    caps = native_caps(w, cases)
    revised = []
    changed = 0
    require(len(cases) == len(caps), "incomplete cap list")
    for line, ceiling in zip(cases, caps):
        before, expected = line.split(" => ")
        graph, edges, defs, uses, incoming, after, limit = map(json.loads, before.split())
        n = len(graph)
        require(not n % 4 and len(defs) == len(uses) == len(incoming) == len(after) == n, n)
        require(not any(incoming) and not any(after) and 0 <= limit < (1 << 64)-1, "initial state")
        delayed, end = 0, 0
        for i in range(0, n, 4):
            left, right, start, stop = graph[i:i+4]
            require(end == start <= stop <= len(edges) and not stop % 2, "edge partition")
            normal = [v for v in (left, right) if v != 0xffffffff]
            reads = normal + edges[start:stop:2]
            require(all(0 <= v < n and v % 4 == 0 for v in reads), "row index")
            delayed += any(v <= i for v in reads)
            end = stop
        require(end == len(edges), "missing records")
        require(ceiling == min(limit, delayed + 2), "K and independent count differ")
        changed += ceiling != limit
        revised.append(before.rsplit(" ", 1)[0] + f" {ceiling} => {expected}\n")
    (w / "structural.cases").write_text("".join(revised))
    require(changed == 113, changed)
    print("pass cap changed", changed, flush=True)
    p = run(HERE / "carry.lsrk", HERE / "solver_indexed.lsrm", "structural", 521, indexed=True)
    require(p["exact_step_bound"] == 706301, p)
    run(HERE / "carry.lsrk", HERE / "solver_indexed.lsrm", "tight", 176, indexed=True)
    return p
