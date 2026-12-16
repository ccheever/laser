# Property observations

Run `./check.sh` here for the differential and `../check.sh properties`
for the joined build with original tests. The parent inventory lists
the remaining public entry points.

* `Step::new` uses `dt_property_step` to collect complete action triples
  as line and byte ranges and to classify a step. `input` projects bit 4.
  `clock` uses `dt_property_clock` to decide if a landing belongs to an
  earlier input. `number` reuses `dt_script_number` from scripts.
* `action_of` uses `dt_property_action` even for a two-word line which
  is too short to publish a full triple.
* `Suggestions::observe` uses `dt_suggest_frame`. Decision 1 pairs the
  previous configuration and landing, 2 the previous and current clock
  step. Decision 0 skips the frame.

The caller retains line storage until the borrowed Step drops. Rust
retains property syntax, observation JSON, judgments, history, writer
sets, suggestion formatting, suppression and predicate evaluation.
The four adapters use 35 Rust lines, the harness 91 Rust, 110 Python,
19 K and 12 shell lines. The shared runner, sweeps and reply controls add 341 Python lines.
