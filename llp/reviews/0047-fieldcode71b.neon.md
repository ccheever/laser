# LLP 0047, Compiler alternatives — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/fieldcode71b.txt, SHA-256 e7e9f43577de1532772998a525f6710c322d4c739f58283dec37f641a6e9bb65

**Status: Inspection-only review. Not ratified.**

### Top 3 Findings

**1. [Actual bug] `State::guard()` ignores source overwrites on `subs` (`flow.rs:163–171`)**
`guard()` checks only `bit(d)` against `overwritten` for `Op::Sub(d, _, _, true)`. While `Z` describes `d`, `C` (`b.hs`/`b.lo`) depends on source `a >= k`. Since `ranges.rs:206` uses `guard()` for all `Test::Bit` branches, `subs x11, x5, #1; mov x5, #0; b.hs ...` still reports a valid guard after `x5` changes, risking false-positive range facts.
- **Fix:** Check `bit(d) | bit(a)` for `Op::Sub(d, a, _, true)` (or parameterize `guard()` by flag so `C` checks `bit(a)`). Add a negative test in `loans.rs` with `d != a` and an intervening write to `a`.

**2. [Missing precondition] Unverified `emptySkip` cutpoints (`proof.rs:48–63`, `RegionLoan.lean:239–261`)**
`cold()` and Lean's `emptySkip` exempt *any* `cbz x<counter>, s.last+1` at `pc < s.head` from the cold cut, and `Path` axiomatizes `emptySkip → extent = 0`. Neither `loans.rs` nor `proof.rs` checks `x<counter> == extent` at that PC. Moreover, `skip = Some(pc * 4)` overwrites earlier matches, silently dropping extra unverified cutpoints from the Lean comment. A `cbz` on a zeroed/reused register before setup still produces a green `checkedLoan`.
- **Fix:** Verify `counter == extent` (and whole-register) in the flow/range state at the `emptySkip` PC before exempting the edge; store one explicit `skipPC : Option Nat` in `Scan` (rejecting multiple skips) so Lean exempts only that PC.

**3. [Misleading evidence / completeness] Static-only `nonvacuous` and unlinked `useOK` (`RegionLoan.lean:292–337`, `loans.rs:82–93`)**
`Checked.possible` (`nonvacuous` + `followRoute`) checks only static CFG edges (`routeOK`), ignoring branch feasibility, so unreachable reloads still pass as "nonvacuous." It also hardcodes `pos = 0` and requires `s.stride ∣ q.lane`, rejecting valid odd-cursor lane-1 reloads when `stride = 2`. Separately, `useOK` is a detached conjunct in `Checked` rather than linked into `extentBound`, and `scan()` checks `counter == left` without verifying `cursor == 0` on loop entry.
- **Fix:** Label `possible` as static-CFG reachability; set `pos = (s.stride - q.lane % s.stride) % s.stride` in `nonvacuous`; verify `cursor == 0` on non-backedge entry to `head` in `scan()`.

### Challenging Rust Comparisons
Safe Rust relies on LLVM to elide bounds checks, which fails across indirect reloads from index slices, forcing runtime checks or unverified `unsafe`. K can beat shipping safe Rust with equal guarantees by proving strided immutable-view bounds once at validation and discharging machine-level schedule checks locally—once cutpoint, non-wrap, and linked-byte obligations are closed.
