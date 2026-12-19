"""Prove each writer loop on an unlinked quote with no callable entry."""
# @ref LLP 0049.017.011#reusing-a-loop-before-linking
from pathlib import Path
import sys

from stage import entry, payload, proof, trail, without


def machine(experiment):
    start, old = (proof / "FeedMachine.lean").read_text().split("\nsection SingleWriter\n")
    _, end = old.split("\nend SingleWriter\n")
    loop = (trail / "batch/Pairs.lean").read_text()
    if experiment in ("wide", "step"):
        common, old = loop.split("\nsection Paired\n")
        _, runner = old.split("\nend Paired\n")
        loop = common + "\n" + (trail / "wide/Four.lean").read_text() + runner
    return start + "\n" + loop + end


def build(root, tag, name, experiment):
    quote = (root / (name+".quote")).read_text()
    local = payload(quote, ("dispatch", "portable"))
    _, contract = (trail / "elm/Facts.lean").read_text().split("\nsection Contract\n")
    contract, _ = contract.split("\nend Contract\n")
    imports = ["Delivery", "Rank", "Relate", "ReadStep", "Fragment"]
    if experiment in ("wide", "step"):
        imports.append("ForwardReads")
    prefix = f"namespace {tag}\nopen _root_.Laser.Portable _root_.Laser.Dispatch\n"
    body = [*(f"import {m}" for m in imports), prefix, local,
            (trail / "batch/Body.lean").read_text(), "namespace Trail",
            "open ArmBlock Laser.Portable", contract, "end Trail"]
    for part in ("FeedSource", "FeedEntry", "FeedRelation", "FeedMachine"):
        text = machine(experiment) if part == "FeedMachine" else (proof / (part+".lean")).read_text()
        _, code = without(text, "AtEntry").split("\nnamespace ", 1)
        body.append("namespace "+code)
    (root / (tag+".lean")).write_text("\n".join(body)+f"\nend {tag}\n")


if __name__ == "__main__":
    folder, mode = Path(sys.argv[1]), sys.argv[2]
    modules = ["Fragment"]
    if mode in ("wide", "step"):
        modules.append("ForwardReads")
    for m in modules:
        file = m+".lean"
        (folder / file).write_bytes((entry / file).read_bytes())
    build(folder, "ElmLoop", "feed", mode)
    build(folder, "FirLoop", "refill", mode)
    other = payload((folder / "changed.quote").read_text(), ("dispatch", "portable"))
    test = (trail / "batch/Changed.lean").read_text()
    (folder / "Changed.lean").write_text(
        "import ElmLoop\nnamespace Different\nopen _root_.Laser.Portable _root_.Laser.Dispatch\n"
        + other + test + "\nend Different\n")
    (folder / "order").write_text(" ".join([*modules, "ElmLoop", "FirLoop"])+"\n")
