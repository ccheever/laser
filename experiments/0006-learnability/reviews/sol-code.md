# Independent frozen-code review

- Reviewer model: **gpt-6.1-sol**, xhigh, Codex reviewer lane.
- Review date: 2026-10-21.
- Reviewed packet: `reviews/code-input.txt`.
- Reviewed manifest: `reviews/code-manifest.json`, the frozen copy of `raw/cohort-1/manifest.json`.
- Manifest file SHA-256: `ff31cde70acad9b92b4f9f4f616320d57b0bc8277368105c7b0ca215faeae8a2`.

All 14 source bodies in the packet match their manifest hashes. Live source hashes also matched when the deterministic probes ran. This review was blind: no other reviews, subject answers, or trial outcomes were read. No model calls, remote commands, source edits, staging, or commits were performed.

## Findings

### P2 — Unhandled call failures prevent terminal trial records and cohort aggregation

**Locations:** `providers.py:111`, `providers.py:135`, `providers.py:78`; `run.py:93`, `run.py:147`–`150`.

`call()` does not catch process-launch or event-parser exceptions, and `trial()` has no exception boundary around it. `run()` then calls `future.result()` without handling a failed future. A process-launch `OSError`, for example, aborts aggregation after the executor drains. The affected per-trial record and `run.json` remain `running`; `results.json` is never written. This defeats the stated protocol that provider errors remain recorded in the intention-to-run denominator. It does not silently inflate an otherwise complete summary, but it prevents the harness from producing that summary after this class of failure.

The parser supplies another concrete trigger. These inputs contain syntactically valid JSON but raise instead of producing a classified transport/protocol failure:

```python
parse_events('{"type":"assistant","message":{"content":[null]}}')
# AttributeError: 'NoneType' object has no attribute 'get'
parse_events('{"type":"assistant","message":{"content":null}}')
# TypeError: 'NoneType' object is not iterable
```

**Reproduction performed:** Executed the frozen runner in memory with a `MemoryPath` whose `mkdir` was a no-op, `read_text` supplied one fixed semantics case, and `write_json` captured records in a dictionary. Stubbed `verify` with the frozen timeout/turn settings and `call` with `raise OSError('synthetic provider launch failure')`; retained the actual `trial()`, `run()`, and thread pools. Observed:

```text
RUN_EXCEPTION OSError synthetic provider launch failure
RUN_STATUS running
RESULTS_WRITTEN False
TRIAL_STATUSES ['running', 'running']
```

**Correction:** Convert expected process/transport/parser failures into terminal receipts, retain exception diagnostics, and make aggregation preserve a failed record for each intended trial even when a future raises. Distinguish harness failures from ordinary incorrect answers. Preserve the frozen cohort and avoid outcome-dependent retries.

### P3 — The first-check timing field is measured after checker warm-up

**Location:** `construction/run.py:47`–`67`, especially the comment at line 63 and returned field at line 99.

Before timing `first_check_ns_after_import`, scenario setup calls `e.start()` and checked edits for all six tasks. These already execute the checker. The comment calling the timed check the “First invocation” is therefore inaccurate.

**Reproduction performed:** Loaded the frozen construction modules in memory, made `suite._engine()` return one instrumented engine, counted `check()` calls, and captured that count at the first `perf_counter_ns()` invocation in `benchmark(1)`. There were **12 checker calls before the measured check**. All 24 benchmark scenarios still ran successfully.

**Correction:** Rename this field/comment to identify a warm check after scenario setup, or move the timing before the setup. The existing explicit statement that cold process startup is unmeasured is appropriate; this finding does not invalidate the warm timing distributions.

## Other conclusions and validation

I found no blocking behavioral-oracle or ordinary-path scoring defect. I manually checked the handwritten prediction outputs, finite-choice requirements, boundary fixtures, construction oracles, and Rust matrix expectations. The matched arms preserve behavioral obligations, and their documented differences support the narrow comparisons claimed.

The submitted-program evaluators use bounded data/AST interpretation rather than generated host-language execution. Construction static completion is distinct from private behavioral acceptance; incomplete states do not run, complete wrong algorithms fail private fixtures, and current expression/contract revisions remain distinct from stale evidence and retained checked expressions. No additional defect was found in these mechanisms under the frozen-source protocol.

Deterministic probes executed `validate()` for semantics, boundaries, and construction; all returned `passed: true`. They also checked the error paths and warm-timing setup described above. No subject calls were made and the Rust compiler matrix was inspected, not rerun.

`npm run check` passed in 3.28 seconds. That gate inspects tracked files; this review was left unstaged as instructed.

The intentionally small, handwritten sample, finite fixtures, single observation per cell, familiarity/token-cost confounds, manually curated context, and toy-language limits are disclosed study limitations. They are not implementation defects. Results can support descriptive task-paired counts and bounded mechanism evidence; they cannot establish a syntax winner, population effect, production programming speedup, training benefit, or Fire compiler performance. Final reporting still needs to inspect actual model IDs, protocol/error statuses, and complete trial counts from the receipts; this blind review makes no claim about observed outcomes.
