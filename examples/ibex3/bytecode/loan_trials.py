"""@ref LLP 0046.044.001#complete-a-traversal-before-reloading-a-field — compare independent edge schedules."""
from indexed_trials import refuse
from live import HERE, require


def split_capture(w):
    with ((w / "join.cases").open("w") as joins,
          (w / "solver.cases").open("w") as solver,
          (w / "handlers.cases").open("w") as handlers,
          (w / "capture").open() as cases):
        for line in cases:
            if line.startswith("solve "):
                solver.write(line[6:])
            elif line.startswith("handler "):
                handlers.write(line[8:])
            else:
                joins.write(line)


def challenge(w, source, template):
    # Each change leaves the empty example observationally identical.
    # Require a negative kernel decision even when guarded replay passes.
    graph = w / "changed.lsrm"
    empty = w / "empty-field.cases"
    empty.write_text("[] [] 1 2 3 4 => 1 2 3 4\n")
    for name, old, new in [
        ("unchecked lane", "ldp w11, w12", "ldp w12, w11"),
        ("truncated walk", "subs x2, x2, #2", "cbnz w11, ready\n    subs x2, x2, #2"),
        ("failure continues", "b.hs done", "b.hs ready"),
        ("skip first", "cbz x2, ready", "cbz x2, ready\n    cbnz w7, ready"),
        ("pending changed", "cmp w11, w7", "mov x11,#0\n    cmp w11,w7"),
        ("stale carry", "b.hs done", "cmn w11,#1\n    b.hs done"),
        ("missing bit", "tbnz w11, #1", "tbnz w11, #0"),
        ("lost alignment", "tbnz w11, #0", "tbz w11, #0"),
        ("short step", "ldr w11, [x0], #8", "ldr w11, [x0], #4"),
        ("low byte only", "ldr w11, [x0]", "ldrb w11, [x0]"),
        ("wrong clock", "w2=len(edges)", "w2=len(incoming)"),
        ("validator lane", "ldr w11, [x0]", "ldp w12,w11,[x0]"),
    ]:
        require(template.count(old) == 1, name)
        graph.write_text(template.replace(old, new))
        refuse(source, graph, empty, "streaming proof failed")
        print("field refusal", name, flush=True)

    other = w / "other.lsrk"
    other.write_text(source.read_text().replace("(edges:", "(other,edges:"))
    graph.write_text(template.replace("x1=base(edges)", "x1=base(other)"))
    empty.write_text("[] [] [] 1 2 3 4 => 1 2 3 4\n")
    refuse(other, graph, empty, "streaming proof failed")
    print("field refusal other argument", flush=True)

    other.write_text(source.read_text().replace("(edges:", "(edit edges:"))
    graph.write_text(template.replace("  handler:", "    mov x11,#16\n    str w11,[x1]\n  handler:"))
    empty.write_text("[] [] 1 2 3 4 => 1 2 3 4 []\n")
    refuse(other, graph, empty, "streaming proof failed")
    print("field refusal edited argument", flush=True)


def check(w, run):
    d = HERE.parents[1] / "direct" / "holdouts"
    run(d / "swaps.lsrk", d / "swaps_streams.lsrm", "swaps", 5698, indexed=True)
    source = HERE / "handlers.lsrk"
    graph = HERE / "handlers.lsrm"
    template = graph.read_text()
    # Validate pairs with a different temporary and interpose independent
    # work across CMP/B.HS. Keep the two lanes distinct on reload.
    begin = template.index("    ldr w11")
    end = template.index("    subs x2")
    loop = template[begin:end].replace("w11", "w8").replace("ldr w8,", "ldp w8, w9,")
    loop = loop.replace("    b.hs", "    mov x10, #1\n    b.hs")
    variant = w / "handler_pair.lsrm"
    variant.write_text(template[:begin] + loop + template[end:])
    # The first invalid edge must suppress the entire reduction, even
    # when earlier edges alone would have changed the accumulator.
    lines = [
        "[] [] 1 2 3 4 => 1 2 3 4",
        "[0,1] [7,0,0,0] 0 0 0 0 => 5 0 0 0",
        "[4,900,0,0] [3,0,0,0,32,0,0,0] 1 2 4 8 => 35 2 4 8",
    ]
    for n in range(9):
        values = "[" + ",".join(["255"] * n) + "]"
        for edges in ("[0]", "[0,1,0]", "[0,1,1,2]", "[0,1,2,3]", "[0,1,8,0]", "[4294967295,0]"):
            lines.append(f"{edges} {values} 1 2 3 4 => 1 2 3 4")
    (w / "edge-tests.cases").write_text("\n".join(lines) + "\n")
    for g in (graph, variant, HERE / "handlers_fused.lsrm", HERE / "handlers_reuse.lsrm"):
        run(source, g, "handlers", 894, indexed=True)
        run(source, g, "edge-tests", len(lines), indexed=True)
        run(source, g, "edge-bits", 323, indexed=True)
    challenge(w, source, template)
    lifetimes(w, source)


# @ref LLP 0046.044.002#revision — passing one replay cannot justify a reset.
def lifetimes(w, source):
    body = (HERE / "handlers_reuse.lsrm").read_text()
    graph = w / "changed.lsrm"
    cases = w / "lifetime.cases"
    cases.write_text("[] [] 1 2 3 4 => 1 2 3 4\n")
    for name, old, new, reason in [
        ("wrong pretest", "cbz w3, done", "cbz w7, done", "unproved positive"),
        ("reset", "    lsr w2, w3, #0\n  validate:", "  again:\n    lsr w2, w3, #0\n  validate:", None),
        ("overwritten source", "  validate:", "    mov x3, #2\n  validate:", "no finite streaming"),
        ("skipped count", "    add x0, x1, #0",
         "    add x0, x1, #0\n    mov x2, #2\n    cbnz w7, validate", None),
        ("changed count", "  validate:", "    mov x2, #2\n  validate:", "no finite streaming"),
    ]:
        require(body.count(old) == 1, name)
        altered = body.replace(old, new)
        if name == "reset":
            altered = altered.replace("b.ne validate", "b.ne again")
        graph.write_text(altered)
        refuse(source, graph, cases, reason or "streaming proof failed")
        print("lifetime refusal", name, flush=True)

    # Preflight independently rejects undefined registers and high bits.
    graph.write_text(body.replace("    add x0, x1, #0",
                                  "    cbnz w7, skip\n    add x0, x1, #0\n  skip:"))
    refuse(source, graph, cases, "undefined input x0")
    print("preflight refusal skipped copy", flush=True)
    cases.write_text("[0,1] [7,0,0,0] 0 0 0 0 => 5 0 0 0\n")
    graph.write_text(body.replace("cbz w3, done", "cbz x3, done"))
    refuse(source, graph, cases, "undefined upper bits x3")
    print("preflight refusal pretest width", flush=True)
