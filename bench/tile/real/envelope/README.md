# b2-envelope — why the layer envelope refuses real weights

Time-boxed spike (lane b2-envelope, Studio A, 2026-11-10 Pacific).
Deliverables: `ANATOMY.md`, `OPTIONS.md`, `REPORT.md`; prototype `tight.py`.

- `anatomy-instrumentation.patch`: print-only instrumentation applied to a
  scratch copy of `crates/laser-tile` (not to this tree) to decompose the
  unchanged bound stage by stage. `results/anatomy-existing.log` is its output on
  real layers 2–15 (`layer_export <fixture> <export> --check-existing`).
