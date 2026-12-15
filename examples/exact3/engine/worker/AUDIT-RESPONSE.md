# Engine worker audit response

The independent review verified all five files at rung 3 with gaps in
the checks. It found no incorrect worker result on the original K.
The [coverage table](coverage.csv) keeps the implementation complete and
the four Rust test files replayed. The host still owns the engine and
typed payloads, backing memory, locking, I/O, callbacks, thread and
channel operations, panic capture and destruction. The [interface](README.md)
describes the split. There is no parser, serde path or platform math.

## F1. A lower queued revision must block a take

With AppKit enabled and capacity four, post two changed scrolls on the
same target at revisions 10 and 5. Start the first call and try to take
a revision while only the second call is queued. No take is permitted.
[The private test](oracle/private.lsrk) also checks 10 followed by 9, 10
and 11. Equality and advancement publish through sequence one. Changing
the target or disabling AppKit prevents that take.

I seeded the reviewer's six-word copy in place of the seven-word copy
in ew_next. It lost the active revision and failed the new direct test
on optimized native, ASan/UBSan and Pilot. The [observer](oracle/integration.py)
now also records the original AppKit test
`scroll_coalesce_keeps_a_different_batch_together`. The refreshed
[corpus](oracle/traces.json.z) includes its separate workers.
[The M6 control](oracle/faults.py) requires failures in both the direct
case and this Rust trace. The production scheduling rule stays unchanged.
The pinned scene/tables/scene.json and the Rust generated from it place
Observed::Scroll at 3, Phase::Changed at 1 and Phase::Completed at 3.
These match the constants in vendor/api/scene.lsrk.

## F2. Mutation depth and breadth

`./check.sh replay` joins the K in the copy it runs in. It can fail fast
on three-arm tests of the first 180 transitions per schedule, private
cases and capacity vectors. Passing them now requires a second build
and native comparison through the end of every committed schedule.
The long three-arm replay, Wasm, fresh observation and Cargo integration
run separately in the full check. They are not charged to each fault.

The [review controls](oracle/faults.py) reproduce all 16 supplied edits
(M1 through M14, M16 and M17). Each must fail a named K test. Separately,
the [mutation table](oracle/mutations.tsv) records kmutate executions by
file and seed. The full check exhausts capacity and samples state and
mailbox with three seeds of 40 trials each. Seeds can overlap. A kmutate
refusal means a nonzero replay exit, which can include a build failure.
A timeout or survivor fails this gate. These samples do not exhaust
arithmetic or literal changes.

## F3. Timing sensitivity

Rust test functions run serially in all configurations. Workers still
run on their own threads. The [observer](oracle/observe.rs) buffers
records for the timed reads and flushes at shutdown and on subsequent
rows, including detached workers. The emitted entry counters write to
disk at process exit. The original tests, deadlines and assertions are
unchanged. A failed suite stops the run.

Before buffering, the stock observer failed at tests.rs line 335 with
a maximum four-read batch of 6.439875 ms against 5 ms (44 passed, one
failed). The buffered run passed. The review also saw timing failures
on loaded Linux in both implementations. A scheduler pause can still
exceed an upstream wall-clock deadline.

## F4. Snapshot 006 and Unicode

Before refreshing base, the new U+0277 and U+A7DD case pair failed in
all three builds (106 of 107 passed). I replaced the old number and
text files and included the shared fields file from snapshot 006.
Only the scratch join resolves the fields import. The files on disk
are unchanged copies. [The identity check](oracle/identity.py) reports
all matching snapshots and requires the newest one and the committed
hashes. With no snapshot tree it uses the hashes alone.

[The scalar differential](oracle/scalars.rs) compares upper and lower
case for every Unicode scalar against the pinned Rust library, including
the 41 differences the reviewer found in the old table. All 2,224,128
mappings matched. The worker itself uses arrival validation, never case
conversion. The same check compares 1,050,020 clock readings through
ew_step, including signed zeros, infinities and both signs of NaN.

## F5. Runtime evidence at the compiled definitions

The adapter has no call markers. The first integration pass uses the
unaltered static library. A second pass [instruments the emitted C](oracle/calls.py)
at each of six K definitions, links the resulting archive and requires
identical suite totals. [Atomic bits](oracle/calls.h) record entry by
operation (0–30), dispatch stage (32–36), effect (37), external empty
(38), diagnostic (39), positive and zero capacity (40 and 41) and
internal empty during drain (42). Separating the two empty paths stops
an internal call from hiding a skipped adapter call. The worker must
hit all 42 entries. The dependent has its own process masks and must
initialize, execute, collect effects, clear output and check capacity.

A scratch Rust replacement answers URL, dispatch, effect, empty and
diagnostic calls and short-circuits zero capacity. All 41 default tests
still passed. Comparing with the default instrumented baseline exposed
missing IDs 28, 32–35, 37–39 and 41. The control requires exactly the
bypassed entries used in that configuration to disappear. Five separate
wrong answers must each fail a named running Rust test. Entry bits show
that code ran at least once. They cannot prove every caller used every
returned value.

## F6. Reproducibility and proof scope

[Evidence](evidence.json) records K_PIN, checks agreement with LASER_PIN
when provided, hashes the selected compiler and Lean checker, and records
rustc output, host, linker and the commands by rung. The pin comes from
the environment. The hashes identify the actual executables. Live
transition counts depend on scheduling. The committed input is fixed.
The dependent retained two ignored tests here and one in the Linux
review. Suite comparisons use stock results from the same host.

Verification requires successful verification and Lean certification.
The update 4 run verified 39 of 86 functions and approved 346 of 725
sites. Of 379 runtime checks, 193 belong to the worker and 186 to
dependencies. No whole-program proof or thread-lifetime proof is claimed.

## F7. WebAssembly linker discovery

The [linker selection](oracle/identity.py) accepts WASM_LD, otherwise
tries the actual rust-lld in the selected Rust sysroot and then system
wasm-ld names. Scratch links provide both unversioned and Clang-major
spellings. A separate isolated copy with all Rust source removed,
RUST_TREE unset and no wasm-ld on PATH passed `./check.sh k` with the
bundled LLD 23.1.5. Both the 111 short and 206 long tests passed in
three-arm replay and on Wasm. This reproduction was on macOS arm64.
The Linux x86-64 review predates these changes.
