"""Descriptive paired counts and timing; no significance or training claim."""

import argparse
import json
from pathlib import Path
import statistics


def percentile(values, fraction):
    values = sorted(values)
    if not values:
        return None
    offset = (len(values) - 1) * fraction
    lower = int(offset)
    upper = min(lower + 1, len(values) - 1)
    return values[lower] + (values[upper] - values[lower]) * (offset - lower)


def tokens(row):
    counts = []
    for turn in row["turns"]:
        usages = turn["parsed"].get("usage", [])
        if usages:
            counts.append(usages[-1])
    return {"output_tokens": sum(item.get("output_tokens", 0) for item in counts),
            "reported_input_tokens": sum(item.get("input_tokens", 0) for item in counts),
            "cache_read_input_tokens": sum(item.get("cache_read_input_tokens", 0) for item in counts),
            "cache_creation_input_tokens": sum(item.get("cache_creation_input_tokens", 0) for item in counts),
            "calls_with_usage": len(counts)}


def summarize(cohort):
    rows = json.loads((cohort / "results.json").read_text())
    arms = []
    pairs = []
    baselines = {"semantics": "baseline", "boundaries": "ordinary", "construction": "whole"}
    for provider in sorted({row["provider"] for row in rows}):
        for study in baselines:
            selected = [row for row in rows if row["provider"] == provider and row["study"] == study]
            baseline = {row["task"]: row for row in selected if row["arm"] == baselines[study]}
            for arm in sorted({row["arm"] for row in selected}):
                group = [row for row in selected if row["arm"] == arm]
                elapsed = [row["elapsed_seconds"] for row in group]
                first_edits = [row["first_accepted_edit_seconds"] for row in group
                               if row["first_accepted_edit_seconds"] is not None]
                usage = [tokens(row) for row in group]
                arms.append({"provider": provider, "study": study, "arm": arm,
                             "n": len(group), "passed": sum(row["passed"] for row in group),
                             "statuses": {status: sum(row["status"] == status for row in group)
                                          for status in sorted({row["status"] for row in group})},
                             "median_seconds": statistics.median(elapsed),
                             "p95_seconds": percentile(elapsed, .95),
                             "total_calls": sum(len(row["turns"]) for row in group),
                             "median_first_accepted_edit_seconds": statistics.median(first_edits) if first_edits else None,
                             "median_prompt_bytes": statistics.median(row["prompt_bytes"] for row in group),
                             "total_output_tokens": sum(item["output_tokens"] for item in usage),
                             "usage": {key: sum(item[key] for item in usage) for key in usage[0]}})
                if arm != baselines[study]:
                    wins = sum(row["passed"] and not baseline[row["task"]]["passed"] for row in group)
                    losses = sum(not row["passed"] and baseline[row["task"]]["passed"] for row in group)
                    pairs.append({"provider": provider, "study": study, "arm": arm,
                                  "baseline": baselines[study], "wins": wins, "losses": losses,
                                  "ties": len(group) - wins - losses,
                                  "paired_median_elapsed_delta_seconds": statistics.median(
                                      row["elapsed_seconds"] - baseline[row["task"]]["elapsed_seconds"] for row in group)})
    summary = {"n": len(rows), "arms": arms, "paired_comparisons": pairs,
               "failed_trials": [{key: row[key] for key in ("provider", "id", "status", "grade")}
                                 for row in rows if not row["passed"]],
               "limits": "Exploratory fixed tasks, one sample per cell; paired task counts, not population estimates."}
    (cohort / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")
    for row in arms:
        print(f"{row['provider']:6} {row['study']:12} {row['arm']:13} {row['passed']}/{row['n']} median={row['median_seconds']:.2f}s calls={row['total_calls']}")
    return summary


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cohort", type=Path)
    summarize(parser.parse_args().cohort)
