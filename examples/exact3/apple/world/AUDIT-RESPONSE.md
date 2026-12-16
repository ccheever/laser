# Second independent audit of Apple world

The reviewer confirmed the four complete source files at rung 2.
The three partial source files, five replayed tests and three partial
tests keep their classifications. No K answer differed from Rust in the
reviewer's 102 edge cases or ten million generated comparisons. The
reviewer's ten K faults were all refused. The accepted fault was in a
handwritten Rust caller.

The Linux review covered revision 31a620780c. Its unmodified and
integrated Apple suites each passed 62/62 and the conditional build
passed 59/59. Chronobounce passed 5/6 without a usable GPU. Those are
the reviewer's observations. The [current results](REPORT.md) and
[evidence](evidence.json) are from macOS arm64 on compiler 3214567e.
The earlier response remains in the history at a0655ea917.

## F1. Cargo paths through a symlink

Both repeat drivers now use [one resolver](oracle/paths.py). It resolves
the logged executable and the target, checks the file and expected
binary name and rejects a canonical path outside the target. The
[regression test](oracle/regressions.py) accepts the target through a
symlink and refuses a symlink inside that target pointing out of it.
The full run used a clean checkout with CARGO_TARGET_DIR set to a
directory symlink. No profile or deps directory is assumed.

## F2. Mutation evidence on the current pin

[Survey reuse](oracle/survey.py) requires the current K_PIN in the
stamp and in the result. The digest includes the implementation,
shared types, focused replay, original vectors and answers, survivor
notes, harness sources and vendor inventory. A changed pin invalidates
the entry. In a scratch check with the process launcher intercepted,
all 17 current entries were reused. Changing only the environment pin
requested kmutate at the first file. No survey in this snapshot relies
on compiler 9d7587d8.

- The independent rerun on 3214567e confirmed clocks 36/40, store
  39/40, host 38/40 and rendered 40/40 refused. Those four entries
  identify their provenance in the evidence.
- I reran controls, envelope, ffi, fixture, hosted, lib, scene and
  session on 3214567e. The fast stage replays the affected tests,
  followed by the whole joined suite for any survivor. The eight
  sweeps refused 305/313 with no timeouts or unexplained survivors.
- History, keys, retry and wake already had results for this compiler.
  For retained entries I checked that both the full join and focused
  test selections were unchanged after the declaration fix below.

The later assembly module refused all 40 of its seeded faults.
The complete list of equivalent faults is in
[mutation-survivors.tsv](mutation-survivors.tsv). Each sweep uses seed
17, at most 40 faults and two jobs. The full command checks the stamps.

## F3. Anchor publication precedes frame accounting

The reviewer observed one failure in 80 traced trials. The guest can
publish anchors in frame() before the executor reports Picture. The
default Rust suites still run the original files byte for byte. For
[isolated repeats](oracle/anchors.py) only, the driver builds two scratch
copies of world_host.rs. It inserts a bounded wait using the test's own
until helper before the original frame_count assertion. A timeout fails
the trial. Removing this one line must recover the pinned source.
All three arms still run 20 times and every traced trial must record
a hit. [The trial log](oracle/anchors.json) records the added line,
build commands, source digest and every outcome.

## F4. A successful call could conceal a discarded result

[Consumer checks](oracle/consumers.py) inventory the K calls in all
seven prepared modules. Each site gets independent ordinary and
perturbed answers selected by an unknown byte. For four state setters
the perturbation applies to the edited record. A second selection feeds
a deliberately discarded result. In optimized Rust IR, a live change
must still load its selector and the discarded control must disappear.
The check excludes the probe functions themselves, checks the inventory
against [platform assignments](oracle/consumer-sites.tsv) and enables
two-contact and applicable snapshot code. This tests data dependence.
It cannot establish the external effect of every field on every branch.

[Runtime probes](oracle/influence.py) additionally run the same callers
against ordinary and changed native archives. New cases cover FIFO
refusals, timed waits, cue capacity, refresh and publication. The
surface fixture uses the actual refresh_surface and record bodies.
The close adapter now explicitly executes the requested wake release.

Before adding assembly I seeded the reviewer's exact bypass in a scratch adapter, retaining
the aw_cues call and using 32usize.saturating_sub(queue.len()) instead.
The optimized check lost only rendered_aw_cues_1 among the 165 Apple
sites. The ordinary archive passed 16/16. The changed archive passed
15/16 and the cue test failed with 32 instead of 1. Both controls
therefore rejected the bypass. The subsequent assembly work adds
one live site and two runtime probes for EXAW and panic messages.
Generated binding controls run separately.

## Additional observations

- The join and fault selection share a declaration reader. Its test
  requires base_inverse to retain the final return after a blank line.
- [Resume results](oracle/resume.json) are the source for the current
  M4 counts in the report. There is no promotion on a matched failure.
  The summary distinguishes reference parity from strict success.
  It checks completed suites, test names with multiplicities, missing K
  calls and new failures, including the dependent. Isolated M4 failures
  require a corresponding stock diagnostic. Every anchor trial must pass.
- Snapshot 007 matches all six vendored base files. No refresh was
  listed for this crate. The standalone Wasm run used the committed K
  with both Rust tree variables unset.
