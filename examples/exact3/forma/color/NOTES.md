# Color, icons and parameter layout

Run `./color/check.sh` to build the combined production archive,
re-harvest the Rust vectors and run the replay, mutation, Wasm and
integration checks. The group scripts operate on the original tests.
`./color/check.sh audit` runs a separate sample of up to 40 faults
per implementation file. See the [ledger](coverage.csv) for the scope
of the latest result.

| API | Entry and ownership |
|---|---|
| Icon sources, placement, aliasing, validation | `forma_icons` operations 0 through 3. K validates source spelling and order, resolves aliases with path compression, and publishes valid icons followed by ordered diagnostics. A resolved alias borrows the origin's value location. |
| Parameter lookup | `forma_params_index` owns the full, short, identity and sharing maps over a single immutable packet. `forma_param_lookup` returns a row number or an unknown or ambiguous sentinel. `forma_params_called` sorts unique borrowed identities. |
| Defaults and overrides | `forma_params_laid` chooses package rows, synthesizes token names, scopes parameter references, obtains the current design default and selects the first override. Whole rows and conditional lists are returned by index. The adapter restores their Rust types and forwards icon aliasing to K. |
| Color values | `forma_color_view` operations 10–16 construct a legacy half, project its full-precision channels, print CSS, clip, select a side and render a complete folded value. |
| Folding | `forma_color` takes a preorder item tape. K owns the frame stack, child results, numeric reductions, weight normalization, host fallback and error paths. Request 10 asks Names for one binding, 11 requests a reference guard and 13 releases it. The callback prefix survives a short buffer retry. The Rust adapter holds guard objects while bound.rs remains with the check group. |

A half stores the legacy RGB word and alpha separately from its original
channels. The parser and conversions use the same vendor
declarations on every build. In particular, the default platform.lsrk
uses numeric min and max for equal operands. The alternative x86-64
data bit was tested separately on the 1,994-row snapshot. That probe
passed all 44 tests but does not establish parity on x86-64 hardware.
The files are copies of the exact-color K tree at 177a80bac. The older selection remains in
use for the standalone values build, whose hash is checked separately.
Rust exact-color calls the pinned libm crate.

An empty parameter packet is eight zero counts. The public line constant
matches `FORMA_PARAM_LINE`. The source-level record declarations stay in
the shared file. The flat ABI lends storage and keeps its offsets relative
to the current call. No adapter keeps a pointer into a released loan.
