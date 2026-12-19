"""Prove loops before binding them to the final image."""
# @ref LLP 0049.017.011#reusing-a-loop-before-linking
from pathlib import Path
import sys

from stage import entry, payload, proof, section, trail, without


def machine(experiment):
    start, old = (proof / "FeedMachine.lean").read_text().split("\nsection SingleWriter\n")
    _, end = old.split("\nend SingleWriter\n")
    loop = (trail / "batch/Pairs.lean").read_text()
    # @ref LLP 0049.017.011#restoring-room-after-a-pop
    if experiment == "reopen":
        shared, _ = loop.split("\ndef batch :=", 1)
        start = (trail / "reopen/Scalar.lean").read_text().rstrip() + "\n"
        loop = shared + "\n" + (trail / "reopen/Window.lean").read_text()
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
    if tag != "ElmLoop":
        positions = section((proof / "FeedEntry.lean").read_text(), "Positions")
        redirect = (trail / "batch/Redirect.lean").read_text()
        # @ref LLP 0049.017.011#moving-data-across-branches
        library = "MoveCut"
        if experiment in ("batch", "reopen"):
            library = "BlockReport"
            moves = (trail / experiment / "Reschedule.lean").read_text()
            redirect = redirect.replace(section(redirect, "ByBranches"), moves)
        body.insert(0, f"import {library}\nimport ElmLoop")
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


# @ref LLP 0049.017.011#moving-data-across-branches
def reader(root):
    quote = payload((root / "fare.quote").read_text(), ("dispatch", "portable"))
    blocks = (trail / "vector/Blocks.lean").read_text()
    # The reader is primary in this standalone quote, a companion at the link.
    cost = (proof / "FareSource.lean").read_text().replace("other0", "primary")
    first, _ = (proof / "Fare.lean").read_text().split("\nsection ScalarEntry\n")
    body = ["import Public", "import Rank", "import Delivery", "namespace FareLoop",
            "open _root_.Laser.Portable _root_.Laser.Dispatch", quote,
            (trail / "batch/Reader.lean").read_text()]
    for part in (cost, first + "\n" + blocks + "\n#print axioms machine\nend Trail.Fare"):
        _, region = without(part, "Contract").split("\nnamespace Trail.Fare\n", 1)
        body += ["namespace Trail.Fare", "open _root_.Trail.Fare", region]
    (root / "FareLoop.lean").write_text("\n".join(body)+"\nend FareLoop\n")


def selection(root, tag, name):
    quote = payload((root / (name+".quote")).read_text(), ("dispatch", "portable"))
    body = ["import BlockReport", "import FareLoop", "namespace "+tag,
            "open _root_.Laser.Portable _root_.Laser.Dispatch", quote,
            (trail / "batch/Reader.lean").read_text(),
            (trail / "batch/ReaderSchedule.lean").read_text(), "end "+tag]
    (root / (tag+".lean")).write_text("\n".join(body)+"\n")


if __name__ == "__main__":
    folder, mode = Path(sys.argv[1]), sys.argv[2]
    if mode == "early":
        selection(folder, "Early", "early")
        sys.exit(0)
    modules = ["Fragment"]
    if mode == "reopen":
        modules = []
    elif mode == "batch":
        modules += ["Route", "Region", "BlockTree", "CompareBlocks", "BlockReport"]
    else:
        modules += ["ForwardReads", "Route", "FlagsLink", "MatchOps", "Routes", "Move", "MoveCut"]
    checks = ["RouteTests"] if mode in ("wide", "step") else []
    for m in modules + checks:
        file = m+".lean"
        (folder / file).write_bytes((entry / file).read_bytes())
    if mode == "batch":
        reader(folder)
        selection(folder, "Selected", "fare")
        modules.extend(["FareLoop", "Selected"])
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
