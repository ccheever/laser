"""Prove each writer loop on an unlinked quote with no callable entry."""
# @ref LLP 0049.017.011#reusing-a-loop-before-linking
from pathlib import Path
import sys

from stage import entry, payload, proof, section, trail, without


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
    # @ref LLP 0049.017.011#moving-blocks-between-proved-boundaries
    prefix = f"namespace {tag}\nopen _root_.Laser.Portable _root_.Laser.Dispatch\n"
    body = [prefix, local, (trail / "batch/Body.lean").read_text()]
    if tag != "ElmLoop" and experiment in ("wide", "step"):
        positions = section((proof / "FeedEntry.lean").read_text(), "Positions")
        redirect = (trail / "batch/Redirect.lean").read_text()
        body.insert(0, "import MoveCut\nimport ElmLoop")
        body.append(redirect.replace("-- Linked positions.", positions))
    else:
        imports, proof_body = full(experiment)
        body[:0] = ["import "+m for m in imports]
        body.extend(proof_body)
    (root / (tag+".lean")).write_text("\n".join(body)+f"\nend {tag}\n")


def full(experiment):
    contract = section((trail / "elm/Facts.lean").read_text(), "Contract")
    imports = ["Delivery", "Rank", "Relate", "ReadStep", "Fragment"]
    if experiment in ("wide", "step"):
        imports.append("ForwardReads")
    body = ["namespace Trail", "open ArmBlock Laser.Portable", contract, "end Trail"]
    for part in ("FeedSource", "FeedEntry", "FeedRelation", "FeedMachine"):
        text = machine(experiment) if part == "FeedMachine" else (proof / (part+".lean")).read_text()
        _, code = without(text, "AtEntry").split("\nnamespace ", 1)
        body.append("namespace "+code)
    return imports, body


if __name__ == "__main__":
    folder, mode = Path(sys.argv[1]), sys.argv[2]
    modules = ["Fragment"]
    if mode in ("wide", "step"):
        modules += ["ForwardReads", "Route", "FlagsLink", "MatchOps", "Routes", "Move", "MoveCut"]
    checks = ["RouteTests"] if mode in ("wide", "step") else []
    for m in modules + checks:
        file = m+".lean"
        (folder / file).write_bytes((entry / file).read_bytes())
    build(folder, "ElmLoop", "feed", mode)
    build(folder, "FirLoop", "refill", mode)
    if mode == "step":
        build(folder, "OtherLoop", "reordered", mode)
        with (folder / "OtherLoop.lean").open("a") as out:
            out.write((trail / "step/Moved.lean").read_text())
    other = payload((folder / "changed.quote").read_text(), ("dispatch", "portable"))
    test = (trail / "batch/Changed.lean").read_text()
    (folder / "Changed.lean").write_text(
        "import ElmLoop\nnamespace Different\nopen _root_.Laser.Portable _root_.Laser.Dispatch\n"
        + other + test + "\nend Different\n")
    (folder / "order").write_text(" ".join([*modules, "ElmLoop", "FirLoop"])+"\n")
