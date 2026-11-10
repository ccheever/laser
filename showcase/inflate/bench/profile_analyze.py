#!/usr/bin/env python3
"""Summarize sampled PC attribution without rerunning or modifying a recording."""
import collections
import json
from pathlib import Path
import statistics

HERE = Path(__file__).resolve().parent
REC = HERE / "recorded"
ORDER = ["table_header", "decode_loop", "match_copy", "bit_reader", "adler", "stored_copy", "framing", "harness_other"]


def main():
    rows = [json.loads(l) for l in (REC / "profiles.jsonl").read_text().splitlines()]
    manifest = [json.loads(l) for l in (HERE / "corpus.jsonl").read_text().splitlines()]
    assert {r["id"] for r in rows} == {r["id"] for r in manifest} and len(rows) == len(manifest)
    groups = collections.defaultdict(list)
    for r in rows: groups[r["split"], r["family"], str(r["level"])].append(r)
    cells = []
    lines = ["| Set / family / level | Table+header | Decode | Match copy | Bit reader | Adler | Stored copy | Other |",
             "|---|---:|---:|---:|---:|---:|---:|---:|"]
    for (split, family, level), rr in sorted(groups.items()):
        shares = {c: statistics.mean(r["categories"].get(c, 0) / r["sample_weight_ns"] for r in rr) for c in ORDER}
        cell = {"split": split, "family": family, "level": level, "sources": len(rr), "shares": shares,
                "sample_weight_ns": sum(r["sample_weight_ns"] for r in rr)}
        cells.append(cell)
        values = [shares[c] for c in ORDER[:6]] + [shares["framing"] + shares["harness_other"]]
        lines.append("| " + "/".join([split, family, level]) + " | " + " | ".join(f"{v*100:.1f}%" for v in values) + " |")
    (REC / "profile-cells.jsonl").write_text("".join(json.dumps(c) + "\n" for c in cells))
    (REC / "profile-table.md").write_text("\n".join(lines) + "\n")
    print("\n".join(lines))
    words = [json.loads(l) for l in (REC / "isa-words.jsonl").read_text().splitlines()]
    counts = collections.defaultdict(collections.Counter)
    for r in words:
        if r["model_form"] != "UNSUPPORTED": counts[r["model_form"]][r["function"]] += 1
    inventory = ["# Pinned-model supported forms observed in the libdeflate image", "",
                 "[observed] Every machine word was passed to Lean `Validator.Arm64.decode`.",
                 "Counts are static instruction sites, not dynamic executions. Unsupported forms are in PROFILE.md.", "",
                 "| Model form | Inflate | Table | Adler | Zlib wrapper |", "|---|---:|---:|---:|---:|"]
    for form, counter in sorted(counts.items()):
        inventory.append("| `" + form + "` | " + " | ".join(str(counter[c]) for c in ["inflate", "table", "adler", "zlib"]) + " |")
    (REC / "isa-forms.md").write_text("\n".join(inventory) + "\n")


if __name__ == "__main__":
    main()
