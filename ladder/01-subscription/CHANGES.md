# Rung 1 — change tasks (applied to both arms by fresh authors)

Each task is given to an author as the request text and the acceptance
examples only, together with the arm's existing program and tests. Withheld
acceptance tests are run afterwards. The seeded-bug task plants the defect
in the base program before the author sees it; the planted edit is recorded
in `fixtures/seeded.md` (not shown to authors).

## T1 — feature: observe once

**Request.** Add `observe_once(client, query, listener)` (TypeScript:
`observeOnce`): like `observe`, but the registration closes itself after its
first delivered update, so the listener is called at most once. It returns
the same subscription type; calling `unsubscribe` on it after the first
delivery is harmless. **Acceptance.** (a) Observe once on `/rows`; deliver
two updates (seq 1, then seq 2) → one print, `listener_count == 0` after the
first; (b) a late response after the self-close is fenced; (c) `observe_once`
on a closed scope fails with `Closed`; (d) a once-registration and an ordinary
registration on the same query both receive the first update, in registration
order, and only the ordinary one receives the second.

## T2 — bug fix (seeded)

**Request.** Users report that when the server resends an update with the
same `seq` as the previous one (a benign duplicate), listeners are called
again. The specification says a response whose `seq` is not greater than the
last delivered `seq` is discarded. Find and fix the defect; add a regression.
**Acceptance.** Deliver (gen g, seq 5) then (gen g, seq 5) again → one print;
deliver (gen g, seq 4) → still one print; deliver (gen g, seq 6) → two prints.

## T3 — schema evolution: row versions

**Request.** Rows gain an optional version. The protocol line becomes
`row=KEY` or `row=KEY;v=N` (N a non-negative integer). A row carries
`version: Option<i53>` (TypeScript: `version?: number`), `None`/absent for the
old form. A line `row=KEY;v=` or `row=KEY;v=x` is a decode failure. All
existing tests must keep passing unchanged. **Acceptance.** (a)
`"seq=1\nrow=a;v=3\nrow=b\n"` delivers rows `[(a, Some 3), (b, None)]`; (b)
`"seq=1\nrow=a;v=x\n"` is ignored as a decode failure; (c) a listener that
prints each row's version prints `3` then `-` for the rows in (a).

Withheld acceptance (not shown): T1: a once-registration closed by scope
cancellation before any delivery leaves `listener_count == 0` and no print.
T2: (gen g+1, seq 5) after (gen g, seq 5) is discarded as stale generation
(unchanged rule). T3: `row=a;v=007` parses as version 7; `row=a;;v=3` is a
decode failure; a key containing `;` is not supported and is a decode failure.

# Rung 1 — friction classification and change list

Sources: seven diaries (Laser T1–T3 by `claude-opus-5-5` high; TypeScript
construction and T1–T3 by the same model), the orchestrator's own fixture
friction, `CLASSIFICATION.md`, and `measures.jsonl`.

## Friction, classified

| # | Arm/task | Entry (abridged) | Class | Goes to |
|---|---|---|---|---|
| F1 | Laser T2 | `laser check`/`test` emit JSON lines by default; 95.5 KB for one run, unreadable inline; `--human` found later | Tooling | **C8** |
| F2 | Laser T2 | `laser fmt --help` → "invalid arguments for fmt" | Tooling | **C9** |
| F3 | Laser T1, T2 | `fmt` reports "formatting differs (N identities assigned)" while it has already rewritten the file | Tooling | **C10** |
| F4 | Laser T3 | Adding `version` to `Row` broke five construction sites (`E_MISSING_FIELD`); every literal had to change | Expressiveness: a rule consequence (no field defaults) that the schema-evolution task pays for | **C13** (directional candidate) |
| F5 | Laser T3 | A syntax slip produced 25 diagnostics: one real, 20 `E_UNRESOLVED_NAME`, 5 `E_CANNOT_INFER` | Tooling | **C4** (second occurrence; now acted on) |
| F6 | Laser T3 | Listener closure rejected: "expected fn(Frozen<List<Row>>) -> () ! {io}, found fn(…)"; the closure's effect row did not match | Unfamiliarity plus a diagnostic that names no fix | **C12**, guide |
| F7 | Laser T3 | `Frozen<List<Row>>` is not iterable; `rows.get()` resolves to the list's indexed `get`, hiding `Frozen.get`; author fell back to `rows.clone_payload()`, a whole-list copy | Expressiveness: workaround, and a copy above budget | **C11** |
| F8 | orchestrator | Same as F7 while writing the withheld fixture | Expressiveness | C11 |
| F9 | Laser T1 | Guide had nothing on storing a closure in an object field; copied the pattern from `Registration.close` | Unfamiliarity | guide |
| F10 | TS construct | Two fixtures failed on the first run (delivery order); fixed in one round | Author | — |
| F11 | TS T3 | `row=;v=3` delivered (own test caught it); `row=a;;v=3` and `row=a;b` accepted (withheld defect) | Author; the spec left `;` in keys undefined | spec note |
| F12 | Laser T3 | Rejecting `;` inside keys was a judgment call the request left open | Spec | spec note |

No incumbent author hit a Laser wall; the TypeScript author hit none of F1–F9.

## Matched change tasks (single trials; descriptive until the calibration run)

| Task | Metric | Laser | TypeScript | Ratio |
|---|---|---|---|---|
| T1 feature | wall-clock s / cost $ / output tokens | 98 / 0.58 / 8,176 | 101 / 0.56 / 8,123 | 0.97 / 1.03 / 1.01 |
| T2 seeded bug | wall-clock s / cost $ / output tokens | 96 / 0.52 / 6,930 | 99 / 0.47 / 5,669 | 0.97 / 1.11 / 1.22 |
| T3 schema evolution | wall-clock s / cost $ / output tokens | 221 / 1.26 / 18,244 | 152 / 0.65 / 10,530 | 1.45 / 1.93 / 1.73 |
| T1–T3 | withheld defects | 0, 0, 0 | 0, 0, 1 | — |
| TS construction | wall to green / done; cost | — | 312 s / 359 s; $1.40 | descriptive |
| Behavioral review | detection, 4 changes incl. one seeded-wrong | 4 of 4 correct; 74 s | — | — |

The T3 gap is F4 plus F7: the Laser author spent its extra time on the five
broken literals and on finding a way to read the delivered rows. Both arms
found the seeded T2 defect from the report alone in about a minute and a half.

## Change list

| Id | Bin | Change | Evidence | Metric | Displaces or justifies |
|---|---|---|---|---|---|
| C8 | Bounded | `check`, `test`, `run` print the human summary when stdout is a terminal or `--human` is given, and print a one-line summary last in JSON mode; JSON records stay the default for pipes | F1 | diagnostics clarity; lookups | None |
| C9 | Bounded | `laser <command> --help` prints that command's usage | F2 | lookups | None |
| C10 | Bounded | `fmt` says "formatted (N identities assigned)" when it rewrote and "would format" under `--check` | F3 | diagnostics clarity | None |
| C4 | Bounded | After a parse error in a file, suppress the name-resolution and inference diagnostics that follow in that file | F5 (second occurrence, after rung 0's F7) | diagnostics_hit | None |
| C12 | Bounded | The closure-type mismatch diagnostic names the differing effect row and the fix (annotate `! {io}` or make the expected type's row explicit) | F6 | diagnostics clarity | None |
| C11 | Bounded (library) | `Frozen<List<T>>` iterates by reference in `for`, and its payload accessors do not shadow `Frozen.get`; the guide documents reading a frozen list | F7, F8; CLASSIFICATION.md counts the copy | expressiveness symptoms (subscription 5 → 4); copies | Removes a workaround; no new item |
| C13 | Directional candidate | Record field defaults, or an additive form for a new optional field, so a schema evolution does not touch every literal | F4; T3 ratios | T3-class change-task cost | Goes to the panel at the rung 3 retrospective with LLP 0001.019's field-evolution comparison |
| C17 | Directional candidate | The tools' default output is the human report for every caller, JSON lines on `--json`; found when the C8 terminal default was measured: agent authors always read through a pipe (an earlier note that records were mirrored to stderr was a shell measurement artifact) | F1; the regression run | lookups; diagnostics clarity | Contradicts LLP 0001.003's JSON default; to the rung 3 retrospective |
| C14 | Process | Change-task diaries tag each friction with the §4.8 attribution line (prior clash, lookup, language, tooling) so repair turns can be attributed without the orchestrator's reading | §9.6 needs the lines; this rung has none | attribution | Adds a diary field, no apparatus |
| — | Spec | `;` inside a row key is a decode failure (both arms chose it; the spec now says so) | F11, F12 | — | — |

Directional changes this rung: none sent to the panel (C13 waits for the
retrospective). Carried from rung 0: C5, C6, C7.
