"""Reproduce the independent seed-1 mutation sweep over each K source."""
import csv
import subprocess
from collections import Counter
from pathlib import Path

from check import work

files = Path("SOURCES").read_text().splitlines() + ["owner.lsrk"]


def faults(path):
    with path.open() as f:
        yield from csv.DictReader(f, delimiter="\t")


def summarize(directory):
    def key(row):
        return tuple(row[name] for name in ("file", "line", "was", "became"))

    explanations = list(faults(Path("mutation-survivors.tsv")))
    assert all(row["reason"].strip() for row in explanations)
    accepted = Counter()
    rows = []
    for file in files:
        data = list(faults(directory / Path(file).with_suffix(".tsv")))
        assert data and all(row["file"] == "tracks/" + file for row in data)
        assert all(row["result"] in ("refused", "SURVIVED") for row in data)
        for row in data:
            if row["result"] == "SURVIVED":
                accepted[key(row)] += 1
            del row["seconds"]
            rows.append(row)
    expected = Counter(key(row) for row in explanations if row["origin"] == "kmutate")
    # The reviewer also seeded an equivalent power-of-two rescaling.
    # Keep its replay and explanation separate from the kmutate counts.
    from check import source
    from fault import replay
    independent, = [row for row in explanations if row["origin"] == "independent"]
    assert len(explanations) == sum(expected.values()) + 1
    path, line, old, new = key(independent)
    original = (Path("..") / path).read_text().splitlines()[int(line)-1]
    assert old in original
    text = source()
    assert text.count(original) == 1
    replay(text.replace(original, original.replace(old,new)),
           Path("oracle/vectors.tsv").read_text().splitlines(), ["expand"])
    print("Independent scale mutation preserved the expansion vectors.")
    assert expected == accepted, (accepted - expected, expected - accepted)
    print(len(rows), "seeded,", len(rows) - sum(accepted.values()), "refused,",
          sum(accepted.values()), "equivalent")
    with (directory / "kmutate.tsv").open("w") as out:
        writer = csv.DictWriter(out, delimiter="\t", fieldnames=list(rows[0]), lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)


if __name__ == "__main__":
    for file in files:
        stem = Path(file).stem
        command = f"cd tracks && python3 oracle/fault.py {stem}"
        output = work / (stem + ".tsv")
        result = subprocess.run(["kmutate", file, "--root", "..", "--seed", "1",
                                 "--max", "40", "--run", command, "--out", output])
        if result.returncode not in (0, 1) or not output.exists():
            raise SystemExit(f"Mutation run failed for {file}")
    summarize(work)
    assert (work / "kmutate.tsv").read_bytes() == Path("oracle/kmutate.tsv").read_bytes()
