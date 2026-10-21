"""Descriptive paired counts and timing; no significance or training claim."""

import argparse
import json
import math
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
    fields = {"output_tokens": "output_tokens", "reported_input_tokens": "input_tokens",
              "cache_read_input_tokens": "cache_read_input_tokens",
              "cache_creation_input_tokens": "cache_creation_input_tokens"}
    counts, missing, invalid = [], 0, 0
    for turn in row["turns"]:
        parsed = turn.get("parsed", {})
        usages = parsed.get("usage", []) if isinstance(parsed, dict) else None
        if not isinstance(usages, list) or any(
                not isinstance(item, dict) or any(field in item and (type(item[field]) is not int or item[field] < 0)
                                                 for field in fields.values()) for item in usages):
            invalid += 1
        elif usages:
            counts.append(usages[-1])
        else:
            missing += 1
    result = {name: (sum(item[field] for item in counts)
                     if counts and not missing and not invalid and all(field in item for item in counts) else None)
              for name, field in fields.items()}
    return dict(result, calls_with_usage=len(counts), calls_without_usage=missing,
                calls_with_invalid_usage=invalid)


def aggregate_usage(usage):
    return {key: (sum(item[key] for item in usage) if all(item[key] is not None for item in usage) else None)
            for key in usage[0]}


def measured(value):
    return type(value) in (int, float) and math.isfinite(value) and value >= 0


def median(values):
    return statistics.median(values) if values else None


def summarize(cohort):
    rows = json.loads((cohort / "results.json").read_text())
    run_path = cohort / "run.json"
    run = json.loads(run_path.read_text()) if run_path.exists() else {}
    cohort_errors = run.get("harness_errors", [])
    if any(error.get("stage") == "post_run_verify" for error in cohort_errors):
        evidence_status = "invalid_cohort_integrity"
    elif cohort_errors:
        evidence_status = "cohort_harness_error"
    elif any(row["status"] == "harness_error" for row in rows):
        evidence_status = "retained_harness_failures"
    else:
        evidence_status = "descriptive_only"
    arms = []
    pairs = []
    baselines = {"semantics": "baseline", "boundaries": "ordinary", "construction": "whole"}
    for provider in sorted({row["provider"] for row in rows}):
        for study in baselines:
            selected = [row for row in rows if row["provider"] == provider and row["study"] == study]
            baseline = {row["task"]: row for row in selected if row["arm"] == baselines[study]}
            for arm in sorted({row["arm"] for row in selected}):
                group = [row for row in selected if row["arm"] == arm]
                elapsed = [row["elapsed_seconds"] for row in group if measured(row.get("elapsed_seconds"))]
                first_edits = [row["first_accepted_edit_seconds"] for row in group
                               if measured(row.get("first_accepted_edit_seconds"))]
                prompt_bytes = [row["prompt_bytes"] for row in group if measured(row.get("prompt_bytes"))]
                usage = [tokens(row) for row in group]
                combined_usage = aggregate_usage(usage)
                arms.append({"provider": provider, "study": study, "arm": arm,
                             "n": len(group), "passed": sum(row["passed"] for row in group),
                             "statuses": {status: sum(row["status"] == status for row in group)
                                          for status in sorted({row["status"] for row in group})},
                             "timed_trials": len(elapsed), "missing_timing_trials": len(group) - len(elapsed),
                             "median_seconds": median(elapsed),
                             "p95_seconds": percentile(elapsed, .95),
                             "total_calls": sum(len(row["turns"]) for row in group),
                             "timed_first_accepted_edits": len(first_edits),
                             "median_first_accepted_edit_seconds": median(first_edits),
                             "trials_with_prompt_bytes": len(prompt_bytes),
                             "median_prompt_bytes": median(prompt_bytes),
                             "total_output_tokens": combined_usage["output_tokens"], "usage": combined_usage})
                if arm != baselines[study]:
                    paired = [(row, baseline[row["task"]]) for row in group if row["task"] in baseline]
                    wins = sum(row["passed"] and not base["passed"] for row, base in paired)
                    losses = sum(not row["passed"] and base["passed"] for row, base in paired)
                    deltas = [row["elapsed_seconds"] - base["elapsed_seconds"] for row, base in paired
                              if measured(row.get("elapsed_seconds")) and measured(base.get("elapsed_seconds"))]
                    pairs.append({"provider": provider, "study": study, "arm": arm,
                                  "baseline": baselines[study], "wins": wins, "losses": losses,
                                  "n": len(paired), "unpaired_trials": len(group) - len(paired),
                                  "ties": len(paired) - wins - losses, "timed_pairs": len(deltas),
                                  "missing_timing_pairs": len(paired) - len(deltas),
                                  "paired_median_elapsed_delta_seconds": median(deltas)})
    summary = {"n": len(rows), "arms": arms, "paired_comparisons": pairs,
               "timed_trials": sum(measured(row.get("elapsed_seconds")) for row in rows),
               "missing_timing_trials": sum(not measured(row.get("elapsed_seconds")) for row in rows),
               "evidence_status": evidence_status, "cohort_status": run.get("status"),
               "intended_trials": run.get("intended_trials"), "cohort_errors": cohort_errors,
               "failed_trials": [{key: row[key] for key in ("provider", "id", "status", "grade")}
                                 for row in rows if not row["passed"]],
               "limits": "Exploratory fixed tasks, one sample per cell; paired task counts, not population estimates. Missing timings remain null and are excluded only from latency statistics, never from outcome counts. Token totals are null when usage is missing or malformed; usage counters show coverage. Cohort-level integrity errors invalidate ordinary evidence interpretation."}
    (cohort / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")
    if cohort_errors:
        print("COHORT ERROR: " + evidence_status + "; see summary.json cohort_errors before interpreting outcomes.")
    for row in arms:
        timing = "unavailable" if row["median_seconds"] is None else f"{row['median_seconds']:.2f}s"
        print(f"{row['provider']:6} {row['study']:12} {row['arm']:13} {row['passed']}/{row['n']} median={timing} timed={row['timed_trials']}/{row['n']} calls={row['total_calls']}")
    return summary


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cohort", type=Path)
    summarize(parser.parse_args().cohort)
