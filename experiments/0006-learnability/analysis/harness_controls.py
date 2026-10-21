"""Offline fault injection for the post-cohort harness hardening.

No subject CLI, original suite, original case, or model call is run. Only local
Python children and a sixteen-cell fake cohort exercise the harness. Imports
define functions only; all filesystem/process activity starts in run_controls.
"""

import contextlib
import copy
import hashlib
import importlib.util
import io
import json
import os
from pathlib import Path
import signal
import sys
import tempfile
import time
from types import SimpleNamespace
from unittest import mock


def load_module(path, name):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def run_controls():
    root = Path(__file__).resolve().parents[1]
    providers = load_module(root / "providers.py", "control_providers")
    # run.py's existing local import must resolve to this isolated module.
    with mock.patch.dict(sys.modules, {"providers": providers}):
        runner = load_module(root / "run.py", "control_runner")
    summarizer = load_module(root / "summarize.py", "control_summarizer")
    checks, receipts = [], {}

    def check(name, passed, **details):
        checks.append({"check": name, "passed": bool(passed), **details})

    def probe(temp, name, argv, timeout=5, communication_error=False, ready_path=None):
        destination = temp / name
        with mock.patch.object(providers, "command", return_value=argv):
            if communication_error:
                def fail_communication(*args, **kwargs):
                    if ready_path is not None:
                        deadline = time.monotonic() + 5
                        while not ready_path.exists() and time.monotonic() < deadline:
                            time.sleep(.01)
                        if not ready_path.exists():
                            raise RuntimeError("control descendant failed to signal readiness")
                    raise RuntimeError("injected communication failure after launch")
                with mock.patch.object(providers.subprocess.Popen, "communicate",
                                       side_effect=fail_communication):
                    response = providers.call("control", "offline control only", destination, timeout)
            else:
                response = providers.call("control", "offline control only", destination, timeout)
        stored = json.loads((destination / "receipt.json").read_text())
        receipts[name] = {"returned": response, "stored": stored,
                          "stdout": (destination / "events.jsonl").read_text(),
                          "stderr": (destination / "stderr.log").read_text()}
        check(name + "/receipt_finalized", bool(stored.get("finished_at")) and stored["status"] == response["status"])
        check(name + "/provenance", bool(response.get("harness_errors")) and
              all(error.get("traceback") and error.get("stage") and error.get("type")
                  for error in response["harness_errors"]))
        return response

    with tempfile.TemporaryDirectory(prefix="fire-harness-controls-") as temporary:
        temp = Path(temporary)
        missing = probe(temp, "missing_executable", [str(temp / "deliberately-absent-executable")])
        check("missing_executable/classified", missing["status"] == "harness_error" and
              missing["harness_errors"][0]["stage"] == "process_launch" and "pid" not in missing)
        malformed = probe(temp, "malformed_event", [sys.executable, "-c",
                          'print(\'{"type":"assistant","message":{"content":[17]}}\')'])
        check("malformed_event/classified", malformed["status"] == "harness_error" and
              malformed["harness_errors"][0]["stage"] == "event_parse")
        malformed_usage = probe(temp, "malformed_usage", [sys.executable, "-c",
                                'print(\'{"type":"assistant","message":{"usage":7,"content":[]}}\')'])
        check("malformed_usage/call_classified", malformed_usage["status"] == "harness_error" and
              malformed_usage["harness_errors"][0]["stage"] == "event_parse" and
              "usage" in malformed_usage["harness_errors"][0]["message"])
        for value in (7, False, [], {"output_tokens": True}, {"output_tokens": -1},
                      {"input_tokens": "3"}, {"cache_read_input_tokens": 1.5}, {"cache_creation_input_tokens": None}):
            try:
                providers.parse_events(json.dumps({"type": "assistant", "message": {"usage": value, "content": []}}))
                rejected = False
            except ValueError:
                rejected = True
            check("malformed_usage/parser/" + json.dumps(value), rejected)
        valid_usage = {"output_tokens": 0, "input_tokens": 2, "cache_read_input_tokens": 0, "cache_creation_input_tokens": 0}
        check("usage/valid_zero_allowed", providers.parse_events(json.dumps(
            {"type": "assistant", "message": {"usage": valid_usage, "content": []}}))["usage"] == [valid_usage])
        try:
            providers.parse_events(json.dumps({"type": "assistant", "usage": 7, "message": {"content": []}}))
            rejected = False
        except ValueError:
            rejected = True
        check("malformed_usage/top_level_not_ignored", rejected)
        valid_token_summary = summarizer.tokens({"turns": [{"parsed": {"usage": [valid_usage]}}]})
        check("usage/summary_preserves_measured_zero", valid_token_summary["output_tokens"] == 0 and
              valid_token_summary["reported_input_tokens"] == 2 and valid_token_summary["calls_with_usage"] == 1)
        bad_token_summary = summarizer.tokens({"turns": [{"parsed": {"usage": [7]}}]})
        check("malformed_usage/summary_unknown_not_zero", bad_token_summary["output_tokens"] is None and
              bad_token_summary["reported_input_tokens"] is None and bad_token_summary["calls_with_invalid_usage"] == 1)
        unparsed = probe(temp, "non_json_stream", [sys.executable, "-c", "print('not a JSON event')"])
        check("non_json_stream/preserved", unparsed["status"] == "harness_error" and
              unparsed["parsed"]["unparsed"] == ["not a JSON event"])
        interrupted = probe(temp, "communication_exception", [sys.executable, "-c", "import time; time.sleep(30)"],
                            communication_error=True)
        try:
            os.kill(interrupted["pid"], 0)
            reaped = False
        except ProcessLookupError:
            reaped = True
        check("communication_exception/owned_child_reaped", reaped and interrupted["exit_code"] is not None and
              interrupted.get("cleanup_signals") and all(item["pid"] == interrupted["pid"] == item["pgid"]
                                                         for item in interrupted["cleanup_signals"]))
        check("communication_exception/classified", interrupted["status"] == "harness_error" and
              interrupted["harness_errors"][0]["stage"] == "process_communicate")
        ready_path = temp / "descendant-ready.pid"
        leader_source = ("import os,signal,time\n"
                         "child=os.fork()\n"
                         "if child == 0:\n"
                         "    signal.signal(signal.SIGTERM, signal.SIG_IGN)\n"
                         "    with open(" + repr(str(ready_path)) + ", 'w') as ready:\n"
                         "        ready.write(str(os.getpid()))\n"
                         "    time.sleep(30)\n"
                         "else:\n"
                         "    time.sleep(30)\n")
        descendant_receipt = None
        descendant_gone = False
        try:
            descendant_receipt = probe(temp, "term_ignoring_descendant", [sys.executable, "-c", leader_source],
                                       communication_error=True, ready_path=ready_path)
            child_pid = int(ready_path.read_text())
            deadline = time.monotonic() + 5
            while time.monotonic() < deadline:
                try:
                    os.kill(child_pid, 0)
                except ProcessLookupError:
                    descendant_gone = True
                    break
                time.sleep(.01)
            check("cleanup/term_ignoring_descendant_gone", descendant_gone and
                  descendant_receipt["cleanup_leader_exit_code"] == -signal.SIGTERM and any(
                      item["signal"] == signal.SIGKILL and item["outcome"] == "sent" and
                      item["pgid"] == descendant_receipt["pgid"] for item in descendant_receipt["cleanup_signals"]),
                  descendant_pid=child_pid, recorded_group=descendant_receipt["pgid"])
        finally:
            saved_receipt = temp / "term_ignoring_descendant" / "receipt.json"
            owned = descendant_receipt
            if owned is None and saved_receipt.exists():
                owned = json.loads(saved_receipt.read_text())
            if owned is not None and owned.get("pid") == owned.get("pgid") and "pgid" in owned and not descendant_gone:
                # Even a failing control may signal only its explicitly recorded group.
                try:
                    os.killpg(owned["pgid"], signal.SIGKILL)
                except ProcessLookupError:
                    pass
        with mock.patch.object(providers.os, "killpg") as killpg:
            try:
                providers.stop_owned(SimpleNamespace(pid=123456), {"pid": 987654, "pgid": 987654})
                refused = False
            except ValueError:
                refused = True
            check("cleanup/refuses_unrecorded_process", refused and killpg.call_count == 0)

        tasks = ("missing", "parse", "call", "grade", "future", "submit", "success", "wrong")
        cases = [{"id": "offline/" + task, "task": ("decoder", "grader", "lost", "answers")[index // 2],
                  "study": "semantics", "arm": "baseline" if index % 2 == 0 else "traces", "prompt": task}
                 for index, task in enumerate(tasks)]
        cohort = temp / "fake-cohort"
        cohort.mkdir()
        providers.write_json(cohort / "cases.json", cases)
        manifest = {"providers": ["claude", "grok"], "trial_timeout_seconds": 5, "construction_max_turns": 1}

        def grade(case_id, answer):
            if case_id.endswith("/grade"):
                raise ArithmeticError("injected grader failure")
            return {"passed": answer == "correct", "details": {"offline": True}}

        def fake_call(provider, prompt, destination, timeout):
            if prompt == "call":
                raise RuntimeError("injected call failure")
            if prompt in ("missing", "parse"):
                return copy.deepcopy(missing if prompt == "missing" else malformed_usage)
            return {"status": "completed", "elapsed_seconds": 0, "parsed": providers.empty_events(),
                    "answer": "wrong" if prompt == "wrong" else "correct", "harness_errors": []}

        real_trial = runner.trial
        real_submit = runner.ThreadPoolExecutor.submit

        def injected_trial(root, cohort, case, provider, timeout, max_turns):
            if case["prompt"] == "future":
                raise LookupError("injected unexpected future failure")
            return real_trial(root, cohort, case, provider, timeout, max_turns)

        def injected_submit(pool, function, *args, **kwargs):
            if args[2]["prompt"] == "submit":
                raise RuntimeError("injected queue submission failure")
            return real_submit(pool, function, *args, **kwargs)

        output = io.StringIO()
        with mock.patch.object(runner, "verify", return_value=manifest), \
                mock.patch.object(runner, "load_suite", return_value=SimpleNamespace(grade=grade)), \
                mock.patch.object(runner, "call", side_effect=fake_call), \
                mock.patch.object(runner, "trial", side_effect=injected_trial), \
                mock.patch.object(runner.ThreadPoolExecutor, "submit", new=injected_submit), \
                contextlib.redirect_stdout(output):
            rows = runner.run(root, cohort)
        stored_rows = json.loads((cohort / "results.json").read_text())
        summary = json.loads((cohort / "run.json").read_text())
        expected_cells = {(provider, case["id"]) for provider in manifest["providers"] for case in cases}
        check("aggregate/all_scheduled_cells", len(stored_rows) == 16 and
              {(row["provider"], row["id"]) for row in stored_rows} == expected_cells and
              len(rows) == summary["recorded_trials"] == summary["intended_trials"] == 16)
        check("aggregate/failed_denominator", summary["harness_error_trials"] == 12 and
              summary["passed_trials"] == 2 and sum(not row["passed"] for row in rows) == 14 and
              summary["status"] == "harness_error")
        stages = {"missing": "process_launch", "parse": "event_parse", "call": "provider_call",
                  "grade": "suite_grade", "future": "future_result", "submit": "trial_submit"}
        for task, stage in stages.items():
            faulty = [row for row in rows if row["id"].endswith("/" + task)]
            check("aggregate/" + task + "/traceback", len(faulty) == 2 and all(
                row["status"] == "harness_error" and row["passed"] is False and
                any(error["stage"] == stage and error["traceback"] for error in row["harness_errors"])
                for row in faulty))
        check("aggregate/ordinary_wrong_answer", all(row["status"] == "completed" and not row["passed"]
                                                     for row in rows if row["id"].endswith("/wrong")))
        fallback_rows = [row for row in rows if row["task"] == "lost"]
        check("aggregate/fallback_null_timing_contract", len(fallback_rows) == 4 and all(
            row["elapsed_seconds"] is None and row["first_accepted_edit_seconds"] is None and
            row["prompt_bytes"] == len(row["id"].split("/")[-1].encode()) for row in fallback_rows))
        with contextlib.redirect_stdout(output):
            descriptive = summarizer.summarize(cohort)
        check("summary/failed_denominator_preserved", descriptive["n"] == descriptive["intended_trials"] == 16 and
              len(descriptive["failed_trials"]) == 14 and sum(arm["n"] for arm in descriptive["arms"]) == 16 and
              sum(arm["passed"] for arm in descriptive["arms"]) == 2 and
              descriptive["evidence_status"] == "retained_harness_failures")
        check("summary/timed_trial_counts", descriptive["timed_trials"] == 12 and
              descriptive["missing_timing_trials"] == 4 and all(
                  arm["timed_trials"] == 3 and arm["missing_timing_trials"] == 1
                  for arm in descriptive["arms"]))
        check("summary/timed_pair_counts", len(descriptive["paired_comparisons"]) == 2 and all(
            pair["n"] == 4 and pair["timed_pairs"] == 3 and pair["missing_timing_pairs"] == 1 and
            pair["wins"] + pair["losses"] + pair["ties"] == 4 for pair in descriptive["paired_comparisons"]))
        check("summary/malformed_usage_stays_unknown", all(arm["total_output_tokens"] is None and
              arm["usage"]["output_tokens"] is None for arm in descriptive["arms"]))

        # Exercise legacy absent fields as well as the new explicit null fallback.
        untimed = temp / "fake-untimed-only-cohort"
        untimed.mkdir()
        legacy_rows = copy.deepcopy(fallback_rows)
        for row in legacy_rows:
            for field in ("elapsed_seconds", "first_accepted_edit_seconds", "prompt_bytes"):
                row.pop(field)
        providers.write_json(untimed / "results.json", legacy_rows)
        providers.write_json(untimed / "run.json", {"status": "harness_error", "intended_trials": 4})
        with contextlib.redirect_stdout(output):
            untimed_summary = summarizer.summarize(untimed)
        check("summary/unavailable_latency_stays_null", untimed_summary["n"] == 4 and
              untimed_summary["timed_trials"] == 0 and len(untimed_summary["failed_trials"]) == 4 and all(
                  arm["median_seconds"] is None and arm["p95_seconds"] is None and
                  arm["median_first_accepted_edit_seconds"] is None and arm["median_prompt_bytes"] is None and
                  arm["timed_trials"] == 0 for arm in untimed_summary["arms"]) and all(
                      pair["timed_pairs"] == 0 and pair["paired_median_elapsed_delta_seconds"] is None
                      for pair in untimed_summary["paired_comparisons"]))

        # A post-run integrity failure must not prevent the results artifact.
        integrity = temp / "fake-integrity-cohort"
        integrity.mkdir()
        providers.write_json(integrity / "cases.json", [cases[6]])
        with mock.patch.object(runner, "verify", side_effect=[manifest, ValueError("injected post-run integrity failure")]), \
                mock.patch.object(runner, "load_suite", return_value=SimpleNamespace(grade=grade)), \
                mock.patch.object(runner, "call", side_effect=fake_call), contextlib.redirect_stdout(output):
            runner.run(root, integrity)
        integrity_summary = json.loads((integrity / "run.json").read_text())
        integrity_rows = json.loads((integrity / "results.json").read_text())
        check("aggregate/post_run_integrity_failure_retained", len(integrity_rows) == 2 and
              integrity_summary["recorded_trials"] == integrity_summary["intended_trials"] == 2 and
              integrity_summary["status"] == "harness_error" and
              integrity_summary["harness_errors"][0]["stage"] == "post_run_verify")
        with contextlib.redirect_stdout(output):
            integrity_description = summarizer.summarize(integrity)
        check("summary/post_run_integrity_failure_flagged", integrity_description["n"] == 2 and
              integrity_description["evidence_status"] == "invalid_cohort_integrity" and
              integrity_description["cohort_errors"][0]["stage"] == "post_run_verify" and
              "COHORT ERROR: invalid_cohort_integrity" in output.getvalue())

    paths = [root / "providers.py", root / "run.py", root / "summarize.py", Path(__file__).resolve()]
    return {"kind": "offline_post_cohort_harness_controls", "passed": all(item["passed"] for item in checks),
            "subject_calls": 0, "original_task_reruns": 0,
            "source_sha256": {str(path.relative_to(root)): hashlib.sha256(path.read_bytes()).hexdigest() for path in paths},
            "checks": checks, "provider_receipts": receipts,
            "fake_cohort": {"intended_cells": 16, "summary": summary, "descriptive_summary": descriptive, "results": stored_rows},
            "untimed_only_control": {"summary": untimed_summary, "results": legacy_rows},
            "post_run_integrity_control": {"summary": integrity_summary, "descriptive_summary": integrity_description,
                                           "results": integrity_rows},
            "captured_runner_stdout": output.getvalue().splitlines(),
            "limits": ["Offline sixteen-cell fake cohort; not a rerun of the original 124 subject cells.",
                       "No guarantee of artifact persistence when the output filesystem itself is unwritable.",
                       "Interpreter/process termination or machine failure still requires external recovery."]}


def main():
    report = run_controls()
    destination = Path(__file__).with_suffix(".raw.json")
    destination.write_text(json.dumps(report, indent=2, sort_keys=True) + "\n")
    print(json.dumps({"passed": report["passed"], "checks": len(report["checks"]),
                      "fake_cells": report["fake_cohort"]["intended_cells"], "subject_calls": 0}))
    return 0 if report["passed"] else 1


if __name__ == "__main__":
    sys.exit(main())
