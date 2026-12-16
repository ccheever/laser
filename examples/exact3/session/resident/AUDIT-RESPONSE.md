# Resident audit response

This records the audit pass at 92847da247. The subsequent engine
registry work adds ten bindings, four targeted faults and three
standalone tests. REPORT.md and evidence.json give current counts.

The audit found one accepted K mutation, a quadratic index and gaps
in the integration checks. It reported no mismatching result on the
original K. The current evidence is for compiler 3214567e and Rust
fa6a2bcc. The actor remains partial.

## F1. Holder verdict order

The authorization harvest in oracle/reference.rs now varies several
fields in one claim. Against holder (7, 1, 1, 0, 1), claim (8, 1, 0, 0, 1)
produces WrongSession (5). Cases with a changed kind, generation or
both protect the remaining priorities. The original single-field
cases still reach OwnerGone (8), wrong kind (11) and the generation
check. Ten new answers bring the Rust tape to 141.

I exchanged the session and owner guards in an isolated copy of
auth.lsrk. Running `./check.sh sample` failed. The test JSON showed
176 passes and four failures in test_ses_resident_auth_98, _100,
_112 and _114. The regular check also runs the reordered guards as
seed 56 and compares a real State::authorize answer in
wrong_session_precedes_owner. oracle/adapter/probes.rs supplies the
exact five-field tuples independently of the engine fixture.

## F2. Ticket index cost

tickets.lsrk uses a compressed binary trie. Nonzero branch masks
strictly decrease on each path. Search, rank selection and each pass
of insert or erase visit at most 64 branches for a u64 ticket.
An update changes weights and links along the path. It never copies
the tail of the set. The allocator can still grow the arena. A row
holds a leaf and an independently reusable branch in 40 bytes.
Peak storage stays allocated across erasures and payload slots retain
their identity. Allocation failure or a new slot beyond u32 capacity
returns zero. The Rust bridge asserts on that refusal.

`./check.sh bench` inserts descending tickets and erases the lowest
half. It checks each returned slot and the complete ordered remainder
against BTreeSet. Times are single samples from bench.json on this Mac.

| Tickets | K ms | Rust ms |
|---:|---:|---:|
| 20,000 | 1.363 | 0.421 |
| 80,000 | 6.063 | 1.733 |

The bound follows from the masks. Machine load and hardware differ
from the review. oracle/index_tests.lsrk exercises a full-depth
path, reuse after emptying, capacity and rollback. A million generated
native iterations compare index and queue operations with Rust.

## F3. Dependence on K and exit status

The default `./check.sh` runs unfiltered stock and linked tests before
adding any negative controls. The following evidence is separate.

- oracle/adapter/witness.py checks call counts and a digest of the
  installed adapter. It reproduces the two call-preserving Rust
  substitutions and requires both to be rejected. A binding records
  a hit only after executing K successfully.
- The linked tests reached 40 of 41 entries. resize_and_read sends
  Op::Resize and reads row_gap through the live State. With the live
  checks, the observed set must exactly equal the 29 functions and
  12 owner operations. The gate runs before any direct test of a
  binding can supply a missing hit.
- Before any extra tests are installed, oracle/adapter/replay_cases.py
  reruns the original presentation and authorization tests with both
  faults. The first reports engine revision zero instead of the
  expected presentation. The second fails a lookup-count or verdict
  assertion. rung3.original_case_faults_refused records all four runs.
  The clean traces are isolated from these failing processes.
- oracle/adapter/cargo_controls.py temporarily adds tests to the
  scratch exact-session unit suite. It finds Cargo's test executable
  from its JSON messages and runs individual tests in fresh processes.
  For each binding it checks both a skipped call and a changed result
  after the real call. consume_drain checks State::holds by counting
  between events. consume_lookup checks membership after insertion.
  Ignoring the K answer defeats the perturbation and fails the gate.
  The other probes check the binding or owner directly.
- oracle/seeded.py builds the edited definition and affected callers
  for each selected case. Four seeds follow equivalent sites in the
  rewritten index. The 55 seeds and J each require a passing clean
  case and a failing changed case in wasm and the Cargo-built suite.
  These are targeted tests. They do not establish that the original
  unmodified suite alone kills all 56 mutations.
- oracle/results.py compares failure names with multiplicity, checks
  the suite totals, ignored counts, assigned test inventory and exit
  codes, and writes both sides of the comparison. A new failure makes
  the script exit unsuccessfully even if the failure count is unchanged.
  A separate check with a substituted failure name found the regression.
  Each test in a replayed file must also pass on both sides and reach
  a resident decision alone. A digest-only trace fails the check.
  Stock failures remain recorded. Exit zero means no new failures and
  successful controls. The integrated port has yet to pass rung 3.

## F4. Borrowed key invariant

ResidentPayloads::iter obtains both slot and key at the same rank from
K. Before yielding a borrowed Rust ticket it asserts equality with that
key. The payload_ticket control first iterates a real held capability,
then stores it under a different ticket. The second invocation must
fail with `held ticket differs from K index`.

## Reproduction and scope

The check accepts tool and tree locations from the environment. A
separate copy ran `./check.sh k-only` with the lane and Rust source
variables unset. All 180 cases passed on the three laser test arms
and wasm. The joined graph adds history, selection and a pending
engine request test. The vendored base files matched snapshot 007.

Only auth and tickets needed new automatic sweeps. The focused wasm
stage and full fallback used one job and at most 40 changes per file.
The two new sweeps refused 77 of 80 mutations. Across all ten modules
391 of 399 were refused. mutation-survivors.tsv explains the eight
equivalences, including three comparisons at an unrepresentable trie
reference. mutations/inputs.json binds the recorded results and inputs
to their hashes. See REPORT.md for the test inventory and BLOCKERS.md
for the remaining Rust dependencies and stock failures.
