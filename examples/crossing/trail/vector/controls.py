"""Demand changed K providers on the unchanged image. Only Lean runs the variants."""
# @ref LLP 0049.017.011#replacing-the-reader
import json
from pathlib import Path
import subprocess
import sys


def query(body, target, image=False):
    args = [kit / "laser", "query", "entry", root / "input/trial.lsrk", "--compose", "settle",
            "--providers", "feed,fare,refill", "--symbol-prefix", "elm_", "--json"]
    providers = [body if name == target else path for name, path in originals.items()]
    for src in (*providers, site / "reg.lsrm",
                site / "revisit.lsrm", site / "settle.lsrm"):
        args.extend(["--body", src])
    if image:
        args.extend(["--require-linked-entries", site / "joint"])
    return subprocess.run(args, capture_output=True, text=True)


def words(data, target):
    item, = [p for p in json.loads(data)["procedures"] if p["symbol"] == target]
    return item["words"]


# @ref LLP 0049.017.011#replacing-the-writer
early = sys.argv[1] == "early"
mode = "batch" if early else sys.argv[1]
batch = mode in ('batch', 'wide', 'step', 'reopen')
kit, root, writer = map(Path, sys.argv[2:])
site = Path.cwd()
trail = Path(__file__).resolve().parent.parent
originals = {
    "_elm_feed": trail / (mode+"/feed.lsrm" if batch else "elm/feed.lsrm"),
    "_elm_fare": trail / ("batch/early.lsrm" if early else "vector/fare.lsrm"),
    "_elm_refill": writer,
}
print("import ArmBlock\nnamespace Difference")
readers = [
    ("short", "cmp w2,#4", "cmp w2,#3"),
    ("long", "cmp w2,#16", "cmp w2,#15"),
    ("wrongByte", "movn w5,#255", "movn w5,#254"),
    ("omitted", "add w5,w5,cursor", "add w5,w5,#0"),
]
variants = [
    ("skipped", "_elm_feed", "str w7,[x9],#0", "add x9,x9,#0"),
    ("skippedAgain", "_elm_refill", "str w7,[x9],#0", "add x9,x9,#0"),
] if batch else [(name, "_elm_fare", old, new) for name, old, new in readers]
# @ref LLP 0049.017.011#carrying-state-through-blocks
# @ref LLP 0049.017.011#restoring-room-after-a-pop
if mode == "reopen":
    for target, suffix in (("_elm_feed",""),("_elm_refill","Again")):
        text = originals[target].read_text()
        if "\n\tclamp:" not in text:
            variants.append(("stuck"+suffix, target, "add w11,w11,w6", "add w11,w11,#0"))
            continue
        # @ref LLP 0049.017.011#carrying-the-cache-through-every-edge
        # Use the same scenarios when all three edges share one update.
        add = "add w11,w11,#2"
        if "\n\tbump:" in text:
            variants.extend([
                ("stuck"+suffix, target, add, "add w11,w11,#0"),
                ("excess"+suffix, target, add, "add w11,w11,#3"),
            ])
        else:
            for label, kind, amount in (("remove","stuck",0), ("pop","lostPop",0),
                                        ("pair","lostPair",0), ("pop","excess",3)):
                start = text.index("\n\t"+label+":")
                end = text.index(add, start) + len(add)
                block = text[start:end]
                variants.append((kind+suffix, target, block,
                                 block.replace(add, f"add w11,w11,#{amount}")))
        variants.append(("uncapped"+suffix, target, "csel w11,w11,w1,lo", "mov w11,w11"))
if early:
    variants += [(name, "_elm_fare", old, new) for name, old, new in readers]
if mode in ("wide", "step"):
    variants = [
        (name, target, old.replace("w7", "first"), new)
        for name, target, old, new in variants
    ] + [
        ("stale", "_elm_feed", "mov top,fourth", "mov top,third"),
        ("staleAgain", "_elm_refill", "mov top,fourth", "mov top,third"),
        ("unchecked", "_elm_feed", "cmp top,third", "cmp top,first"),
        ("uncheckedAgain", "_elm_refill", "cmp top,third", "cmp top,first"),
    ]
# @ref LLP 0049.017.011#forwarding-facts-through-edits
if mode == "step":
    for target, suffix in (("_elm_feed", ""), ("_elm_refill", "Again")):
        variants += [
            ("wrongTop"+suffix, target, "mov top,first", "mov top,second"),
            ("lost"+suffix, target, "stp first,second,[x9]\n\t\tadd x9,x9,#4",
             "str first,[x9],#0\n\t\tadd x9,x9,#4"),
        ]
for name, target, old, new in variants:
    text = originals[target].read_text()
    original = words((site / "linked.json").read_text(), target)
    if text.count(old) != 1:
        raise ValueError(old)
    path = site / (name + ".lsrm")
    path.write_text(text.replace(old, new))
    report = query(path, target)
    report.check_returncode()
    changed = words(report.stdout, target)
    if len(original) != len(changed):
        raise ValueError("changed declaration length")
    pos, = [i for i, (x, y) in enumerate(zip(original, changed)) if x != y]
    result = query(path, target, True)
    error = f"query entry: linked {target} differs at word {pos}"
    if result.returncode == 0 or result.stdout or result.stderr.strip() != error:
        raise ValueError((name, result.returncode, result.stderr))
    print(f"-- {name} {error}")
    print(f"def {name} : ArmBlock.Words := {changed}")
# @ref LLP 0049.017.011#carrying-the-cache-through-every-edge
if mode == "reopen":
    for target, suffix in (("_elm_feed",""),("_elm_refill","Again")):
        if "\n\tbump:" in originals[target].read_text():
            for name in ("lostPop","lostPair"):
                print(f"def {name}{suffix} := stuck{suffix}")
# @ref LLP 0049.017.011#reusing-a-loop-before-linking
if batch:
    # Have K recompute both forward branches to the rejection path.
    text = writer.read_text()
    store = "str x6,[x5]"
    if text.count(store) != 2:
        raise ValueError("expected two publications")
    path = site / "wrongDelivery.lsrm"
    path.write_text(text.replace(store, store+"\n\t\tmov w6,#0", 1))
    report = query(path, "_elm_refill")
    report.check_returncode()
    altered = words(report.stdout, "_elm_refill")
    print(f"def wrongDelivery : ArmBlock.Words := {altered}")
    for symbol, label in (("_elm_feed", "Feed"), ("_elm_refill", "Refill")):
        changes = [name for name, target, _, _ in variants if target == symbol]
        if not changes:
            raise ValueError("missing change for " + symbol)
        print(f"def changed{label} : List ArmBlock.Words := [{', '.join(changes)}]")
print("end Difference")
