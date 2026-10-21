# Independent hardened-delta review

Reviewer: **gpt-6.1-sol, xhigh**, Codex reviewer lane. Date: 2026-10-21.

Reviewed `reviews/delta-input.txt` and `reviews/delta-manifest.json`; exact manifest SHA-256: **`0cab4a820df5d8e1501ebf0ca80fb92db7fbeb06725e154d85cf618b5ae22e0e`**. All seven packet source bodies matched the manifest, and live hashes matched before probes. Other reviews and reviewer dispositions were not read. Original cohort artifacts were read only; no model calls, subject reruns, remote commands, source edits, staging, or commits occurred.

## P2 — Cleanup can leave an owned descendant running

**Location:** `providers.py:118`–`135`, especially `proc.wait()` at line 132.

`stop_owned()` sends SIGTERM to the recorded process group but decides whether to escalate using only the group leader's exit. When the leader exits promptly and a descendant ignores SIGTERM, `wait()` succeeds and SIGKILL is never sent. The descendant can continue after the timed-out call returns, defeating cleanup and potentially the live-call concurrency bound. The recorded PID/group identity check correctly prevents cleanup of an unrecorded process; it does not establish that the entire owned group stopped.

**Reproduction performed:** Patched only the frozen provider module's `command()` to launch a local Python control. That control forked a child in its inherited group; the child installed `SIG_IGN` for SIGTERM and signaled readiness through a pipe. The parent printed the child PID and both slept. Called `call(..., timeout=1)` in a temporary directory. Observed:

```text
TIMEOUT_STATUS timeout
ROOT_EXIT_CODE -15
CHILD_SURVIVED_STOP_OWNED True
SIGNALS_SENT [15]
```

The surviving child was then terminated using SIGKILL on the same recorded, owned group. No unrelated process was targeted.

**Correction:** Apply the bounded grace/escalation policy to the owned group, including when its leader has already exited. Add a descendant-that-ignores-SIGTERM control; the existing control checks only the direct child.

## P2 — Malformed usage metadata still crashes summary generation

**Locations:** `providers.py:91`–`92`; `summarize.py:20`–`29`.

The hardened parser validates content and model shapes but appends arbitrary truthy `usage` values. `tokens()` assumes each selected usage value is a dictionary with numeric counters. A malformed optional usage event can therefore pass through a completed call and retained trial, then abort `summarize()` before its summary is written.

**Reproduction performed in memory:** Parsed this syntactically valid event:

```json
{"type":"assistant","message":{"usage":7,"content":[{"type":"text","text":"{\"out\":[1]}"}]}}
```

Then called `tokens({"turns":[{"parsed":parsed}]})`. It raised `AttributeError: 'int' object has no attribute 'get'`. Dictionary counters such as `{"output_tokens":null}` similarly fail numeric aggregation.

**Correction:** Validate usage container/counter types or retain malformed accounting as explicitly unavailable diagnostics. Ensure optional accounting cannot prevent outcome/denominator reporting. Add controls for malformed containers and counters.

## Other conclusions

All **30 offline harness controls passed**. The new trial/future/submission exception boundaries retain failed denominators; unknown latency stays null with explicit timed-trial/pair counts; post-run source-integrity failures retain records while marking evidence invalid. The timing field is now correctly named `check_ns_after_scenario_setup`.

The deterministic extraction is conservative, uses frozen graders, and writes a separate diagnostic without changing primary scores. The supplied report properly labels its post-hoc choice and limits claims about learning, syntax, retrieval, construction speed, and Fire. Read-only primary-result checks confirmed that context-first/last outcomes match task by task. One minor wording correction: report snapshot lines 1528–1529 say Claude's representation “difference disappeared,” whereas extracted counts are baseline **7/8**, unfamiliar **8/8**; the original unfamiliar deficit disappeared, not all numerical difference.

These two P2 findings affect future failure handling; they do not establish a defect in the completed original cohort. No additional material scoring or report-validity finding was identified.

`npm run check` passed in 3.53 seconds. This review remains unstaged; the gate inspects tracked files.
