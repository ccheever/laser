# Balanced lines

Vendor [shared/balance.lsrk](shared/balance.lsrk) for the public K search.
[EXPORTS.md](EXPORTS.md) describes the caller contract and the six-line
policy used by layout/corpus. The checks compile [a separate consumer](oracle/client.lsrk)
against that same file on native64 and wasm32.

The K search is a resumable request/reply machine. A caller supplies the
measurement function (for example, a shaper), the credit for this poll
and exclusive backing storage. No closure or reference survives the call.

| Exact3 text/balance | K | Owner |
|---|---|---|
| Balance | BalanceJob | One K job owns the greedy copy, two score rows, parents, cursors and remaining chunk. |
| Balance::new | balance_new, balance_wide | K validates opportunities, allocates regions from the supplied slices, copies greedy and seeds the first row. |
| search | balance_search | K constructs the same job for the checkpointed driver. |
| BalanceSearch::poll | balance_step | K charges transitions, requests a pair, accepts its answer once and publishes the result. An unanswered pair can be requested again. |
| Balance::poll | balance_step | The integration driver answers K's requests immediately with the Rust caller's closure. |
| select | balance_search, balance_step | The integration driver repeats polls with full credit until K publishes. |

The reader owns the result after Ready and releases its storage. A cancelled job
releases the entire exclusive loan, with no child resources. On a trap discard
all unpublished state and treat the charge as unknown. The original crate and layout
tests take the callback path. Its rung 3 evidence covers balance_step.
The synchronous helpers balance_poll and balance_select have **rung 2**
evidence only. A supplemental test calls them directly with prefix widths
and a row-major table. The adapter must preserve caller callback order
and therefore cannot substitute a precomputed table.

## Reproduce

Run from this directory or pass the path to check.sh from another directory.
Set LASER and LASER_LEAN_CHECK to the executables, CARGO_TARGET_DIR and
LASER_CACHE_DIR to writable build directories, and RUST_TREE to the
reference checkout. Use absolute paths. Cargo uses its offline cache and
the committed lockfiles. The K-only command needs no Rust tree or Cargo.
It uses the committed K vectors, Clang, a Wasm linker and Node.

```bash
bash check.sh k-only
bash check.sh
bash check.sh bench
```

The full check regenerates and byte-compares the recorded traces, then
updates [evidence.json](evidence.json). It records executable hashes and
the actual Rust toolchain. The declared pins come from EXACT3_PIN and K_PIN
(with LASER_PIN as a fallback). The stock and integration workspaces are separate. The
latter substitutes the [adapter](oracle/adapter/lib.rs) and appends the
original test module. The adapter has 163 Rust lines. Another 748 lines
of Rust handle recording, comparisons, allocation measurement and the
supplemental integration tests. All harness code is excluded from coverage.

The check also runs the adapter through an instrumented copy of the
generated bindings. The trace must include K construction, steps and a
wide skip. A control substitution calls the stock search and gets the
same result. The missing K calls must fail that run.

Only pass jobs returned by the constructor or the previous step, with
the same exclusive buffers and enough room for their initialized prefixes.
For n opportunities and m lines, active storage needs 2(n−m) f64 scores,
m + m(n−m) u32 words and m u32 results. Parent capacity can grow on
demand. Zero columns or a skipped search need just the copy and output.
All slices must fit u32. Status 0 publishes m ends, 1 needs more budget,
2 requests (start,end), 3 rejects input and 4 needs more space to
resume a step. Preserve initialized prefixes across retries. Status 5
requires a fresh constructor call. Status 6 refuses active searches whose
scores or parents cannot fit the ABI. The fallible adapter entry point
Balance::try_new exposes this limit. The original infallible API asserts
on such requests. Skipped searches with a count above u32 use balance_wide,
which validates and copies u64 endpoints without allocating score rows.
Supply updated remaining and spent after callback charges. Table measurements use row-major square storage.

### Checking the public answers

The probe after integration uses the same adapter source and a separate
copy of the bindings. It changes successful responses after K returns
and checks the exact effect on the public result. It then builds a
control per K-backed path that keeps the calls and substitutes the
stock answer. Each control must fail its own comparison. These builds
are separate from the unmodified integration suites.

### Repeating the mutation checks

The default check verifies oracle/sweep.json against the compiler pin
and SHA-256 hashes of the inputs, and checks the list of equivalent
edits. It replays the unchanged reference vectors on every run. To
refresh after changing the K or its vectors, run these commands in
the crate directory with the same environment and the already prepared
scratch workspace. Keep output outside the source tree.

```bash
source oracle/env.sh balance
mkdir -p "$d/samples"
kmutate "$PWD/shared/balance.lsrk" --root "$PWD" --max 40 --jobs 2 \
  --fast 'bash oracle/probe.sh vectors' --run 'bash oracle/probe.sh' \
  --out "$d/samples/balance.tsv" > "$d/samples/balance.log" 2>&1
(cd "$d" && python3 "$src/oracle/mutate.py" > retained.log)
python3 oracle/sweep.py --record "$d/samples" "$d/retained.log"
```

Use a fresh shell for check.sh. Inspect every survivor before recording.
The receipt writer verifies that each one has an explanation in
mutation-survivors.tsv. A change to shared inputs invalidates the
samples that depend on them.
