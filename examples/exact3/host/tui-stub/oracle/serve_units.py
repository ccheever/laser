"""Focused K projects for the two serve profiles, independent of TCP."""
import os
from pathlib import Path
import shutil
import sys
import sweep
import unit_samples

UNITS = ("credit", "inert", "lifecycle", "outbound")
SIBLINGS = ("budget_guard", "latest_binary_slot", "active_server", "active_socket", "pending_request", "ws_outbound")


def sources():
    return [Path("serve", name + ".lsrk") for name in UNITS]


def stage(tmp):
    tmp.mkdir(exist_ok=True, parents=True)
    for name in SIBLINGS:
        shutil.copyfile(Path("shared", name + ".lsrk"), tmp / (name + ".lsrk"))


def tests(key):
    vectors = Path("serve/oracle", key + ".lsrk").read_text()
    if key == "outbound":
        vectors += Path("serve/oracle/outbound_row.lsrk").read_text()
    return vectors


def dependencies(key):
    return []


def mutate(key):
    import csv
    assert key in UNITS
    module = sys.modules[__name__]
    if unit_samples.current("serve", module, key):
        return
    root = Path(os.environ["TMPDIR"]) / ("sample-serve-" + key)
    root.mkdir(exist_ok=True, parents=True)
    for name, value in unit_samples.project("serve", module, key).items():
        (root / name).write_text(value)
    out = root / "mutations.tsv"
    rows = sweep.run(root, key + ".lsrk", "main.lsrk", unit_samples.command(key), out)
    assert all(r["result"] == "refused" for r in rows), [r for r in rows if r["result"] != "refused"]
    with Path("serve", key + "-mutations.tsv").open("w") as stream:
        writer = csv.DictWriter(stream, "file line class was became result".split(), delimiter="\t",
                                lineterminator="\n", extrasaction="ignore")
        writer.writeheader()
        writer.writerows(rows)
    unit_samples.record("serve", module, key)


if __name__ == "__main__":
    for key in sys.argv[1:] or UNITS:
        mutate(key)
