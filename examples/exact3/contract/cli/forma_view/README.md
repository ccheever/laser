# Forma design views

This is the forma_view group of [the CLI plan](../PLAN.md). The table follows the interface drafted before implementation.
[Coverage](coverage.csv) describes the remaining Rust work. The four Rust modules are private to the
binary. No exported library item is added to Contract.

| Rust module | Rust item | K entry | Owner |
|---|---|---|---|
| forma_answers | temp_name | cli_fv_temp_name | Stateless byte predicate |
| | no_token | cli_fv_no_token | View checks folded icon names and writes the refusal |
| | diagnostic | cli_fv_diagnostic | View writes one diagnostic |
| | located | cli_fv_relocate | K expands names, unbands package lines and selects the declaring file and default span |
| | refused | cli_fv_refused | View preserves diagnostic order |
| | modes_of | cli_fv_modes_of | View decodes a mixed-radix tuple and publishes axis values |
| forma_base | Server::describe | cli_describe | K writes metadata, pairs, base rows and diagnostic fields. Server owns IR, targets and collection |
| | Server::resolve | cli_fv_resolve | K checks shape, count and byte credit and evaluates columns. Rust owns answer order and tuple assembly |
| | Server::explain | cli_explain | View owns branch selection, transitive base discovery and per-tuple base arrays |
| forma_explain | draws | cli_fv_draws | Lowerer delivers target choices, view owns map |
| | icon | cli_fv_icon | K selects icon and param rows, then chooses declared, written and folded sources |
| | param | cli_fv_param | View selects source span, component and setting |
| | icon_uses | cli_fv_icon_uses | K owns alias closure, output fields and error messages. Driver supplies compilation and use sites |
| forma_packages | listed | cli_fv_listed | View hashes design bytes and lists packages |
| | packaged | cli_fv_packaged | View selects optional paths |
| | assets | cli_fv_assets | K selects paths, orders owners and computes the digest. The host calls read_confined |
| | watched | cli_fv_watched | K sorts and deduplicates candidates. Rust selects directories |
| | read_only | cli_fv_read_only (pending) | Rust still performs the traversal and judgement |
| | about | cli_fv_about | View selects first owner and defining file |
| | fields | cli_fv_fields | View projects owner, identity and optional shadowed value |
| | mark | cli_fv_mark | View labels matching token and icon rows |
| | package_value | cli_package_value | View projects the shadowed declaration and its conditions |
| | ops | cli_fv_ops | View tracks ownership across the edit sequence |

The server retains the snapshot, graph, app parameters and fold. All
views borrow these synchronously. Each writer owns its cursor and
scratch through return. The caller lends initialized storage and
publishes only the returned prefix. A negative length discards the
attempt under the shared writer convention. The caller releases all
loans, including on failure. A trap discards the entire attempt.
Rust owns OS handles, effect order and read errors until the server
and graph providers join. This is a partial implementation.

## Calling the views

Join the files in [source order](sources.txt). For the additional
`cli_fv_tuples` entry follow [the tuple join](oracle/tuple_test.py).
The trace starts with the query name, tuple count and token count.
Each token has its name, choice count, read count, choice indices
and reads. Each read has the edge count, base count, token indices
and bare names. A separate axes packet uses the modes format. Use the temporary-name
predicate for a UTF-8 name. For a writer call
`cli_fv_write(op, arg, s, edit dst)`. This entry checks the directory
and validates UTF-8. The other functions take already typed loans.
`s` begins with a little-endian u32 field count, then that many pairs
of u32 words. A pair gives an absolute byte offset and length into a
contiguous text tail. Offset zero gives a u32 value in the second
word. Pair (1, 0) means absent. Asset bytes use packed u32 words.
The synchronous loan has no persistent row IDs or retained pointers.
Some fields contain trusted serialized JSON from other queries. This
internal protocol assumes the types and subquery outputs in
[the packer](oracle/adapter/fv.rs). It is unsuitable for untrusted
wire input. The server still parses that input.

| Operations | Work | Argument |
|---|---|---|
| 1–4 | Missing token, located or plain diagnostic, refusal, modes | Tuple for 4 |
| 5–10 | Listings, optional paths, owner, shadowed value, row annotation, fields | Paths for 6 and ownership for 10 |
| 11–12 | Param and icon targets | Zero |
| 13–16 | Length columns, base row, branch and dependency walk | Tuple for 15 |
| 17–19 | Batch limits, explanation body and description metadata | Answer bytes for 17 with an empty directory |
| 20–22 | Override decisions, icon details and aliases | Restore flag for 20 |
| 23–24 | Shadow columns and token pairs | Single-shadow flag for 23 |
| 25–26 | Watch lists and asset digest | Zero |

A nonnegative i64 publishes that many bytes. Discard output on -1
(short destination), -2 (invalid shape) or -3 (capacity failure).
The adapter doubles a short buffer and retries the pure writer. It
parses JSON only after success. Growth of the host buffer and the
adapter's conversion to serde_json::Value remain outside K.

### Additional entries

[The join instructions](NOTES.md) cover the entry points outside the
original dispatch. These have separate signatures and checks.

| K entry | Inputs | Result |
|---|---|---|
| cli_fv_tuples | Indexed read graph and axes | Both sides and modes for every tuple |
| cli_fv_asset_plan | Package, owner, and native path components | Ordered host read requests |
| cli_fv_icon_query | Operation 29 with names, or 30 with site results | Selection indices, a response or a refusal |
| cli_fv_relocate | Diagnostic, file, package and param rows | Diagnostic at its authoring site |

The test installer also joins the published Forma parser and scale
table lookup. Their scratch exports are for integrated case replay.
The extra files are absent from the dispatch-only mutation samples.

## Reproduction

Run from this directory with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR, K_PIN, EXACT3_PIN, RUSTUP_TOOLCHAIN and RUST_TREE
set to the port environment. Cargo runs offline and locked. Use
`./check.sh` to write [evidence](evidence.json). It runs Lean for native
and Wasm, compares the release oracle with committed vectors, runs
optimized native, checked native, Pilot and Node Wasm, checks private
boundaries, and compares both test builds in an isolated Cargo tree.
A difference in failure names, aborts, targets or totals exits 2.
Matching stock failures leave rung 3 open. Each assigned test also
has to reach a native view, a design parse or a scale lookup.
The trace replays each captured design and scale name against stock
Rust and compares the complete parsed value or row index. The design
and scale implementations come from the Forma and style groups.
The CLI group claims no source lines from those providers.
The two full logs and their follow-up logs live in
`$CARGO_TARGET_DIR/forma_view`. Each assigned case also runs alone.

* `./check.sh --k-only` uses the committed vectors without a Rust tree.
* `./check.sh --vectors-only` rebuilds and compares the oracle. Use
  `./check.sh record` only to regenerate reference vectors intentionally.
* `./check.sh design 2000` runs the reduced release comparisons for
  all generated families except the original fixed filename stress.
* `./check.sh bench` measures temporary filename recognition over the
  same repeated input and records five pairs in [baseline.json](baseline.json).
* The default check verifies cached mutation fingerprints. Stale
  inputs require resampling only the affected implementations. The
  pin and input digests appear in the inputs.json files listed in
  evidence.json under rung2.mutations. The
  saved samples test Wasm against the assigned packet subset. See
  [the ledger](mutation-survivors.tsv) for follow-up tests and gaps.

The 1,938 local K lines exclude vendor code. The differential and
integration harness has 3,082 lines including the mutation runner,
probes and Node driver. The adapter has 999 lines including its
scratch installer. These counts exclude generated bindings, test
data and check.sh. No harness lines count toward coverage.
