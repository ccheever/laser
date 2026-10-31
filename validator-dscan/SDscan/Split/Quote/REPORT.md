# Quote lane — incomplete

[observed] Started **2026-10-31T00:41:22Z**. The hard deadline is
**2026-10-31T07:41:00Z**. This report records partial, kernel-checked work;
**`SDscan.Split.Quote.proof` has not been proved or declared.** No
kernel-checked counterexample to `QuoteRow` was found.

[observed] The strongest assembled result is in `Proof.lean`:

```lean
theorem proof_of_memory
    (reads : ∀ run : Run 2, ReadSites.RemainingReads run)
    (stores : ∀ run : Run 2, MemoryPremises.Stores run) : QuoteRow
```

[observed] Both premises are explicit propositions about actual reachable
source-stage-2 states. Neither is an axiom, a proved universal invariant, or
an assumption supplied by `QuoteRow`. Consequently this conditional theorem
does **not** satisfy the requested row.

## What is proved

[observed] `macro_of_entry` proves the actual encoded quote substitution
from entry 3669 under `QuoteEntryFacts` and its boundary/future relation.
Its paths account for fetched and decoded instructions,
data safety, the 16-byte load and NEON mask computation, scalar skip/hit
agreement, and the delimiter in x4/x22 and flags at the hit join 3677.
It handles LF mask hits by replaying the scalar behavior; it does not infer
absence of LF from UTF-8 validity. Exhaustion follows the refusal path and
caller recovery to 761. The potentially overshooting cursor and affected
temporaries are shown dead by those continuations, without requiring their
values to equal the scalar values. See `Macro.lean`, `Hit.lean`,
`Recovery.lean`, and `DeadFacts.lean`.

[observed] The whole-run conditional transfer supplies one actual target
fuel/final-state witness for all completion obligations, including execution,
fetch/decode, data safety, observation, stack/reserved registers, ABI frame,
and immutable memory. See `Transfer.lean` and `ReadSites/Theorem.lean`.

[observed] Under private-home store provenance, source-prefix proofs recover
the saved return at 0x49f0, its initialized provenance, source pointer homes,
and x21 = 0 at quote entries.
The remaining numeric quote-entry limit follows from the store premise:
root logical length, guarded root cursor, trim argument homes 0x50/0x58,
the actual guarded trim loop, result home 0x450, the call-context graph,
caller reloads through 0x4aa0, and line-end home 0x43c0. Thus no independent
trimmed-limit premise remains in `proof_of_memory`. Relevant entry points
are `Trim.trim_result`, `RootEnd.root_limit`, and
`MemoryPremises.quote_limit`.

[observed] The source frame-pointer trace covers nine argument-pointer
homes and 24 indirect state-field accesses (17 reads, seven stores).
`ReadSites.root_read` and `ReadSites.quote_read` discharge the root LF load
and the ordinary/escaped quote-byte loads, conditional on the store premise.
`source_writes_common` unconditionally derives that actual safe source
writes target common bytes; this does not establish avoidance of private
homes. `Baseline.initial_run` derives the original shaped entry witness
for every `Run 2`, but supplies no stage-2/original prefix correspondence.

## Exact remaining obstacle

[observed] `ReadSites.RemainingReads` requires every byte read by a reached,
indexed, non-direct-frame, non-callback source instruction to be common to
the adjacent images, excluding the three discharged sites 79/3672/3691.
Here `commonByte` means outside the image or in its shared 312-byte pool.
`MemoryPremises.Stores` requires the corresponding non-direct-frame,
non-callback writes to avoid `MemoryPremises.protectedHomes`.

[observed] The native inventory over the checked active table lists 109
non-frame/non-callback read sites and 53 store sites. Three of those read
sites are discharged, leaving 106 in this inventory. These counts are
diagnostics, not a proof that the outstanding quantified obligations hold.
The active-flow conclusions themselves use the store provenance premise.

[inferred] Closing these two premises requires source-stage-2 public-pointer
and access-range provenance through the unchanged program and its inherited
identifier substitutions. An original `SShape` execution cannot simply be
used as a prefix of stage 2. No such prefix bridge has been established in
this directory, and no theorem from another `SDscan.Split.<Row>` directory
is imported.

[inferred] A direct continuation should combine the current saved-link/home
context with public-pointer and index bounds in one induction using
`source_reachable_induction`. Interpret the current return origin from the
preceding context, prove the current public store's scope, then update the
home and pointer facts. Using the existing global `source_flow` theorem to
justify the missing store premise would introduce a circular dependency.
Alternatively, construct a forward prefix bridge from the original shaped
execution through both identifier substitutions and transport its proven
public access footprints. `Baseline.initial_run` supplies the original
entry witness for that route, not the bridge itself.

[observed] Three closed shortcut counterexamples explain rejected proof
attempts. `padding_guard_insufficient` shows that a cursor merely bounded by
an arbitrary padded limit need not permit a 16-byte load.
`permitted_read_need_not_be_common` shows that canonical read permission
allows a changed image byte. `safe_shape_need_not_protect_homes` shows that
a syntactically public store can safely overwrite a protected private word
in an arbitrary state. None asserts that its pictured state is reached by
the lexer; **none refutes `QuoteRow`**.

## Time and memory

[observed] UTC milestones below were recorded using `date -u`; interval
durations include investigation and intervening checks, not just Lean CPU
time. All dates are 2026-10-31.

| Milestone | UTC | Since preceding listed milestone |
| --- | --- | --- |
| Start | 00:41:22 | — |
| Pinned image/word inspection | 00:46:57 | 0:05:35 |
| Source-word kernel certificates | 01:28:07 | 0:41:10 |
| Encoded classifier | 01:55:14 | 0:27:07 |
| Scalar skip/hit | 02:18:56 | 0:23:42 |
| Continuation liveness | 02:47:19 | 0:28:23 |
| Completion/future machinery | 03:07:33 | 0:20:14 |
| Local macro | 03:51:27 | 0:43:54 |
| Conditional whole-run transfer | 03:52:17 | 0:00:50 |
| Quote end reduced to root end | 04:48:33 | 0:56:16 |
| Private frame-pointer trace | 05:22:43 | 0:34:10 |
| Guarded trim-body bound | 05:41:12 | 0:18:29 |
| Call-context trace | 05:54:11 | 0:12:59 |
| Root caller reload bound | 05:58:46 | 0:04:35 |
| Logical length home bound | 06:03:10 | 0:04:24 |
| Root guards and trim arguments | 06:11:48 | 0:08:38 |
| Trim result chain | 06:13:31 | 0:01:43 |
| Reduced to two memory premises | 06:18:53 | 0:05:22 |
| Root/ordinary/escape read scope | 06:33:18 | 0:14:25 |
| Heaviest module separately profiled | 06:39:07 | 0:05:49 |
| First required repository checks | 06:44:47 | 0:05:40 |
| All owned modules build | 06:57:58 | 0:13:11 |
| Full 3,036-theorem axiom audit | 07:06:34 | 0:08:36 |
| Expanded 3,044-theorem audit observed complete | 07:14:39 | 0:08:05 |
| Refreshed repository checks complete | 07:19:35 | 0:04:56 |
| Final corpus/import/fence review | 07:23:38 | 0:04:03 |
| Native campaign images checked against cumulative model literals | 07:25:53 | 0:02:15 |
| Expanded repository gate complete | 07:31:53 | 0:06:00 |
| Prefix/conditional-premise review | 07:34:44 | 0:02:51 |

[observed] Maximum observed guard peak was **25.23 GB**, during the source
certificate group (354.1 s). The heaviest separately profiled module was
`SourceCheck7.lean`: **25.15 GB**, 62.4 s, via guarded
`lake env lean -M 30000`. Logs: `raw/quote-profile-source-check7.log` and
the guarded source-check logs. No memory limit was raised and no command
reported `MEMORY STOP`. At approximately 04:15, two guards briefly overlapped
by mistake; the newer command was immediately interrupted and subsequent
commands were serialized. The older command's observed peak was 8.29 GB.

## Validation and handoff

[observed] All 225 owned Lean modules build. `AuditAll.lean` imports the
entire owned corpus and checks the axioms of all owned theorem declarations:
**3,044 declarations, only `propext`, `Classical.choice`, and `Quot.sound`**.
No `sorry`, added axiom, `native_decide`, or `bv_decide` is used.
The corpus uses `bv_omega`; its proof terms pass the same standard-axiom
audit. The finite certificates use kernel-checked decisions.

[observed] Required guarded checks were run before the initial report and
then refreshed. Current results:

| Command/check | Result | Package-relative log |
| --- | --- | --- |
| `lake build` | PASS (cached default targets), 2.3 s / 0.20 GB | `raw/quote-final-default-build.log` |
| All owned modules / corpus axiom audit | PASS; expanded aggregate 3.9 s / 3.09 GB | `raw/quote-final-corpus-with-native-pin.log` |
| `lake env lean -M 30000` printing exact requested theorem axioms | **FAIL: unknown constant `SDscan.Split.Quote.proof`**, 1.6 s / 3.03 GB | `raw/quote-final-requested-axioms.log` |
| Delivered theorem axiom print | PASS, standard axioms, 1.8 s / 3.03 GB | `raw/quote-final-delivered-axioms.log` |
| `npm run check` | PASS, including 22/22 cap regressions, 4.9 s / 0.06 GB | `raw/quote-handoff-caps.log` |
| `git diff --check` | PASS | `raw/quote-handoff-diff-check.log` |
| Added-file cached whitespace check | PASS | `raw/quote-handoff-cached-whitespace.log` |

[observed] Native adjacent-image diagnostic campaigns tested 263,979,009
ASCII-oriented cases and 247,201,793 Unicode-oriented cases without a
mismatch. Buffers used LF padding, guard pages, and canaries. These are
testing results, **not proof evidence**; logs are
`raw/quote-native-campaign.log` and `raw/quote-native-unicode.log`.

[observed] `NativeImages.lean` checks the diagnostic source and reconstructed
target byte-for-byte against the cumulative model literals `before 2` and
`after 2`; see `raw/quote-native-image-pin-closed.log` (6.6 s / 2.93 GB).
The experiment file named `dscan-quote.bin` is the quote-only variant over
shape, rather than cumulative stage 3. The actual campaign target retains
both identifier substitutions. Source/target SHA-256 values are respectively
`81855e06dcb9832eead8c10b842463646bdfddeb65c9a91f4f8f66e7ca2b98e3` and
`4007193767628bf8eca1c42cc536268ad512b3c73c0183addb9c6b477d2539ae`.

[observed] All delivered source additions are under this `Quote/` directory.
`Rows.lean` and `Assembly.lean` remain unchanged (SHA-256 respectively
`8b6f6707c5cb7f0e61019862733197f966cb9407b51af099e8d28cc5f75dce9a` and
`8e37017311f88c980d4ed9233b118ad53a4b5cf92722331f3d99e7c3e37f9189`).
The worktree index is read-only in this environment; added-file checks use
an isolated index/object store under ignored `raw/`, leaving the real index
untouched. The shared `.git/info/exclude` ignores `REPORT.md`; the orchestrator
must force-add this report when committing. No worktree commit, stash, clone,
network access, or agent was used. No upstream Lean dependencies were rebuilt.

[inferred] Remaining estimate: **3–6 additional hours**, with substantial
uncertainty in public-memory source-prefix transport; this is not an upper
bound.

[observed] Stopped at **2026-10-31T07:41:00Z**, at the deadline.
Elapsed wall time from the recorded start: **6:59:38**. The requested
`SDscan.Split.Quote.proof` remains absent; the two source-memory premises
remain unproved. All validation results above describe the delivered files.
