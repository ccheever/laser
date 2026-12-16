"""Recompute the inputs to the seed-23 sample before reusing its results."""
import csv
import hashlib
import os
from pathlib import Path
import re
import subprocess
import sys

group = Path(__file__).resolve().parents[1]
core = group.parent
sys.path.insert(0, str(core / "oracle"))
from base.wire_provider import source
from shared import directory, internal


def providers():
    # Match the reduced projection in oracle/sample.sh, including the
    # published bodies and the blank lines terminating individual functions.
    names = "arguments payload registration calls argwire records diagnostics"
    data = core / "vendor/game/data/current"
    paths = [core / "types.lsrk"]
    paths += [data / (name + ".lsrk") for name in "primitives sip text digest".split()]
    paths += [core / path for path in (core / "base/data.join").read_text().splitlines()]
    result = "".join(path.read_text() for path in paths) + source(core, False)
    result += "".join(internal(directory / (name + ".lsrk")) for name in names.split())
    for path, pattern in [("schema/registry.lsrk", r"^fn gc_schema_compare\(.*?\n\n"),
                          ("world/world.lsrk", r"^const GC_WORLD_HEAD:[^\n]*\n"),
                          ("world/world.lsrk", r"^pub fn gc_world_new\(.*?\n\n")]:
        body, = re.findall(pattern, (core / path).read_text(), re.M | re.S)
        result += body
    return (result + (core / "world/access.lsrk").read_text()
            + (core / "world/resources.lsrk").read_text()).encode()


def inputs():
    os.chdir(group)
    files = [Path("join"), *map(Path, Path("join").read_text().splitlines()),
             Path("native_owner.lsrk")]
    files += [p for p in Path("oracle").rglob("*") if p.is_file() and p.suffix != ".tsv"]
    contents = {p: p.read_bytes() for p in files}
    contents[Path("providers.lsrk")] = providers()
    contents[Path("providers")] = subprocess.check_output(
        [sys.executable, "oracle/owner.py"], env={**os.environ, "GROUP": str(group)})
    # The receipt writer runs only after Cargo, outside the mutation
    # replay. Retain the original staging digest separately in the TSV.
    del contents[Path("oracle/evidence.py")]
    h = hashlib.sha256()
    for path, data in sorted(contents.items()):
        h.update(str(path).encode() + b"\0" + hashlib.sha256(data).digest())
    return h.hexdigest()


def verify(pin):
    digest = inputs()
    with Path("oracle/sample-9-inputs.tsv").open() as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    assert sorted(row["file"] for row in rows) == ["command_value.lsrk", "display.lsrk", "fragment.lsrk"]
    if any((row["compiler"], row["replay_sha256"]) != (pin, digest) for row in rows):
        print("Changed compiler or inputs. No recorded mutation sample reused.", file=sys.stderr)
        return
    total = 0
    for row in rows:
        stem = Path(row["file"]).stem.replace("_", "-")
        with Path(f"oracle/sample-{stem}.tsv").open() as f:
            faults = list(csv.DictReader(f, delimiter="\t"))
        assert len(faults) == 12
        assert all(f["file"] == row["file"] and f["result"] == "refused" for f in faults)
        total += len(faults)
    print("Verified recorded seed-23 mutation sample", total, "refused on", pin, digest)


if __name__ == "__main__":
    verify(Path("compiler-pin").read_text().strip())
