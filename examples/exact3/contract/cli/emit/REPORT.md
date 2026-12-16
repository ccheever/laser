# Contract CLI emit

The TypeScript writer uses the lead’s shared K nodes for both Plan
summaries and checked types. The [lead’s notes](../LEAD-NOTES.md)
confirm that src/typescript.rs was already complete at rung 2.
No row changed status. All three assigned source files are complete
in the experimental port. Keep shipping Rust.

## Highest evidence rung

| Rung | Files | Brief lines | Scope |
|---|---:|---:|---|
| 0 | 1 | 190 | Three compiler and runner tests with no writer call |
| 1 | 0 | 0 | No build-only rows |
| 2 | 5 | 2362 | Three complete sources, one replayed test file, one partial test file |
| 3 | 0 | 0 | Full integration gate blocked |
| 4 | 0 | 0 | Reserved for the coordinator |
| Total | 6 | 2552 | 1653 source and 899 test lines |

The totals use the brief’s line counts. Rung 2 includes the entire partial test row.
The shared module supplies both node constructors, storage and lookup.
K assigns child IDs, selects aliases, hides tagged field names, tracks
pending requests and publishes first-use order even on a later refusal.
The Rust owner supplies shape and alias data, original labels and
opaque child handles. The scratch adapter converts those arguments
and returns the K result. See [the handoff](NOTES.md).

All six rust_shapes cases have replays. Of twelve TypeScript cases,
eight writer cases have isolated vectors, one checks both static
documents and one checks the ordered compiler refusal. Both CLI
cases exercise the writer but still use Rust for arguments, --check,
publication and build. That file remains partial. The three cases in
typescript_refusals.rs still need the compiler and runner.
See [coverage](coverage.csv) and [blockers](BLOCKERS.md).

## Evidence

The [audit response](AUDIT-RESPONSE.md) covers F1 through F7. I reproduced
the old writer's eight incorrect refusals using the pinned Rust oracle.
K now checks the source result before its arguments and completes the
refusal before any declaration can be written. The ordered byte trie
in [index.lsrk](index.lsrk) replaces sorted-array insertion.

The compiler was 3214567e49a7c269f30b969994aa3e2fde1541a2, Exact3
fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f and rustc 1.100.1. Native and
Wasm built with Lean and RUST_TREE unset. Each reported 1,745 approved
sites and 934 runtime checks. All seven base files match snapshot 007.

The Rust harvest passed 22 tests and regenerated all 90 pinned vectors.
With the 43 diagnostic fixtures that makes 133 whole answers, including
74 refusals. Native and Wasm matched with exact output capacity and
rejected the one-byte shortage. Optimized native, ASan/UBSan and Pilot
each passed 214 tests without fuel exhaustion. The Unicode table, nine
field spellings and one million pairs of generated names matched Rust.
The [driver model](oracle/driver.rs) matched one million generated
histories, overlays, graph leases and batches. Wasm also checked each
new export with distinct field IDs.

The writer sweep matched all six million calls on one million generated
plans. This includes 24,391 refusals on the default Rust entry and
426,830 on the options entry. Of the latter, 182,920 exercised the
anonymous-record error missed in the prior audit.

The fresh mutation sweep covered editor.lsrk and summary.lsrk.
The tests rejected all 20 sampled changes without timeouts and all
12 directed changes. The first Plan classifier fault removed the
last use of an import and failed to compile with LSR0202. The revised
seed changes only Plan strings and failed 11 tests. The synthetic
test bridge also initially exposed a private trait (E0446). Both
test-only types now have crate visibility. See [the diagnostics and
corrections](research.md#shared-typescript-nodes).

The [trials](mutation-results.tsv) retain 140 older samples for files
whose [source hashes](mutation-pins.json) are unchanged. Of these,
130 used 335a4d45 and ten used 3214567e. They include 137 recorded
refusals and [three equivalent changes](mutation-survivors.tsv).
The current [evidence](evidence.json) counts only the new sweep.

## Integration

The full check exited 1. Stock and adapted Rust each passed 2,295
tests, ignored two and failed the same 116 by name. All 21 assigned
tests and 19 dependent exact-agent-mcp tests passed on both builds.
Both ran with test opt-level 1 for four packages after a previous
stock stack overflow. No adapter-only failure appeared. The failed
targets were compile_cost, it, llp1248_wave1, pages, ported and vnext.
The [archive](oracle/suite-output.txt.gz) contains both unmodified
test runs and their supplementary runtime probes.

All 4,039 live returns or batches matched. The comparison rejected
4,039 skipped calls supplied with the correct answer and 4,039 changed
answers supplied after observing a real K call. The probes covered
one million generated cases each for the checked type owner, generic
editor, parameter names and design input. The [checked owner
probe](oracle/checked_live.rs) includes tagged enums, colliding
aliases and unsupported types.

The offline repository gate exceeded its 60-second budget while
running the budget regression tests. Its four commands passed
separately. All seven budget categories, 22 regression tests and
issue formatting passed. The reference check validated 2,305
references in 337 LLP documents. The combined command reported

    caps tests: spawnSync /opt/homebrew/Cellar/node@24/24.21.0_1/bin/node ETIMEDOUT
    issues: spawnSync /opt/homebrew/Cellar/node@24/24.21.0_1/bin/node ETIMEDOUT
    LLP references and metadata: spawnSync python3 ETIMEDOUT
    Gate exceeded its 60-second budget.
    4 check(s) failed in 60.19s.

An earlier handoff's npm notifier made an unrequested registry
metadata request outside the lane's allowance. It installed no
packages. This pass disabled the notifier and used offline mode.

## Cost and decision

The [benchmark](bench.json) compares the private checked callback
and printer with the original Rust bodies. The checked tagged record
took 4.29 times the Rust time integrated (95% interval 3.79–4.58)
and 5.21 times in the section (4.59–5.70). The process peaked at
4,374,528 bytes across both arms. The section uses a prebuilt alias
map. The integrated test constructs it for each call.

The other integrated ratios were 2.02 for Post bindings, 2.35 for
Upload and 2.00 for TypeScript. The TypeScript writer section alone
took 0.97 times the Rust time (0.94–0.98). The timer snapshot was
inconclusive at 0.92 (0.79–1.15). These processes peaked between
8,732,672 and 9,977,856 bytes. The 4,000-shape case took 6.84 ms
in the K section and 24.98 ms integrated. Scale and stress shared
a process peaking at 153,288,704 bytes. See [research](research.md)
for paired measurements, uncertainty and profiling priorities.
The integration and performance gates remain open. The lane brief
excludes independent reviewers.
