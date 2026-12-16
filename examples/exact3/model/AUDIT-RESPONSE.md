# Response to the model audit

## Round 3 on 3214567e

The independent reviewer confirmed the nine coverage rows at aa4e82d684.
No status or rung was raised. This section supersedes earlier scope and
sampling notes. No K library result differed in the supplied examples.
The adapter loan failure below was a separate defect.

### G1 and the other parser mutations

The unmodified model and serde_json generate 35 new answers in
[json.rs](oracle/json.rs). The previous 711 committed vectors are
unchanged. The new [audit cases](oracle/audit.json) join them in all
three laser test arms and the release Wasm replay. The fixed mutation
runner includes P1, P2, P4 and P8. They must fail in the Wasm replay,
before any reliance on the generated suite.

| Edit | Inputs and required behavior |
|---|---|
| P1, lone low surrogate | The reviewer's named mode 16 record with keyed_row_path containing the lone escape `\uDFFF` must return 48. DFFE and lowercase dfff fail too. E000 and a correctly paired last low unit succeed. The seeded generator exercises these endpoints in every 4,096 attempts. Ignored fields keep their separate acceptance rule. |
| P2, missing upper bound on second unit | After an escaped D800, DC00 and DFFF complete a scalar. DBFF and E000 fail. The suite also includes the raw private-use character after D800. |
| P4, hair space | In mode 5, U+2009 and U+200A separate Agent from owner 3. U+200B gives Rust's unknown-tag diagnostic. The K predicate also agrees with the Rust whitespace set over every Unicode scalar. |
| P8, request identity | The Durable fixture issues operation 1. With next_operation set to 1 the reader returns 39 with Rust's diagnostic. The original 2 and the adjacent 3 are valid. |

P3, P5, P6, P7, P9, P10 and the round-two M edits already failed the
reviewer's Wasm replay. Their original vectors remain. The mutation
runner still requires the checked operation overflow to trap at its
specific wrap vector. A build failure cannot satisfy a fixed mutant.

### G2, AF1 and AF2

[methods.py](oracle/adapter/methods.py) enumerates behavioral methods
from the generated integrated source. It excludes private helpers,
argument and result packing, and direct field projections. The probe
compares all 36 methods with unmodified Rust. Each bracket covers
only its call. For example, fixture setup cannot supply the call for
fixture lookup, and observing a returned model occurs outside the
constructor's bracket.

The check suppresses only the designated invocation in each method
and requires a different answer or a Rust test failure. A second
control compiles a probe for each method that substitutes that probe's
recorded Rust line. The full output must still agree and only the
selected method may be missing its call. Finally, two adapter builds
replace the actual method with the original Rust code for AF1
(Verdict::delivered) and AF2 (Fixture::from_id). Both give the same
answers as the control and fail the method gate. The earlier global
operation skips, including the test fault binding, remain independent.
The protocol program also checks ids 0 through 10 and u16::MAX.

### N5, failure at the old loan limit

I reproduced the adapter panic with a real open session. The test
reserves unused words after its reachable graph and then steps Drain.
The original model answered. The old adapter stopped at
`session loan limit`. The session, typed codecs, read ledger and
shared batch adapter now grow through the last representable u32
length. Their final doubling saturates instead of wrapping to 2^32.
The padded build observes 8,388,608 then 16,777,216 words and must
return exactly the original Rust response. It also checks growth at
2^31 and u32::MAX minus one without allocating those loans.
The JSON generator includes a 2 MiB path segment. Available memory,
the single-slice ABI and the cost of copying history still matter.
No streaming support for inputs exceeding u32 is claimed.

### Sweep and ownership record

Only serde.lsrk, checkpoint.lsrk and text.lsrk received new parser
vectors. Each received 40 faults with two workers, seed 1 and a
file-specific fast Wasm comparison. The fast stages refused 84 and
the wider stages refused another 11. All ten checkpoint survivors
and fifteen text survivors failed assertion checks on replay after
adding witnesses. See [the per-edit list](mutation-survivors.tsv)
for line and column, including the three comparisons on text line 34.
No new equivalence or timeout was counted. The other 18 samples retain
their own pins. They are historical evidence. The sweep manifest
separates initial inputs from the final replay and binds all joined K,
fixed vectors and test scripts to their hashes.

The port has no vendored base files or floating parameters. The
compiler's public callback restriction remains reproducible with
[visitor.lsrk](repro/visitor.lsrk). The closed predicate passes. The
six generic serde trait pairs and arbitrary Rust provider dispatch
remain outside the integrated implementation. Protocol stays partial.

## First round

The audit correctly refuted the previous six-file completion claim.
The working baseline after merging the coordinator branch was 4c2a6677.
The audit regressions came first in 24313e60. The old Wasm object
returned status 48 on all twelve valid JSON cases, 49 on the last ticket
and 44 on both session wrap cases. The old native adapter returned
Accepted for Timer to Durable and for both Timer and Subscription
crossings where the reference returned UnknownCapability.

### Changes and checks

| Finding | Change | Evidence |
|---|---|---|
| F1 JSON compatibility | K accepts positional structs, skips syntactically valid extension values with an explicit stack, and reads unit variants as strings or single-entry maps with null. Known fields still reject duplicates. | oracle/json.rs includes all twelve accepted forms, nested extensions, numeric limits, malformed extensions, escapes, missing and duplicate fields. K emits the reference bytes or status 48 for refusal. |
| F2 Rust serde | The integrated workspace removes the six derives and both serde dependencies. The bridge passes typed paths to K to quote, hash, compare and decode. The generic Serialize and Deserialize contracts remain outside K. | The integrated Cargo.lock contains only the model, explorer and K bindings. prepare.py checks for residual serde references. The 361 identity and JSON comparisons are differential evidence. The protocol row is partial at rung 3 for the integrated subset only. |
| F3 capability identity | K receives the ticket, session, generation, owner and kind. It checks the presented identity in door order before spending an issued reply. K also selects foreign delivery records. | oracle/cap.rs runs unchanged against Rust and the integrated model. Eight comparisons include verdict, full observation and complete records. Wasm also checks the original Timer to Durable crossing for unchanged observation. |
| F4 general app | app.lsrk defines the app helpers. The join accepts an independent provider for selection, setup, initial state, durable keys, laws and proposals. State keys and recovery use the provider's keys. Writes and intents accept source spans and intents accept ordering keys. | oracle/echo.sh builds with oracle/echo.lsrk in place of fixtures.lsrk. The provider needs no engine edits. Eight trace and checkpoint results from the independent Rust Echo app match on all three arms and Wasm. See README.md for the contract. Rust integration still binds Model of Fixture. |
| F5 ownership | model_session retains the model in a K-managed live region. It stages one transaction, commits on success, and invalidates the session on consumption or close. The Rust adapter stores the opaque region and a test-only fault selector. It has no command log or observation cache. K issues and looks up capabilities. | oracle/loans.lsrk exercises use before open, double open, failed publication, retry, sequential writes, bad input, failed consumption, use after consumption and invalid press mode. Wasm compares 218 live sessions over 2,459 individual steps to the reference snapshots and traces. |
| F6 explorer | Rust exact-explore remains the driver and K supplies the subject and canonical search key. No explorer source lines count toward this port. | The two implementations reach 7,589 states over 45,652 transitions at depth three. Ten seeded 80-step walks run twice. The search keys use distinct byte encodings. Equal counts are finite evidence only. |
| F7 surviving edits | The oracle adds the witnesses below. The mutation runner now builds all twelve audit edits and three extra edits covering the new paths. | oracle/mutate.py requires each changed source to build with Lean and fail a Wasm comparison. Errors building the mutant or a Wasm trap fail the runner. The separate verdict mutation and 48 integrated fault cases remain. |
| F8 reproducibility | check.sh locates its own directory and uses the supplied trees, tools, target and cache. It hashes 27 reference inputs against the pinned manifest and records compiler and checker digests. The model object supplies the production entry points. The separate bridge exposes only model_encode. Only an explicitly selected Rust test fault dispatches to model_fault_session. | The standalone native and Wasm builds used a git archive with no Rust source supplied. The full run used the relocated archive, a fresh target and cache, and no lane variables. Both pins, tool hashes, Lean results, commands and counts are in evidence.json. The compiler revision comes from the pin file. The binary has no revision query. |
| F9 identity exhaustion | Plain restore uses the session's own saved durable state. K uses release wrapping for the namespace and ticket increments. Validation of external images still rejects a maximum session and zero next counters. | oracle/harvest.py adds the three top-of-range schedules. oracle/codec.rs checks the external counter boundary independently. Callers must still reserve distinct namespaces. |

### Mutation witnesses

| Edits | Inputs that distinguish them |
|---|---|
| A, D, G, J | Existing full queue, signed addition, inactive ancestor and source span vectors |
| B | Restore subscription slot 1 to −922337203685477581, issue work and deliver sequence 0 with value 0. The adjacent in-range value is also tested. |
| C | Decode an empty durable world with next ticket 0 and next operation 1. |
| E | Create three owners, adopt a checkpoint, then create visit 7. The first new owner has id 1. |
| F | MutationRefetch setup, two posted calls and Boot action 2. Inspect the second waited drain's request issue turn. |
| H, I, L | A leading zero in parent_instance, a duplicated file field and the unsupported reverse-solidus x41 string escape |
| K | Restore held send 5 and read 7. A longer case includes a second send 5 and reads on 5, 7 and 65535. |

The adapter still marshals typed Rust values into temporary K row layouts
for text output. Those layouts cross a trusted test boundary. They do
not carry the live engine between calls. Neither the typed marshaller
nor the Rust explorer is counted as library K. Only the coordinator can
award independent review credit.

## Round 2

The second review accepted all nine statuses and rungs. The two notes
in coverage.csv now state that the second app has rung 2 evidence only,
the adapter cannot bind a Rust App, and Serialize and Deserialize are
absent for all six types in the integrated crate. Concrete JSON is tested
at rung 2. The following findings supersede the first round's counts and
toolchain instructions.

### N1. Skipped extensions

Commit d22b3978b added the regressions before the fix. The old Wasm
module returned 48 on each of the 20 accepted examples. The report
printed four complete inputs and the beginning and expected hash of
a fifth. The test completes the fifth with the matching InstanceKey.
The other 15 are reconstructed examples of the described class. The
original byte strings were unavailable in this lane.

K now reads four hex digits for each skipped Unicode escape, including
in keys of ignored objects. Known fields and outer field names still
decode and validate Unicode scalar values. The reference in oracle/json.rs
compares output bytes or the owner hash, including 4794007116732076714
for the nested ignored extension. Invalid hex, incomplete escapes,
unescaped controls and isolated surrogates in decoded fields remain
refusals.

### N2. Toolchain

The old slice failed with E0463 for serde. Both Cargo builds now emit
JSON. The helper oracle/link.py reads the library and dependency paths
from those builds for slice, native, Echo and the integrated probe.
No release-directory convention or linker shim is required. The check
records both Rust tool versions, the declared K pin and both binary
digests before and after the run.

### N3. Accepted mutations

| Edit | New comparison |
|---|---|
| M1b | A RetiredReply capability goes to Counter after retirement, inactivation or pausing of owner 3. Wasm checks OwnerGone, OwnerInactive and OwnerPaused and unchanged observations. The two native runs compare records too. |
| M3 | The ignored number 1E5 in a Source must parse. |
| M4 | Overlap starts at the maximum next operation. The reference completes setup. The mutant must report a batch trap on that specific input. |
| M5 | The Source sequence contains tab, space, CR and LF. |

The runner builds all four and the prior 33. A compiler failure fails
the run. M4 alone has the explicit trap expectation. Every other edit
must fail an assertion. M1a and M2 were already refused by the review.

### N4. Identity exhaustion

Before correction, the maximum namespace caused an unwrap panic in
the adapter. Two additional Overlap vectors returned successful but
misordered observations. On consumption the adapter now reads K's
typed saved rows, leaving the checked external parser intact. Live
capabilities and requests use sorted insertion with replacement on an
equal key. Issuance still appends to the outbox. The held-work scan
tests earlier retained sends before releasing a new operation.

The identical Rust probe in oracle/cap.rs compares 52 lines, including
the 156-byte maximum-namespace result, all ten fixtures with either next
counter at the last two u64 values, and eleven direct deliveries. The
wrap schedules also compare complete observations, traces and images
on the K test arms and Wasm. This evidence covers consumption and map
order. The adapter still marshals RestoreFrom through the checked text
interface, including its restrictions on exhausted inputs.

### N5. Scope and mutation sampling

The round 2 adapter retained its 8,388,608-word retry limit and linear copy per
call. The Wasm carrier checks now include all three owner verdicts in
addition to the original Timer-to-Durable crossing.

I ran kmutate on every one of the 19 implementation files. The JSON
reader used 40 samples. Each other file used eight. The first corpus
was 57bd32d18. Engine, recovery and session used bfc24a051 after the
range fixes. Unchanged copies passed. Of 184 seeded edits, 145 were
refused, 39 survived and none timed out. Each survivor has a new
witness in [mutation-survivors.tsv](mutation-survivors.tsv). None was
waived as equivalent. This sample is separate from the fixed mutations
in check.sh and does not establish exhaustive fault coverage.

I rebuilt all 39 survivor edits on the updated sources and replayed
them against the expanded comparisons and private tests. Each failed
an assertion. For repeated operators the tool prints the line without
a column. The replay therefore covered all five equality sites on the
Unicode whitespace line and each comparison and disjunction on the
verdict line. Unmodified standalone builds passed with the Rust tree
unset, as did the unchanged mutation command in a disposable export.
