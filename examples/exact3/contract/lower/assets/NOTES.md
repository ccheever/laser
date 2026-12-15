# Assembly

Use `base.txt` and `sources.txt` in the lead join. The group consumes
`cl_text`, `cl_put`, `cl_same` and `cl_decimal` from foundation. The
standalone join includes foundation/bytes once. Public calls are synchronous
projections of the shared generation. See [README](README.md) for the
storage and publication rules.

## For the lead

No shared record change. On integration commit 57ddbe47c and compiler
378c10b8, run this from `contract/lower` to reproduce the join failure.

```sh
PYTHONPATH=oracle python3 -B -c 'import groups; groups.assemble()'
```

The unique-path assertion in `oracle/groups.py` fails before compilation.
The following changes belong in the lead or the affected group.

* Keep `vendor_deps['term']` and remove the four `../plan/` entries from
  `term/base.txt`. They resolve to the same types, reader, code/layout and
  code/decode files. A lead-side alternative is to collect resolved paths
  in first-seen order before the assertion.
* Keep a single copy of `num/records`, `num/decimal` and `num/lib` in the
  shared prefix. The three copies from `params/vendor/num` have identical
  bytes. Include `num/writer`, `num/digits` and `num/text` once as well.
  Assets also needs `plan/types` and `plan/semantics/paths`. Our manifest
  leaves these injected modules to the aggregate. The standalone build
  uses the lead's vendor tree directly.
* Remove the nine asset paths from the checked-in parent `coverage.csv`.
  In `oracle/coverage.py`, replace the requirement for `current[path]` with
  an in-memory projection from the group ledger. Keep aggregate output in
  scratch. The parent currently has stale counts and statuses. Our ledger
  has the nine physical counts from `wc -l`, totaling 2,885.

The lead's six flagged route loops are outside the asset join. Both
vendor copies now use an unconditional loop with a guarded break.
The standalone manifest consumes base 005. Set `RUST_TREE` to the
reference checkout before invoking the aggregate group checks.

Graphics can call `cl_icons_named` with packed names and SF names, then
`cl_icons_form` for host text. Design calls `cl_assets_icon_commit`
after export callbacks. Lend names and cumulative byte ends from each
list separately. A false return discards the two private output lists.
