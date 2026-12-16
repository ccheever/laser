"""Prove selected K and Arm64 model results. No build or verification cache."""
import argparse
import hashlib
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
LASER = ROOT / "target/release/laser"
LEAN = ROOT / "lean/LaserCheck"
MODEL = LEAN / "LaserCheck/MachineResult.lean"
ALLOWED = {"propext", "Quot.sound", "Classical.choice"}


# Keep the public conclusion apart from the decoder and proof tactics.
# Its equivalence to the internal predicate must hold for every program.
CLAIM = """
def claim (p : Program) : Prop :=
  match portable p, machine p with
  | some k, some a => ∀ w : Nat → BitVec 64, k.map (eval w) = a.map (eval w)
  | _, _ => False

theorem asClaim (p : Program) : Equivalent p ↔ claim p := by
  unfold Equivalent claim
  cases portable p <;> cases machine p <;> rfl
"""


def require(test, msg):
    if not test:
        raise ValueError(msg)


def model_text():
    header = "import LaserCheck.MachineResult\n"
    lemmas = MODEL.with_name("MachineLemmas.lean").read_text()
    require(lemmas.startswith(header), "unexpected machine lemma imports")
    return MODEL.read_text() + lemmas[len(header):]


def nat(n, bound=1 << 64):
    require(type(n) is int and 0 <= n < bound, "invalid numeric field")
    return str(n)


def reg(s, kind):
    match = re.fullmatch(kind + r"([0-9]+)", s)
    require(match is not None, "invalid register")
    return int(nat(int(match[1]), 8 if kind == "v" else 16))


def node(data, inner=False):
    # Only closed tags and checked decimal integers enter the theorem.
    tag, *args = data
    if inner:
        require(tag in ("lit", "left", "right", "binary"), "invalid loop binding")
    if tag == "loop" and len(args) == 4:
        n, initial, body, update = args
        require(1 <= len(initial) <= 6 and len(update) == len(initial) and len(body) <= 256 and n > 0,
                "invalid loop state")
        slots = lambda ids: "[" + ",".join(nat(i, 256) for i in ids) + "]"
        ops = ",".join(node(e, True) for e in body)
        return f".loop {nat(n, 65)} {slots(initial)} ⟨[{ops}],{slots(update)}⟩"
    if tag == "slot" and len(args) == 2:
        return f".slot {nat(args[0], 256)} {nat(args[1], 6)}"
    if tag == "read" and len(args) == 2:
        return f".read {nat(args[0], 6)} {nat(args[1], 64)}"
    if tag in ("arg", "lit") and len(args) == 1:
        return f".{tag} {nat(args[0])}"
    if tag in ("left", "right") and len(args) == 2:
        return f".{tag} {nat(args[0], 256)} {nat(args[1], 64)}"
    if ((tag == "binary" and len(args) == 3 and args[0] in ("add", "sub", "mul", "band", "bor", "xor"))
            or (tag == "select" and len(args) == 5 and args[0] in ("eq", "ne", "lt", "le", "gt", "ge"))):
        return f".{tag} .{args[0]} " + " ".join(nat(a, 256) for a in args[1:])
    raise ValueError("unsupported typed operation")


def words(p):
    values = [op["expected_word"] for op in p["code"]]
    require(1 <= len(values) <= 64 and all(re.fullmatch("0x[0-9a-f]{8}", s) for s in values),
            "expected one through 64 complete Arm64 words")
    return values


def place(s):
    lane = re.fullmatch(r"v([0-7])\.d\[([01])\]", s)
    if lane:
        return 16 + 2*int(lane[1]) + int(lane[2])
    r = reg(s,"x")
    require(s == f"x{r}", "noncanonical register")
    return r


def results(p, ref):
    if ref["version"] == 1:
        r = reg(p["output"].removesuffix(":u64"), "x")
        require(ref["returns"] == "u64" and "outputs" not in p and p["output"] == f"x{r}:u64",
                "result type mismatch")
        return [r], [ref["result"]]
    # Ask the ordinary layout query separately for the declaration.
    # Neither the result slots nor the map can define their own arity.
    layout = p["declaration"]
    fields = [field["name"] for field in layout["fields"]]
    require(layout["kind"] == "record" and layout["name"] == p["record"]
            and layout["revision"] == p["source_blake3"] and layout["ownership"] == "Copy"
            and all(field["size"] == 8 for field in layout["fields"]), "record declaration mismatch")
    require(ref["version"] == 2 and p["scope"] == "block" and "output" not in p
            and fields == ref["u64_fields"] and p["record"] == ref["returns"] and 2 <= len(fields) <= 8
            and len(fields) == len(set(fields)) == len(ref["results"])
            and [out["field"] for out in p["outputs"]] == fields
            and all(out["type"] == "u64" for out in p["outputs"]), "record outputs mismatch")
    return [place(out["register"]) for out in p["outputs"]], ref["results"]


def destination(p, arity):
    # @ref LLP 0046.035#revision — keep the result object separate
    # from every view. Lean independently decodes all suffix words.
    keys = {"result_base","result_stores","exclusive_result","store_target"}
    size = int(nat(p["write_bytes"], 65))
    if not size:
        require(not keys.intersection(p), "unexpected result stores")
        return "none"
    require(keys.issubset(p) and arity >= 2 and size == arity*8
            and p["exclusive_result"] == "caller_obligation"
            and p["store_target"] == "result_or_comparison_scratch", "result stores")
    layout = p["declaration"]
    require(layout["size"] == size and layout["align"] == 8
            and [field["offset"] for field in layout["fields"]] == list(range(0,size,8)),
            "result layout")
    r = reg(p["result_base"],"x")
    n = int(nat(p["result_stores"],9))
    require(p["result_base"] == f"x{r}" and 0 < n <= len(p["code"]), "result suffix")
    return f"some ({r}, {n})"


def literal(p):
    ref = p["proof_input"]
    require(ref["version"] in (1, 2) and p["target"] == "arm64" and p["scope"] in ("leaf", "block")
            and p["stack_bytes"] == 0 and 1 <= len(ref["nodes"]) <= 256,
            "unsupported proof input")
    loops = [row for row in ref["nodes"] if row[0] == "loop"]
    require(len(loops) <= 1 and len(ref["nodes"]) +
            sum(len(arg) for row in loops for arg in row[2:]) <= 256, "unsupported proof size")
    locations = [arg.split(":")[0] for arg in p["inputs"]]
    registers = [place(name) for name in locations]
    count = len(registers)
    require(1 <= count <= 6, "input count")
    size = int(nat(p["read_bytes"], 385))
    layout = [(0, 0)] * count
    if size and count > 1:
        require("element_bytes" not in p and "prefix_elements" not in p, "aggregate view unit")
        seen = []
        for view in p["views"]:
            i = int(nat(view["parameter"], count))
            require(registers[i] < 16 and view["register"] == f"x{registers[i]}", "view register")
            unit = int(nat(view["element_bytes"], 9))
            extent = int(nat(view["prefix_bytes"], 65))
            require(unit in (1, 8) and extent in (16, 32, 48, 64)
                    and int(nat(view["prefix_elements"], 65))*unit == extent, "view unit mismatch")
            layout[i] = unit, extent
            seen.append(i)
        require(seen == sorted(set(seen)) and sum(n for _, n in layout) == size, "view mismatch")
    else:
        unit = p["element_bytes"]
        require("views" not in p and type(unit) is int and type(p["prefix_elements"]) is int and
                ((size and unit in (1, 8) and p["prefix_elements"] * unit == size)
                 or (not size and unit == p["prefix_elements"] == 0)), "view unit mismatch")
        layout[0] = unit, size
    kinds = {0: "u64", 1: "Slice[u8]", 8: "Slice[u64]"}
    require(ref["params"] == [kinds[u] for u, _ in layout], "K signature mismatch")
    require(p["inputs"] == [name + ":" + ("base" if u else "u64")
                            for name, (u, _) in zip(locations, layout)], "input type mismatch")
    def encode(row):
        if row[0] == "read" and count == 1:
            require(len(row) == 2, "invalid single-view index")
            row = ["read", 0, row[1]]
        return node(row)
    outputs, ids = results(p, ref)
    masks = {"x": 0, "v": 0}
    for name in p["register_writes"]:
        require(type(name) is str and name[:1] in masks, "invalid register write")
        masks[name[0]] |= 1 << reg(name, name[0])
    require(all(type(p[k]) is bool for k in ["reads_nzcv", "writes_nzcv"]), "missing flag effects")
    arity = 1 if ref["version"] == 1 else len(p["declaration"]["fields"])
    fields = [str(registers), str(arity), str(outputs), destination(p, arity), str(layout), str(masks["x"]), str(masks["v"]),
              str(p["reads_nzcv"]).lower(), str(p["writes_nzcv"]).lower(), str(p["scope"] == "leaf").lower(),
              "[" + ",".join(words(p)) + "]",
              "[" + ",".join(map(encode, ref["nodes"])) + "]", "[" + ",".join(nat(i, 256) for i in ids) + "]"]
    return "⟨" + ", ".join(fields) + "⟩"


def theorem(p, index):
    finish = """  all_goals try solve
    | simp only [complement, BitVec.or_comm, difference_zero, eq_self, and_true, forall_const]
  all_goals simp [difference_zero, complement, highMask, lane_mask, BitVec.and_or_distrib_right, BitVec.and_or_distrib_left,
    BitVec.and_comm, BitVec.or_eq_zero_iff, and_assoc, and_comm, and_left_comm, BitVec.add_comm, BitVec.mul_comm]"""
    if len(p.get("outputs", [])) > 6:
        finish = "  all_goals try simp only [complement, BitVec.or_comm, difference_zero, eq_self, and_true, forall_const]"
    return f"""
def packet{index} : Program := {literal(p)}
set_option maxRecDepth 4096 in
set_option linter.unusedSimpArgs false in
theorem result{index} : claim packet{index} := by
  apply (asClaim _).mp
  decode_closed
  simp only [agree, List.map_cons, List.map_nil, List.cons.injEq, and_true, eval, evalState, Op.apply, top, larger_lt, peak_lt]
  all_goals try simp (disch := simp [advance, Binding.run, List.getD, Op.apply,
    BitVec.add_assoc, BitVec.add_comm, swapMiddle, BitVec.or_comm, BitVec.and_comm])
    only [rev_exact, count_loop, four_loop, wide_exact, pair_exact,
    show BitVec.ofNat 64 0 = 0 from rfl, BitVec.zero_add, BitVec.ofNat_add]
  all_goals try simp only [forall_const, show ∀ x : Word, 0 + x = x from BitVec.zero_add]
  all_goals try (intros; rfl)
  all_goals try (intros; repeat' apply And.intro; all_goals rfl)
  all_goals try simp only [Rel.test]
  all_goals try simp only [lastLane, clearHigh, BitVec.rotateRight_def]
{finish}
  all_goals intros; repeat' apply And.intro
  all_goals rfl
#print axioms result{index}
"""


def query(path, name):
    p = json.loads(subprocess.check_output([LASER, "query", "machine", path, name, "--proof-input"]))
    require(p["function"] == name and p["equivalence"] == "unverified" and not p["linked"],
            "unexpected source report")
    if p["proof_input"]["version"] == 2:
        raw = subprocess.check_output([LASER, "query", "layout", path, p["record"], "--json"],
                                      stderr=subprocess.PIPE, timeout=15)
        p["declaration"] = json.loads(raw)
    return p


def script(model, packets, witness=None):
    if witness is None:
        body = CLAIM + "".join(theorem(p, i) for i, p in enumerate(packets))
    else:
        require(len(packets) == 1 and 1 <= len(witness) <= 48, "provide 1 to 48 words for one function")
        values = ",".join(nat(x) for x in witness)
        body = f"""
def packet0 : Program := {literal(packets[0])}
theorem result0 : disagrees packet0 [{values}] = true := by decide +kernel
#print axioms result0
"""
    return model + "\nnamespace Laser.Machine\n" + body + "\nend Laser.Machine\n"


def digest(data):
    return hashlib.sha256(data).hexdigest()


def check_axioms(output, count):
    lines = output.strip().splitlines()
    require(len(lines) == count, "incomplete Lean axiom report")
    reports = []
    for i, line in enumerate(lines):
        if line == f"'Laser.Machine.result{i}' does not depend on any axioms":
            reports.append([])
            continue
        match = re.fullmatch(rf"'Laser\.Machine\.result{i}' depends on axioms: \[([^]]+)\]", line)
        require(match is not None, f"unexpected axiom report for result{i}")
        names = match[1].split(", ")
        require(set(names) <= ALLOWED, f"disallowed axiom in result{i}")
        reports.append(names)
    return reports


def proof(packets, witness=None):
    require(1 <= len(packets) <= 32, "request 1 to 32 proofs")
    require(len({p["source_blake3"] for p in packets}) == 1, "inconsistent source snapshots")
    model = model_text()
    src = script(model, packets, witness)
    version = subprocess.check_output(["lean", "--version"], cwd=LEAN, text=True, timeout=15).strip()
    out = subprocess.run(["lean", "-M", "2048", "-DwarningAsError=true", "--stdin"], input=src, text=True,
                         capture_output=True, cwd=LEAN, timeout=60)
    if out.returncode:
        log = out.stderr + out.stdout
        for msg in ("invalid portable computation", "unsupported machine computation or effects"):
            if msg in log:
                raise ValueError(msg)
        raise ValueError("Lean did not close the requested theorem\n" + log[:1200])
    axioms = check_axioms(out.stdout, len(packets))
    results = []
    for p, deps in zip(packets, axioms):
        raw = json.dumps(p, sort_keys=True, separators=(",", ":")).encode()
        results.append({"function": p["function"], "packet_sha256": digest(raw),
                        "words": words(p), "axioms": deps})
    return {"evidence": "model_equivalence" if witness is None else "model_counterexample",
            "coverage": "valid inputs, selected computation only", "witness_u64": witness,
            "source_blake3": packets[0]["source_blake3"], "model_sha256": digest(model.encode()),
            "extractor_sha256": digest(LASER.read_bytes()), "driver_sha256": digest(Path(__file__).read_bytes()),
            "theorems_sha256": digest(src.encode()), "lean": version, "results": results,
            "linked_observation": None, "caller_verified": False}


def linked_words(data, labels):
    # The caller supplies function symbols in this exact snapshot.
    require(data[:8] == bytes.fromhex("cffaedfe0c000001") and data[12:16] == bytes([2, 0, 0, 0]),
            "expected a thin Arm64 Mach-O executable")
    require(labels and all(re.fullmatch(r"[A-Za-z_]\w*", s) for s in labels), "expected symbol names")
    text = subprocess.check_output(["llvm-objdump", "--disassemble-zeroes", "--section=__text",
                                    "--disassemble-symbols=" + ",".join(sorted(set(labels))), "-"],
                                   input=data, timeout=30).decode()
    entries = re.findall(r"^[ \t]*([0-9a-f]+) <(_?\w+)>:\n((?:[ \t]*[0-9a-f]+:.*\n)+)", text, re.M)
    rows = {}
    for start, name, listing in entries:
        require(name not in rows and int(start, 16) % 4 == 0, "ambiguous or unaligned symbol")
        body = []
        for line in listing.splitlines():
            m = re.fullmatch(r"\s*([0-9a-f]+):\s+([0-9a-f]{8})\s+.*", line)
            require(m and int(m[1], 16) == int(start, 16) + len(body)*4, "noncontiguous words")
            body.append("0x" + m[2])
        rows[name] = (int(start, 16), body)
    require(set(rows) == set(labels), "missing or unexpected symbol")
    return rows


def require_body(data, symbol, expected):
    # @ref LLP 0046.040.007#implementation — a fixed symbol with
    # no relocation allowance. Reject missing and additional words.
    require(expected and all(re.fullmatch("0x[0-9a-f]{8}", w) for w in expected),
            "expected canonical pinned words")
    start, actual = linked_words(data, [symbol])[symbol]
    for i, (want, got) in enumerate(zip(expected, actual)):
        require(want == got, f"{symbol}+{4*i}: expected {want}, found {got}")
    require(len(actual)==len(expected), f"{symbol}: expected {len(expected)} words, found {len(actual)}")
    return {"symbol":symbol, "address":hex(start), "bytes":len(actual)*4,
            "image_sha256":hashlib.sha256(data).hexdigest(), "evidence":"symbol_words_only"}


def observe(data, packets, symbol):
    labels = []
    for p in packets:
        if p["scope"] == "leaf":
            label = "_laser___k_fixed_" + p["function"]
        elif symbol:
            label = symbol
        else:
            label = "_laser_" + p["function"]
        labels.append(label)
    rows = linked_words(data, labels)
    sites = []
    for name, packet in zip(labels, packets):
        start, body = rows[name]
        expected = words(packet)
        hits = [i*4 for i in range(len(body)) if body[i:i+len(expected)] == expected]
        require(hits and (packet["scope"] == "block" or hits == [0]),
                f"missing requested sequence for {packet['function']} at {name}")
        sites.append({"symbol": name, "function": packet["function"], "offsets": hits,
                      "addresses": [hex(start + i) for i in hits], "words": expected})
    return {"sha256": digest(data), "word_matches": sites}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("functions", nargs="+")
    parser.add_argument("--exe", type=Path)
    parser.add_argument("--symbol", help="linked symbol for inline blocks, including platform prefix")
    parser.add_argument("--witness", nargs="+", type=lambda s: int(s, 0),
                        help="prove these input words distinguish one function")
    parser.add_argument("--emit-lean", action="store_true", help="print the proof attempt without running Lean")
    args = parser.parse_args()
    if args.symbol and not args.exe or args.exe and args.emit_lean:
        parser.error("--symbol requires --exe, --emit-lean excludes --exe")
    require(1 <= len(args.functions) <= 32, "request 1 to 32 functions")
    packets = [query(args.source, fn) for fn in args.functions]
    require(len({p["source_blake3"] for p in packets}) == 1, "source changed between queries")
    if args.emit_lean:
        print(script(model_text(), packets, args.witness), end="")
        return
    report = proof(packets, args.witness)
    if args.exe:
        report["linked_observation"] = observe(args.exe.read_bytes(), packets, args.symbol)
    print(json.dumps(report))


if __name__ == "__main__":
    try:
        main()
    except (ValueError, KeyError, OSError, subprocess.SubprocessError) as error:
        sys.exit(f"no evidence: {error}")
