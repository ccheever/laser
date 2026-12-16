"""Reproduce the Exact3 seam tables from a Git tree and the reviewed shape keys."""

import argparse
import csv
import io
import subprocess
import sys
from collections import Counter, defaultdict
from dataclasses import dataclass
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
PREFIX = "examples/exact3/"
PIN = "03cc74283750b2001a8b4a514b5df1dc0ce1eae3"
KINDS = ("payload", "callback", "storage", "object", "map", "operation")
STATES = ("open", "published", "adopted")
# Each shape has one primary request. Zero means no specific compiler limit identified.
REQUEST = {
    "arena": 5, "view": 10, "variant": 14, "argument": 15,
    "trait": 16, "generic": 16, "call": 17, "host": 17,
    "owner": 25, "table": 25, "panic": 38, "weak": 65, "slot": 72,
    "word-view": 83, "value": 0, "index": 0, "macro": 0, "reexport": 0,
}
NAMES = {
    5: "Arena at the host boundary", 10: "Borrowed field", 14: "Sum payload",
    15: "Caller-supplied operation", 16: "Trait or generic type",
    17: "Host call", 25: "Persistent owner boundary", 38: "Panic",
    65: "Weak handle", 72: "Stored callable", 83: "Word arena view",
    0: "No specific request",
}
START = "<!-- seam tables -->"
END = "<!-- end seam tables -->"


@dataclass(frozen=True)
class Seam:
    crate: str
    kind: str
    name: str
    paths: frozenset[str]
    reported: int
    shape: str

    @property
    def request(self):
        return REQUEST[self.shape]


def git(*args, **options):
    return subprocess.check_output(["git", *args], cwd=ROOT, **options)


def ledgers(revision):
    """Read only committed blobs. The working tree may be newer or incomplete."""
    rev = revision
    names = git("ls-tree", "-r", "--name-only", rev, "--", PREFIX).decode().splitlines()
    paths = [p for p in names if p.endswith(("/SEAMS.tsv", "/coverage.csv"))]
    query = "".join(f"{rev}:{p}\n" for p in paths).encode()
    blobs = io.BytesIO(git("cat-file", "--batch", input=query))
    for path in paths:
        _, kind, length = blobs.readline().split()
        data = blobs.read(int(length))
        if kind != b"blob" or blobs.read(1) != b"\n":
            raise ValueError(path)
        yield path[len(PREFIX):], io.StringIO(data.decode("utf-8-sig"))


def shapes():
    result = {}
    with (HERE / "seam-shapes.tsv").open(encoding="utf-8") as file:
        rows = csv.reader(file, delimiter="\t", quoting=csv.QUOTE_NONE)
        if next(rows) != ["crate", "kind", "seam", "shape"]:
            raise ValueError("Unexpected shape header")
        for crate, kind, name, shape in rows:
            key = crate, kind, name
            if key in result or shape not in REQUEST:
                raise ValueError((key, shape))
            result[key] = shape
    return result


def census(revision):
    labels = shapes()
    coverage = defaultdict(set)
    states = Counter()
    crates = set()
    opened = []
    for path, file in ledgers(revision):
        if path.endswith("/coverage.csv"):
            for row in csv.DictReader(file):
                key = row["rust_path"]
                if row["kind"] == "api" and not row["rust_lines"]:
                    continue
                coverage[key].add((int(row["rust_lines"]), row["kind"], row["status"]))
            continue
        crate = path.rsplit("/", 1)[0]
        crates.add(crate)
        rows = csv.reader(file, delimiter="\t", quoting=csv.QUOTE_NONE)
        if next(rows) != ["seam", "kind", "rows waiting", "lines waiting", "state"]:
            raise ValueError(path)
        for name, kind, waiting, lines, state in rows:
            if kind not in KINDS or state not in STATES:
                raise ValueError((path, name, kind, state))
            states[kind, state] += 1
            if state == "open":
                paths = frozenset(s.strip() for s in waiting.split(","))
                shape = labels.pop((crate, kind, name))
                opened.append(Seam(crate, kind, name, paths, int(lines), shape))
    if labels:
        raise ValueError(f"Unused classifications: {sorted(labels)[:3]}")

    # The provider names only the consumer. Take the row from the consumer's
    # matching seam, never from a search for a file with the same line count.
    by_key = {(s.crate, s.kind, s.name): s for s in opened}
    resolved = []
    for s in opened:
        if (s.crate, s.name, s.paths) == ("plan", "CollectionPlan for contract/lower", {"contract/lower"}):
            peer = by_key["contract/lower", "payload", "CollectionPlan"]
            if s.reported != peer.reported:
                raise ValueError("CollectionPlan line counts disagree")
            s = Seam(s.crate, s.kind, s.name, peer.paths, s.reported, s.shape)
        resolved.append(s)
    rows = {}
    for path in set().union(*(s.paths for s in resolved)):
        if len(coverage[path]) != 1:
            raise ValueError(f"Missing or conflicting coverage for {path}: {coverage[path]}")
        rows[path], = coverage[path]
    return crates, states, resolved, rows


def paths_of(seams):
    return {p for s in seams for p in s.paths}


def counts(seams, rows):
    paths = paths_of(seams)
    src = [p for p in paths if rows[p][1] == "src"]
    partial = sum(rows[p][0] for p in src if rows[p][2] == "partial")
    return (len(seams), len(src), sum(rows[p][0] for p in src), partial,
            len(paths), sum(rows[p][0] for p in paths))


def table(header, records):
    print("| " + " | ".join(header) + " |")
    print("|" + "|".join("---:" if h in ("Open", "Adopted", "Published", "Total", "Source rows",
                                           "Source lines", "Partial lines", "All rows", "All lines", "Rank") else "---"
                             for h in header) + "|")
    for record in records:
        print("| " + " | ".join(f"{v:,}" if isinstance(v, int) else v for v in record) + " |")
    print()


def render(revision, crates, states, opened, rows):
    print(START)
    print(f"**{sum(states.values()):,} seams in {len(crates)} crates** at `{revision}`.\n")
    header = ["Open", "Source rows", "Source lines", "Partial lines", "All rows", "All lines"]
    totals = []
    for kind in (*KINDS, "All"):
        group = [s for s in opened if kind in (s.kind, "All")]
        numbers = [sum(v for (k, st), v in states.items() if st == state and kind in (k, "All"))
                   for state in STATES]
        totals.append([kind, *numbers, sum(numbers), *counts(group, rows)[1:]])
    table(["Kind", "Open", "Published", "Adopted", "Total", *header[1:]], totals)
    mismatches = sum(s.reported != sum(rows[p][0] for p in s.paths) for s in opened)
    print(f"For {mismatches} open seams the reported line total differs from the sum of the")
    print("coverage rows. The tables use coverage throughout.\n")
    groups = defaultdict(list)
    pairs = defaultdict(list)
    for s in opened:
        groups[s.request].append(s)
        pairs[s.kind, s.request].append(s)
    print("### Requests by waiting source lines\n")
    order = sorted(groups, key=lambda i: (-counts(groups[i], rows)[2], i))
    records = [[rank, f"**{i:02}** {NAMES[i]}", *counts(groups[i], rows)]
               for rank, i in enumerate((i for i in order if i), 1)]
    records.append(["–", NAMES[0], *counts(groups[0], rows)])
    records.append(["–", "Union across requests", *counts([s for s in opened if s.request], rows)])
    table(["Rank", "Request", *header], records)
    print("### Where each kind appears\n")
    records = []
    for kind in KINDS:
        for i in sorted((i for k, i in pairs if k == kind), key=lambda i: i or 100):
            selected = pairs[kind, i]
            tags = ", ".join(sorted({s.shape for s in selected}))
            records.append([kind, f"{i:02}" if i else "–", tags, *counts(selected, rows)])
    table(["Kind", "Request", "Shape", *header], records)
    print("### Three most frequent shapes in each of two kinds\n")
    records = []
    for kind in ("callback", "object"):
        freq = Counter(s.shape for s in opened if s.kind == kind)
        for tag in sorted(freq, key=lambda t: (-freq[t], t))[:3]:
            selected = [s for s in opened if s.kind == kind and s.shape == tag]
            crates = ", ".join(f"`{c}`" for c in sorted({s.crate for s in selected}))
            records.append([kind, tag, f"{REQUEST[tag]:02}", len(selected), crates])
    table(["Kind", "Shape", "Request", "Open", "Crates"], records)
    print(END)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--revision", default=PIN, help="Git revision matching the reviewed shape keys")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--check", action="store_true", help="compare generated tables to the request list")
    mode.add_argument("--rows", action="store_true", help="print the individual open seam to row joins")
    args = parser.parse_args()
    rev = git("rev-parse", "--verify", "--end-of-options", args.revision + "^{commit}").decode().strip()
    data = census(rev)
    if args.rows:
        _, _, opened, rows = data
        writer = csv.writer(sys.stdout, delimiter="\t", lineterminator="\n")
        writer.writerow(["crate", "kind", "seam", "shape", "request", "rust_path", "kind of row", "rust_lines", "status"])
        for s in opened:
            for path in sorted(s.paths):
                n, kind, status = rows[path]
                writer.writerow([s.crate, s.kind, s.name, s.shape, f"{s.request:02}" if s.request else "-",
                                 path, kind, n, status])
    elif args.check:
        from contextlib import redirect_stdout
        captured = io.StringIO()
        with redirect_stdout(captured):
            render(rev, *data)
        doc = (HERE / "COMPILER-REQUESTS.md").read_text(encoding="utf-8")
        if doc.count(START) != 1 or doc.count(END) != 1 or captured.getvalue() not in doc:
            sys.exit("Seam tables do not match")
        print("Seam tables match")
    else:
        render(rev, *data)


if __name__ == "__main__":
    main()
