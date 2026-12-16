# Dispatch lane handoff

Experimental and blocked. Keep Rust. The eight assigned files contain
4,708 lines. The partial source rows count their original file sizes,
not a claim that all of those lines have replacements.

| Highest rung | Files | Rust lines | Scope |
|---|---:|---:|---|
| 0 | 0 | 0 | None |
| 1 | 4 | 2,580 | Partial platform, tier, regression and followup tests |
| 2 | 4 | 2,128 | Three partial source files plus the replayed subset test file |
| 3–4 | 0 | 0 | No dependent or independent review |

## Evidence

- Rust fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f and rustc 1.100.1.
  Laser 3214567e49a7c269f30b969994aa3e2fde1541a2 on arm64 Darwin.
  Last integration merge 5ad34cbf8e.
- `bash check.sh verify` passed. Lean approved 1,674 sites and retained
  1,310 checks per full native and Wasm build. All 163 regenerated vectors
  agreed in optimized native, ASan/UBSan and Pilot. The same 163 passed
  on production Wasm. All 184 owner and two projection tests passed in
  three modes. No entry errors.
- 19 named changes refused. Of 58 sampled changes, 44 were caught
  immediately, 13 by follow-up probes and one was equivalent. The cursor
  invariant uses an instrumented test. Five disabled-operation tests
  failed as intended. A separate control build detected 19 sampled
  original-body substitutions. These probes establish neither coverage
  of every entry nor exclusive ownership of every field.
- Split check execution used the oracle, integrations and probes separately.
  The original stock run passed 54, failed six and ignored three. Core
  adapter passed 57, failed four and ignored three, including one extra
  processor case in the passing count. Both focused reruns passed all
  four differences and that processor case. Five tier and subset cases
  passed in both hourly overlays. One additional live-target fixture
  passed on the final graph. No whole-crate or dependent run is claimed.
- `bash check.sh collect` failed on the four original differences. The
  ledger, raw failure blocks with paths normalized and counts are in
  oracle/integration.json, oracle/failures.log and evidence.json.
  The combined parent check failed before compilation on duplicate
  inventory rows. All four repository checks passed separately after
  the aggregate timed out, including 22 caps tests and zero reference
  errors. The final aggregate `npm run check` also passed in 52.38 s
  across 74,485 files.
- Paired closure microbenchmark, 21 rounds. K median +1.67% versus
  packed optimized Rust and −48.91% versus shipping Rust. Both ranges
  include a slowdown. Packed input used 3,252 bytes and work loans 1,280
  bytes. No integration measurement, peak RSS or parity claim.

## Blockers and next integration

The lead owns the duplicate ledgers and combined graph. No dependent
exists. Replay, trace, defects, artifacts and gate producers are still
needed for hourly publication, limits and worker ownership. Rust retains
the record and CLI conversion, clock, worker execution and callbacks.
Current loans require bounded tables. The shared nested guard timeout,
fixed-target inventory and extraction count failures remain, as do
the initial differing failures. See BLOCKERS.md for exact diagnostics,
the shared-target caveat, compiler friction and the needed handoffs.
The lane prohibits reviewers. No adoption or language change is proposed.
