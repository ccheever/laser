#!/usr/bin/env python3
"""Nine-round medians, equal-source geometric means, then equal parity-session weights."""
import collections
import json
from pathlib import Path
import re
import statistics

HERE = Path(__file__).resolve().parent
REC = HERE / "recorded"
SESSIONS = ["native-parity-1", "native-parity-2", "native-heldout-once"]
ARMS = ["libdeflate-zlib", "fdeflate-png", "fdeflate-adler", "zlib", "libdeflate-raw", "libdeflate-fresh", "fdeflate-row8k"]


def main():
    samples, sessions = [], []
    for name in SESSIONS:
        folder = REC / name
        env = json.loads((folder / "environment.json").read_text())
        assert "end_utc" in env
        records = [json.loads(l) for p in sorted(folder.glob("*.jsonl")) for l in p.read_text().splitlines()]
        loads = [float(re.search(r"load averages?:\s*([\d.]+)", r["uptime"])[1]) for r in records]
        sessions.append({**env, "samples": len(records), "load1_min": min(loads), "load1_max": max(loads)})
        samples.extend({**r, "session": name} for r in records)
    groups = collections.defaultdict(list)
    for r in samples: groups[r["session"], r["id"], r["arm"]].append(r)
    perfile, spans = [], []
    for (session, identifier, arm), group in sorted(groups.items()):
        assert len(group) == 9 and sorted(g["round"] for g in group) == list(range(9))
        values = [g["ns_per_call"] for g in group]
        baseline = groups[session, identifier, "libdeflate-zlib"]
        median, denominator = statistics.median(values), statistics.median(g["ns_per_call"] for g in baseline)
        g = group[0]; span = max(values) / min(values); spans.append(span)
        perfile.append({"session": session, "id": identifier, "arm": arm, "split": g["split"],
                        "family": g["family"], "level": g["level"], "median_ns": median,
                        "time_relative_to_libdeflate_zlib": median / denominator,
                        "decoded_GBs": g["bytes"] / median, "round_max_min": span})
    (REC / "timing-per-file.jsonl").write_text("".join(json.dumps(r) + "\n" for r in perfile))
    grouped = collections.defaultdict(list)
    for r in perfile: grouped[r["split"], r["family"], str(r["level"]), r["arm"]].append(r)
    cells = {}
    for (split, family, level, arm), rows in sorted(grouped.items()):
        key = (split, family, level)
        cell = cells.setdefault(key, {"split": split, "family": family, "level": level, "arms": {}})
        # Parity's two runs have the same files, so pooling these ratios gives equal file/session weight.
        cell["arms"][arm] = {
            "relative_time": statistics.geometric_mean(r["time_relative_to_libdeflate_zlib"] for r in rows),
            "median_ns_geomean": statistics.geometric_mean(r["median_ns"] for r in rows),
            "decoded_GBs": statistics.geometric_mean(r["decoded_GBs"] for r in rows),
            "sources": len({r["id"] for r in rows}), "sessions": len({r["session"] for r in rows})}
    (REC / "timing-cells.jsonl").write_text("".join(json.dumps(r) + "\n" for r in cells.values()))
    changes = []
    for cell in cells.values():
        if cell["split"] != "parity": continue
        for arm in ARMS:
            ratios = []
            for session in SESSIONS[:2]:
                rr = [r for r in perfile if r["session"] == session and r["family"] == cell["family"]
                      and str(r["level"]) == cell["level"] and r["arm"] == arm]
                ratios.append(statistics.geometric_mean(r["time_relative_to_libdeflate_zlib"] for r in rr))
            changes.append(max(ratios) / min(ratios))
    summary = {"sessions": sessions, "samples": len(samples), "source_arm_session_groups": len(groups),
               "output_checked_preflight_calls": len(groups), "rounds_per_group": 9,
               "median_round_max_min": statistics.median(spans), "max_round_max_min": max(spans),
               "max_parity_cell_between_session_change": max(changes),
               "interpretation": "unofficial shared-machine timings; no candidate prototype was measured"}
    (REC / "timing-summary.json").write_text(json.dumps(summary, indent=2) + "\n")
    lines = ["| Set / family / level | libdeflate zlib GB/s | fdeflate PNG | fdeflate Adler | zlib | raw / zlib | fresh / reused | row8k |",
             "|---|---:|---:|---:|---:|---:|---:|---:|"]
    for c in cells.values():
        a = c["arms"]
        label = "/".join([c["split"], c["family"], c["level"]])
        values = [f'{a["libdeflate-zlib"]["decoded_GBs"]:.3f}'] + [f'{a[n]["relative_time"]:.3f}×' for n in ARMS[1:]]
        lines.append("| " + label + " | " + " | ".join(values) + " |")
    (REC / "timing-table.md").write_text("\n".join(lines) + "\n")
    print("\n".join(lines))
    print(json.dumps({k: v for k, v in summary.items() if k != "sessions"}, indent=2))


if __name__ == "__main__":
    main()
