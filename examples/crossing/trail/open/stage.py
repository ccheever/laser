"""Compile the model independently. Bind only exact inspector exports of that model."""
# @ref LLP 0049.017.011#checking-the-consumer-once
from pathlib import Path
import sys

here = Path(__file__).resolve().parent
entry = here.parents[1] / "entry"
templates = here.parents[3] / "crates/laser-cli/src/prove_asm/entry"
model = {
    name: (templates / (name + ".lean")).read_text()
    for name in ("dispatch", "portable", "joint", "caller")
}
namespaces = dict(dispatch="Laser.Dispatch", portable="", joint="Laser.Portable",
                  caller="Laser.Portable")
shared = """ArmBlock Frame Names Effects Nested ArmEdit Path Trace Wide Delivery
Rank Relate Distance ReadStep Calls Legs Carry""".split()


def section(text, name):
    _, rest = text.split("\nsection "+name+"\n")
    block, _ = rest.split("\nend "+name+"\n")
    return block


def without(text, section):
    start, end = f"\nsection {section}\n", f"\nend {section}\n"
    while start in text:
        before, after = text.split(start, 1)
        _, rest = after.split(end, 1)
        text = before + "\n" + rest
    return text


def core(folder):
    text = ""
    for name, source in model.items():
        text += source
        if namespaces[name]:
            text += "end " + namespaces[name] + "\n"
    (folder / "Image.lean").write_text(text)
    for m in shared:
        name = m + ".lean"
        (folder / name).write_text(without((entry / name).read_text(), "BoundImage"))
    (folder / "order").write_text(" ".join(["Image", *shared])+"\n")


def payload(text, parts=model):
    for name in parts:
        source = model[name]
        if text.count(source) != 1:
            raise ValueError("export differs from model in " + name)
        ns = namespaces[name]
        text = text.replace(source, "namespace "+ns+"\n" if ns else "")
    return text


trail = here.parent
proof = trail / "proof"
charge = trail / "charge"


def surface(folder):
    # Reuse the existing source declarations for both sides. No proof of
    # either machine implementation may occur in the consumer's import tree.
    parts = ["import Binding\n"]
    for src in (trail / "elm/Facts.lean", *(proof / (n+".lean") for n in
            "FeedSource FeedEntry FeedRelation FeedResult FareSource Fare ClientTests".split())):
        text = src.read_text()
        ns = text.split("\nnamespace ", 1)[1].splitlines()[0]
        parts.append(f"namespace {ns}\nopen ArmBlock Laser.Portable\n")
        if src.stem == "FeedResult":
            parts.append("variable [b : Trail.Binding]\n")
        for block in text.split("\nsection Contract\n")[1:]:
            body, _ = block.split("\nend Contract\n", 1)
            parts.append(body+"\n")
        parts.append("end "+ns+"\n")
    (folder / "Public.lean").write_text("".join(parts))


def quote(folder):
    # Keep only the portable definitions, never the inspected schedules.
    text = "import Image\nnamespace Quoted\nopen Laser.Portable\n"
    for name in ("feed", "fare"):
        source = (folder / (name+".quote")).read_text()
        if source.count(model["portable"]) != 1:
            raise ValueError("portable semantics changed")
        start = "def primary : Definition := "
        _, body = source.split(start)
        expr, _ = body.split("\ndef params := primary.params")
        if not expr.startswith("⟨"+str(list(name.encode()))+", "):
            raise ValueError("wrong source")
        text += f"def {name} : Definition := {expr}\n"
    (folder / "Quoted.lean").write_text(text+"end Quoted\n")


def client(folder):
    surface(folder)
    quote(folder)
    for name in ("Binding", "Contract", "Selection", "Application", "Sample"):
        file = name+".lean"
        (folder / file).write_text((here / file).read_text())
    deps = {
        "Receipt": "Contract", "Transfer": "Receipt", "Trail": "Transfer",
        "Transport": "Trail", "Again": "Trail", "BridgeCalls": "Transport Again",
        "Through": "BridgeCalls Selection", "Reject": "BridgeCalls Selection",
    }
    for name, imports in deps.items():
        root = proof if name in ("Receipt", "Transfer", "Trail") else charge
        text = without((root / (name+".lean")).read_text(), "BoundImage")
        _, body = text.split("\nnamespace ", 1)
        ns, rest = body.split("\n", 1)
        variables = "variable [binding : Trail.Binding]"
        if name in ("Transfer", "Trail", "Through", "Reject"):
            variables += " [verified : Trail.Fare.Verified]"
        if name in ("Trail", "BridgeCalls", "Through", "Reject"):
            variables += " [sites : Trail.Sites]"
        if name in ("Through", "Reject"):
            variables += " [selected : Selection]"
        if name == "Trail":
            variables += "\nlocal notation \"placedPair\" => Trail.Sites.pair"
        if name == "BridgeCalls":
            variables += "\nlocal notation \"callSites\" => Trail.Sites.calls"
        # Keep other leaf and placement obligations off independent proofs.
        for theorem, unused in {"feedInvalid": "verified sites", "fareInvalid": "sites",
                                "covers": "binding sites"}.items():
            start = "theorem "+theorem+" "
            rest = rest.replace(start, "omit "+unused+" in\n"+start)
        header = "".join("import "+m+"\n" for m in imports.split())
        (folder / (name+".lean")).write_text(
            f"{header}namespace {ns}\n{variables}\n{rest}")
    (folder / "client").write_text("Binding Public Contract Receipt Transfer Trail Transport "
                                    "Again BridgeCalls Selection Through Reject Quoted Application Sample\n")


def adapter(folder, tag, channel="reg"):
    forward = (charge / "Forward.lean").read_text()
    _, block = forward.split("\nsection Projection\n")
    body, _ = block.split("\nend Projection\n")
    request = (charge / "routes" / (channel+".lean")).read_text()
    selected = next(line for line in request.splitlines() if line.startswith("def selected "))
    source = (here / "Adapter.lean.in").read_text().replace("_root_.Provider.", "_root_."+tag+".")
    assembled = source.replace("-- Insert the checked delivery and arrival from Forward.lean here.",
                               selected+"\n"+body)
    (folder / (tag+"Accept.lean")).write_text(
        f"import Application\nimport Reject\nimport ElmFare\nimport {tag}Feed\n"
        f"namespace {tag}\n"+assembled+f"\nend {tag}\n")


def leaf(folder, tag, name, machine, channel, experiment=None):
    prefix = f"namespace {tag}\nopen _root_.Laser.Portable _root_.Laser.Dispatch\n"
    suffix = f"\nend {tag}\n"
    # Only the four exact compiler templates move to Image.lean.
    data = payload((folder / (tag.lower()+".lean")).read_text())
    lookup = (entry / "Delivery.lean").read_text().split("\nsection BoundImage\n")[1]
    data += "namespace Laser.Portable\n"+lookup.split("\nend BoundImage\n")[0]+"\nend Laser.Portable\n"
    (folder / (tag+"Image.lean")).write_text(
        "import Delivery\nset_option maxRecDepth 16384\nset_option maxHeartbeats 5000000\n"
        +prefix+data+suffix)
    parts = {"Facts": trail / "elm/Facts.lean"}
    # @ref LLP 0049.017.011#moving-data-across-branches
    shared_reader = experiment in ("batch", "early", "reopen")
    if tag == "Elm" and shared_reader:
        parts["Fare"] = trail / "batch/UseReader.lean"
    elif tag == "Elm":
        parts.update({m: proof / (m+".lean") for m in ("FareSource","Fare")})
    # @ref LLP 0049.017.011#reusing-a-loop-before-linking
    installed = experiment in ("batch", "early", "wide", "step", "reopen")
    if installed:
        parts["FeedMachine"] = trail / "batch/Install.lean"
    else:
        for m in ("FeedSource", "FeedEntry", "FeedRelation"):
            parts[m] = proof / (m+".lean")
        parts["FeedMachine"] = machine
    parts.update({m: proof / (m+".lean") for m in ("FeedResult", "Feed")})
    for m, path in parts.items():
        text = path.read_text()
        # @ref LLP 0049.017.011#replacing-the-reader
        # Retain the scalar tail and provider theorem for both readers.
        if m == "Fare" and experiment == "early":
            text = text.replace("Selected", "Early")
        if m == "Fare" and experiment and not shared_reader:
            start, old = text.split("\nsection ScalarEntry\n")
            _, end = old.split("\nend ScalarEntry\n")
            text = start + "\n" + (trail / "vector/Blocks.lean").read_text() + end
        if installed and m == "FeedMachine":
            positions = (proof / "FeedEntry.lean").read_text()
            blocks = [section(positions, s) for s in ("Positions", "AtEntry")]
            text = text.replace("WriterLoop", tag+"Loop").replace(
                "-- Linked positions and entry proof.", "\n".join(blocks))
        if m == "Facts":
            text = text.replace('def writer := linked "feed"', f'def writer := linked "{name}"')
        headers, body = text.split("\nnamespace ", 1)
        imports = ["import "+tag+"Image"]
        if m in ("FareSource", "Fare"):
            # Use the one definition of the portable fare and its interface.
            imports.append("import Public")
            body = without(body, "Contract").replace(
                "Trail.Fare\n", "Trail.Fare\nopen _root_.Trail.Fare\nexport _root_.Trail.Fare (answer)\n", 1)
        for line in headers.splitlines():
            if line.startswith("import "):
                dep = line[7:].strip()
                if installed and dep == "FeedRelation":
                    dep = "FeedMachine"
                imports.append("import "+(tag if dep in parts else "")+dep)
        (folder / (tag+m+".lean")).write_text(
            "\n".join(imports)+"\n"+prefix+"namespace "+body+suffix)
    mods = " ".join(tag+m for m in ["Image", *parts])
    adapter(folder, tag, channel)
    (folder / tag).write_text(mods+" "+tag+"Accept\n")


if __name__ == "__main__":
    root = Path(sys.argv[1])
    if len(sys.argv) == 2:
        core(root)
        client(root)
    elif sys.argv[2] == "Elm":
        if sys.argv[3:] not in ([], ["vector"], ["batch"], ["early"], ["wide"], ["step"], ["reopen"]):
            raise ValueError("unknown reader")
        leaf(root, "Elm", "feed", proof / "FeedMachine.lean", "reg", next(iter(sys.argv[3:]), None))
    elif sys.argv[2] == "Fir":
        route = {"x6": "reg", "x7": "next"}[sys.argv[3]]
        if sys.argv[4:] not in ([], ["vector"], ["batch"], ["early"], ["wide"], ["step"], ["reopen"]):
            raise ValueError("unknown provider")
        mode = next(iter(sys.argv[4:]), None)
        machine = proof / "FeedMachine.lean" if mode in ("batch", "early", "wide", "step", "reopen") else trail / "switch/Cached.lean"
        leaf(root, "Fir", "refill", machine, route, mode)
    else:
        raise ValueError("unknown binding")
