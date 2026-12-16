"""@ref LLP 0046.044.001#exact-indexed-access — guarded and unchanged words."""
import json
import subprocess

from live import HERE, LASER, require


def record(identities, p, graph, cases, count):
    require(p["exact_body_words"] == p["source_words"] < p["exact_linked_words"] < p["linked_trial_words"], p)
    identity = p["credit_proof_blake3"], p["linked_exact_blake3"]
    require(identities.setdefault(graph, identity) == identity, (graph, "input-dependent proof or image"))
    print("exact", graph.stem, cases, count, p["exact_body_words"], p["exact_linked_words"],
          p["credit_proof_ms"], p["exact_build_ms"], p["exact_trial_ms"], *identity, flush=True)


def reject_reason(p, reason):
    # A missing prover, a timeout or a syntax error cannot pass a negative test.
    if reason == "streaming proof failed":
        reason = "validImage image views clocks tests indexing graph claims = true\nis false"
    require(p.returncode == 1 and reason in json.loads(p.stdout)["error"],
            (reason, p.stdout[:360], p.stderr[:120]))


def refuse(source, graph, cases, reason):
    p = subprocess.run([LASER, "test-region", source, graph, "--replay", cases,
                        "--json", "--exact-body"], capture_output=True, text=True)
    reject_reason(p, reason)


def index_mutations(w, source, base):
    # Every alteration passes ordinary guarded execution on this input.
    # None is sufficient evidence for the unchanged instruction trial.
    empty = w / "empty.cases"
    empty.write_text("[] [] [] [] [] 0 0 " + "0 " * 8 + "=> " + "0 " * 8 + "[] []\n")
    for name, old, new in [
        ("stale flags", "b.hs common", "cmn w9,#1\n    b.hs common"),
        ("operand change", "b.hs common", "mov x9,#1\n    b.hs common"),
        ("second lane", "b.hs common", "ldp w11,w9,[x4]\n    b.hs common"),
        ("same target", "b.hs common", "b.hs enter\n  enter:"),
        ("bypass", "cmp w9, w7", "cbnz w9, enter\n    cmp w9, w7"),
        ("wrong width", "cmp w9, w7", "mov x12,#1\n    add x9,x9,x12,lsl #32\n    cmp w9,w7"),
        ("wrong view", "len(incoming,4)", "len(after,4)"),
        ("wrong stride", "lsl #5", "lsl #6"),
        ("pair overrun", "[x10]", "[x10,#16]"),
        ("overwritten cap", "cmn w10, #1", "mov x7,#9\n    cmn w10,#1"),
        ("back edge", "b.ne row", "b.ne enter"),
    ]:
        require(base.count(old) == 1, name)
        text = base.replace(old, new)
        if name in ("bypass", "back edge"):
            text = text.replace("    add x10,", "  enter:\n    add x10,")
        graph = w / "bad_index.lsrm"
        graph.write_text(text)
        refuse(source, graph, empty, "streaming proof failed")
        print("indexed refusal", name, flush=True)


def stores(w, run):
    # The address remains valid after overwriting its index. The store
    # writes only the second word. An odd tail is outside the block.
    k = w / "replace.lsrk"
    k.write_text("""fn replace(edit a:Slice[u64],i:u32,v:u64)->u64:
  facets no_gc, fuel
  if i>=(a.len>>1): return 0
  let j=(i<<1)+1
  let old=a[j]
  a[j]=v
  return old
""")
    graph = w / "replace.lsrm"
    graph.write_text("""machine arm64 replace:
  bind x0=base(a)
  bind w1=len(a,2)
  bind w2=i
  bind x3=v
  returns x4
  start:
    lsr w2,w2,#0
    cmp w2,w1
    mov x4,#0
    b.lo selected
    ret
  selected:
    add x5,x0,x2,lsl #4
    mov x2,#0
    ldr x4,[x5,#8]
    str x3,[x5,#8]
    ret
""")
    (w / "replace.cases").write_text(
        "[] 0 1 => 0 []\n[1] 0 1 => 0 [1]\n"
        "[1,2,3,4,5] 1 9 => 4 [1,2,3,9,5]\n"
        "[1,2,3,4,5] 2 9 => 0 [1,2,3,4,5]\n"
        "[1,2] 4294967295 3 => 0 [1,2]\n")
    run(k, graph, "replace", 5, indexed=True)


def check(w, run):
    k = HERE / "join.lsrk"
    join = HERE / "join.lsrm"
    split = HERE / "join_split.lsrm"
    run(k, split, "join", 1095, indexed=True)
    for g in [join, w / "early.lsrm", split]:
        run(k, g, "indexed", 432, indexed=True)

    # One giant limit can still exit immediately through a checked prefix.
    # Keep all 4,900 in the original guarded test. Check the exclusions
    # separately, retaining the first refusal as the outcome for that batch.
    d = HERE.parents[1] / "direct" / "holdouts"
    cycle = d / "cycle.lsrk"
    cases = (w / "cycle.cases").read_text().splitlines(True)
    short, long = [], []
    for line in cases:
        links, start, limit = line.split()[:3]
        unbounded = int(limit) == 2**64-2 and int(start) < len(json.loads(links))
        (long if unbounded else short).append(line)
    require((len(short), len(long)) == (4490, 410), "cycle split")
    (w / "within.cases").write_text("".join(short))
    (w / "large.cases").write_text("".join(long))
    run(cycle, d / "cycle.lsrm", "within", 4490, indexed=True)
    refuse(cycle, d / "cycle.lsrm", w / "large.cases", "streaming budget 32")
    print("indexed cycle excluded", len(long), flush=True)
    run(cycle, d / "cycle_bound.lsrm", "cycle", 4900, indexed=True)
    run(cycle, d / "cycle_bound.lsrm", "rings", 144, indexed=True)
    stores(w, run)
    index_mutations(w, k, join.read_text())
