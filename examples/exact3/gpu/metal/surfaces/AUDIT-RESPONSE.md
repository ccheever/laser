# Metal surfaces audit response

The audit covered integration revision `31a620780c`. The paired check
uses a clean local clone of `060965904f` with the Metal subtree and
published base snapshots, separate empty build and compiler caches,
an explicit `RUST_TREE`, and no `LANE_ROOT`. The K compiler reports
`3214567e49a7`, Exact3 is `fa6a2bcc0b30` and rustc is 1.100.1 on
Darwin arm64. [Evidence](evidence.json) records commands and results.

## 1. An incompatible held update passed M7

[The held-update test](oracle/held.rs) attaches an 8×8 layer, gets
an actual drawable and puts it in the executor slot. It calls
`MetalSurface::fits_pending` directly. The held drawable fits 8×8,
fails at 9×8 and 8×9, and fails at either zero dimension. A held
update without a drawable has different behavior. It accepts 9×8.
The test also checks the empty slot before and after the loan.

`oracle/integrate.py` adds this test to the stock and joined scratch
crates separately and restores the original source before running the
suites. Both passed. The joined control that discards the second K
result only when there is a pending update failed at
`held width differs`. The portable guard also made the reviewer's
exact change in a private copy of `shared/gm_surface.lsrk`.
`test_gm_surfaces_fits_pending` refused M7. It includes a mismatching
pending result even when the requested extent equals the stored one.

## 2. One pacing object survived detach

The reviewer recorded 246 Metal passes, one failure and five ignored
in the joined crate. Stock passed 247. I kept the upstream test,
20 iterations and 50 ms stop deadline. The driver sets two
libtest workers on both copies and also runs the exact
`pacing_tests::stopping_joins_the_pacing_thread` case in each copy.
It records both outcomes and load averages under `rung3.detach`.
Both exact runs passed. All ordinary Metal tests still run with
`--no-fail-fast`. A failure unique to the joined suite stays fatal
after the independent checks have run.

The probe counts weakly observed pacing state, a pending drawable
and the display link. A count of one cannot identify which remained.
A missed scheduling deadline is plausible. The audit supplied no
trace identifying the remaining object, so the cause is unconfirmed.

## 3. A resize changing just one side

`test_gm_surfaces_resize_misses` starts at 4×3 with four misses,
retains that budget on the same extent and clears it on 5×3. It
then sets 255 misses and changes only height to reach 5×4. The
`slots-replay` stage covers these cases. The fast guard rejected the
actual M6 change from `or` to `and` in the copied provider. The
result is independent of display timing or the host lifecycle test.

## 4. The earlier driver could supply a mutation hash

`oracle/sweeps.py` now hashes the current Metal group driver directly.
There is no old-driver substitution. A stale key stops the check.
For each changed graph the fast stage builds the fixed K replay as
Wasm and executes it in Node. The fallback runs the file's three-arm
replay and, where applicable, native bounds or generated checks.
The surface, slot and action samples each used seed 1, two jobs and
40 faults. The unchanged view sample retains its verified hash.

| Sample | Initial refusals | Additional refusals | Equivalent |
|---|---:|---:|---:|
| Surface | 40 | 0 | 0 |
| View, retained | 40 | 0 | 0 |
| Slots | 38 | 1 | 1 |
| Actions | 40 | 0 | 0 |

The tightened source bound at line 33 now fails the new paced-source
test at source 2. The listening flag at line 67 is ignored on tag 1.
Only the pipeline branch reads it. The [classification](mutation-survivors.tsv)
and `oracle/slot_controls.py` cover these two cases and retain the
earlier controls. The positive bounds probe runs each time.

A separate replay rechecked all 34 surface seeds against the expanded
Rust vectors. `oracle/seeded.json` names the first failing test for
each and retains the ten unchanged view results. The two behavioral
mutations of the shared provider run on every check.

## 5. Format, extent and acquisition coverage

The Rust harness checks all 16 variant names and discriminants against
the device source, and exercises each through attachment and presentation.
The existing 470 fragment vectors are retained. The additions are
120 extent cases at maxima 0, 1, 8192, 16384 and u32::MAX, 256 attachment
cases, 1,152 presentation cases and 60 acquisition cases. The last
group includes dimensions offset by 2^32, usize::MAX and counters
0, 4, 5, 200, 254 and 255. Both hosted and raw layers are included.
The expanded 2,058-case replay passed all 234 of its tests on Pilot,
optimized native and ASan/UBSan. Including selector and public probes,
the total is 2,130 Rust observations and 268 K tests. The separate
million-input native comparison also passed.

## 6. Two extra arena failure paths

`gm_surfaces_texture` now checks the descriptor on the borrowed
GmObject after the shared directory resolves the key. `gm_surfaces_pick`
reads the borrowed GmPending directly. Neither allocates. The texture
adapter no longer returns the invented storage error, and pick has
no allocation path to return 4. Slot tests cover missing, staged,
live, wrong key, wrong data and the three source tags with and
without an update. The owner still keeps the SDK retain.

## 7. Device-loss events and immediate loss at teardown

The reviewer saw four extra threads in the event case and at least
six threads against a baseline of five at teardown. Stock subsequently
passed. The old unconditional success note has been removed.
The driver runs both stock and joined live suites on every Apple
check, retaining all the named failures, event and teardown counts
and both start and end loads. A failed case unique to joined K
still fails the check. Each build uses upstream's two-second
weak-object check, event thread allowance, and 30-second teardown
window. No retry replaces a result.

I discarded a preliminary comparison after finding that Cargo reused
the same pathname across the stock and overlaid source trees. The
second build took 0.29 seconds and its live executable contained
zero K surface symbols. Both outputs were from stock. The final
driver uses separate Cargo target directories. It runs `nm` on
the executable Cargo reports for each exact detach and live test.
A stock arm with any K surface definitions or a joined arm missing
the extent, drawable pick, reservation or stop functions fails the
check. It records the SHA-256 hashes and requires distinct live
binaries. No thread threshold or timeout has changed.

The joined run completed with zero failures. The stock control also finished with zero failures. The two deliberately faulty event cases were refused on both builds.

Stock ran at one-minute load averages of 76.0 at the start and 78.6 at the end.

```text
cycles lost device: 200; threads 9 after the first, 9 at the end; device bytes 2768896, 2768896
teardown a device lost at once: 200 cycles; threads back to the first cycle's 7 after 5.277636709s
pacing: 0 failures
```

Joined ran at one-minute load averages of 78.6 at the start and 102.9 at the end.

```text
cycles lost device: 200; threads 7 after the first, 9 at the end; device bytes 2768896, 2768896
teardown a device lost at once: 200 cycles; threads back to the first cycle's 5 after 5.255932583s
pacing: 0 failures
```

The stop request sequence still signals the link, enables the timeout,
waits up to STOP_WAIT and settles the reported state. The native owner
joins on a reported detach or a finished thread. The event test samples
the entire process with ps, including system workers. Its weak-object
probe observes a narrower set of resources. The two-second weak probe
can pass while total thread counts remain high. The runs were sequential
on a shared machine. They cannot identify the extra threads from the
audit or establish a load-independent fix.

The final executable checks found the following surface definitions.

| Executable | Definitions | SHA-256 |
|---|---:|---|
| Stock detach | 0 | `f64b8ff007b365b7328d66cc9c6d7ee311c383a57062676428d796435a9ee26e` |
| Joined detach | 46 | `9fb0a616d0094e5d6f41e2bd8e50c97c12c266efd195028477b8603aa8e67206` |
| Stock live | 0 | `d1c75715d4d03d8e4cbdbf0c8f0ad7af55c79b9ad66cb3f4f3fae25bd4449062` |
| Joined live | 51 | `4eccd21295fae0655cefd5cb502ca9f23765f70852e449482024ad4b1a7aab20` |

## Scope after the audit

The three source rows remain partial. The settings and error decisions
move through K, but the host owns the callback lifetime, weak handoff,
thread-local recovery and shared native queues. [Coverage](coverage.csv)
keeps one row per pinned path. [Research](research.md) records the first
clean checkout failure and the change to the test worker count.
