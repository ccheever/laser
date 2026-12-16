# Region cases audit response

The review examined 9103dc16d5. The rerun uses the core-plan tree at
31a620780c with this group's fixes through c4783ede15. Laser reported
3214567e49a7c269f30b969994aa3e2fde1541a2 and rustc reported 1.100.1
(20ddd0171 2026-11-25). The reference was fa6a2bcc. This lane owns
seven Rust test and fixture paths and claims zero production lines.

## F1. Truncated division join

Reproduced LSR0105 at line 1602 before the fix. The selector in
oracle/replay.py now keeps blank lines that lead into another indented
line, including the final return of ce_dec_inverse. The larger session
join verifies. The additional pending-write cases and corrupted
expectations bring division to 25 tests with 644 approved and 836
residual Lean sites. The previous 300 and 403 counts predated the
decimal join. The auditor's 611 and 811 predated the new guards.
The expressions row again qualifies for rung 1.

The archived build with RUST_TREE unset passed all four suites on
native O3, native ASan and UBSan, Pilot and wasm32. build-evidence.json
records the builds and counts. The full run also compares newly
harvested answers with the committed vectors.

## F2. A passing bypass cannot count as a refusal

In oracle/integration.py each forced early return needs the exact
named test, its FAILED outcome, exit 101, a skip marker and no
successful receipt for the entry. A pass contributes zero refusals
and fails the gate. A process crash or missing test also fails the
gate. Five early returns use a default value. The rest return a binding
error. The normal run requires every committed witness. Additional
entries get a witness from the observed calls.

The first merged run stopped after comparing the observer streams.
The session adapter had stopped calling cp_session_access,
cp_session_hook_commit and cp_session_preflight. Source inspection
and a direct rerun of the 33 existing witness tests confirmed these
were the only missing calls. The updated table retains the other 96
entries and adds 16 calls in the current adapter. Each has a named
witness in the original tests.

## F3. Use of the native answer

The generated bindings now have a second injection point, after the
actual native call, status check and receipt. For each exercised entry
the runner replaces a result there in a separate process. That same
test must fail with exit 101 even though the K receipt is present.
The previous synthetic trace deletion is gone. The first post-call
trial returned zero for CpSession.send. That successful call already
returned zero and had written the output message. The test passed,
which is a missed fault under the new rule. The challenge now flips
one bit of the actual return while leaving the message intact.

The explicit Rust substitution control in oracle/adapter/providers.py
takes the pinned one_nan body, including the original held_bits, into
the disposable evaluator under a separate name. It runs K, then
returns the Rust result. The checker runs the same retained-NaN test
with and without the post-call change against this control. The
changed bool must be rejected by the ordinary facade. The Rust
fallback must pass both times, which fails the dependence requirement
and identifies the substitution. This control does not count as a
refused early return. Only one_nan has a second Rust implementation
in the overlay. Per-entry challenges test dependence on the return
or status and cannot prove that every field is consumed.

## F4. Native redirect dependency

Refreshed the core-route prefix through declarations from 4eb6bba6cd.
The eleven changed files are byte copies, as are three additional
location modules needed by this revision. The native join also uses
the shared text provider from the lead's base snapshot. The redirect
library verifies with 2569 approved and 457 residual sites. The
runner checked all 26 base sources against the latest snapshot, 007.
No private base copy or STALE-BASE.tsv was present.

## F5. Dropped refusals

The K test in oracle/division.lsrk checks status 8 with no roots and
no changes to the arena, then accepts a valid list. A direct write
can install a pending infinity. Staging must refuse with status 10
and slot 1, leaving the committed value alone and the pending value
available. Overwriting it with the largest finite f64 must succeed.
The test also observes the reset write position and compares each
field against a separately damaged expected vector.

The empty_roots and accept_pending mutations both fail the new
pending test. The inside_operand mutation now fails the portable
lower_limits test as well as having a witness in the wire stress.
The new pair targets byte 6 and byte 2 in otherwise identical wires.
For the zero-to-one boundary a supplemental three-arm run appended
the following probe to the generated division suite. All 26 passed.

```text
pub fn test_cp_region_cases_one_root() -> u32:
	facets no_gc, fuel
	var roots: Arena[CpSessionNumber]=arena_new(0)
	var a: FixedArray[u64,1]=fixed_new()
	if cp_session_roots(edit roots:, initial: a.as_slice().take(0))!=8: return 1
	if cp_session_roots(edit roots:, initial: a.as_slice())!=0: return 2
	if cp_session_roots(edit roots:, initial: a.as_slice())!=8: return 3
	if roots.len!=1: return 4
	return 0
```

## Output larger than one ABI slice

The old lower and linked_body paths sized their work arrays directly
from byte length. Capping doubling elsewhere did not cover those
allocations. The facade now uses them only up to 4096 bytes. Above
that, oracle/paging.py reuses the K decoder's first pass with bounded
output and a consumed-byte count. Each page stores up to 4096 triples
of pc, handler and operand. Instruction bytes stay together. All
decoding precedes jump resolution so late syntax errors keep priority.
oracle/pages.lsrk resolves each jump, requesting individual PCs from
the page store. The K writer emits linked source in bounded chunks.
Rust lends buffers and assembles the output and function pointers.

oracle/wire.rs compares the paged helpers with Rust on 8192 generated
inputs at widths 1 through 5, and on page boundaries, cross-page
jumps and competing errors. Separate probes pass a base of 2^32−1,
check pc 2^32 and its error text, and exercise a count above 2^31.
These tests do not allocate a multi-gigabyte input. The original
million-input comparison also passed, including all 256 initial bytes
and 802863 refused lowerings.

## Mutation evidence

The changed division, steps and pages sweeps each used 40 faults
with two jobs, testing the copied program and vectors in Node first.
Division rejected 40, steps 39 and pages 39. The two equivalent
survivors are explained in mutation-survivors.tsv. The unchanged
NaN join retained its four rejections at the same pin. The runner
checks hashes of the joined programs, inputs, scripts, compiler,
vendor inventory and mutation reports in oracle/sweeps.py.

## Final integrated run

The macOS arm64 archive contained 76,867 paths and had identical
manifests before and after the run. All seven original test files
matched the reference byte for byte. All 73 tests passed on both
sides. The native streams agreed on 287 row runs and 669245 evaluator
calls. The 2,486 distinct case and entry pairs covered 112 bindings.
All 112 early returns and 112 after-call changes failed the intended
tests with exit 101. The separate Rust substitution ran twice with
exit 0 despite the second run changing the native bool. The gate
therefore distinguished it from the ordinary facade.

The check reached the Cargo comparison and exited 1. Stock and
linked census candidates are identical, with 83 apps against 81.
The linked run still adds the four plan allocation failures and the
dependent's 155048-byte first revision against a limit of 155000.
See REPORT.md for the suite counts and BLOCKERS.md for the measured
differences. All seven rows remain replayed at rung 1. None claims
production ownership or rung 3.
