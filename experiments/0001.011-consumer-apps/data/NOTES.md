# Nullable profile boundary experiment

[observed] This is executable TypeScript research, not Laser implementation. Two
arms share a form representation, JSON object decoder, SQLite storage adapter,
and independent fixture oracle. `manual.ts` declares command/public shapes and
validators by hand. `descriptor.ts` derives those shapes and validation/public
projection from field descriptors. Each arm independently implements its
request handler, authoritative validator, persistence command, public response,
and client response decoding. Neither uses `any` or an installed framework.

[observed] Execute from any working directory with Node 24 and the existing
TypeScript **7.0.2** package; the supplied compiler path must identify that
package's `lib/tsc.js`. No install is necessary:

```sh
node data/run.mjs --out /unique/path/data-run --tsc /existing/typescript/lib/tsc.js
```

[observed] The runner also accepts `TS_COMPILER` instead of `--tsc`. It refuses
an existing output directory, records compiler commands/PIDs/exits, retains
compiler diagnostics and every case observation/failure in `report.json`, and
returns nonzero for a baseline, compiler, oracle-integrity, or undetected-control
failure. Expected failures caused by broken controls are retained as evidence,
not counted as baseline success. Each compiler check is a separate process.

[observed] `oracle.json` and its SHA-256 were written before either arm. Expected
values are literal fixture data, independent of implementations; the runner
verifies that frozen hash. The common table has 25 scenarios: old storage
migration; omitted/set/clear; old writer preserving the new value; old readers
ignoring the new public key; raw form untouched/set/clear/invalid; private and
unknown keys; invalid JSON/types; atomic rejection; and rejection after success.
Every success checks both the decoded client value and exact serialized public
keys. Final SQLite rows and preservation of both private fields are checked in
every scenario. Form text becomes an untrusted JSON request, never a branded
validated command; authoritative server validation must succeed before writing.

[observed] Local correctness on Node v24.21.0 / TypeScript 7.0.2 is retained in
`raw-local/run-01/report.json`: **50/50 baseline arm/scenario executions passed**;
one strict positive compilation and six intentional-negative compilations
passed; omission/null conflation, private wire leakage, and invalid input
acceptance controls were each detected on both arms. Controls execute the same
25-case oracle for each arm (150 additional executions). Negative fixtures
contain real invalid programs, with expected TS2322/TS2353 compiler diagnostics;
there are no `@ts-expect-error` directives. Compiler flags include strict mode,
exact optional properties, and unchecked indexed access. Node's typeless-module
warning on the local run is unrelated to the correctness results.

[observed] Maintenance-site inventory below counts a contiguous responsibility
as one site. These are static locations to revisit, not measured edits; no
before/after edit trial or productivity measurement was conducted. The
invented old baseline is represented by the old SQL schema and old-reader
function, not by a historically versioned application implementation.

| Region touched by adding nullable nickname | Manual | Descriptor |
| --- | ---: | ---: |
| Command shape | 1 | Derived |
| Public shape | 1 | Derived |
| Allowed input keys | 1 | Derived |
| Field validation | 1 | 1 schema entry |
| SQL write arguments and columns | 1 | 1 |
| Public response projection | 1 | Derived |
| Client response decoding | 1 | Derived |
| Arm-specific total | 7 | 2 |

[observed] Both arms also require **six shared sites**: `Form`'s field,
`formJson`'s field conversion, `Row`'s storage field, initialization of new
storage, migration DDL, and storage read validation/projection. The descriptor
has **five generic machinery regions** that the table does not hide: Field/
field construction, Value/Projection mapped types, known-key narrowing,
generic command validation, and generic public projection. Its two assertions
bridge runtime key/value construction to mapped types; the manual validator
has one brand assertion. Both rely on handwritten SQL. Shared Result/Trace/
Service types, JSON object decoding, SQLite declarations, fixture runner,
negative programs, oracle, and broken controls are additional infrastructure,
not eliminated maintenance. These region counts are descriptive and do not
establish a productivity advantage. SQL migration and persistence are not
generated from the descriptor.

[observed] The complete authored executable/type surface is **332 lines**:
manual 55, descriptor 69, shared contracts/form 24, shared storage 26, narrow
SQLite declarations 13, runner 127, and six negative programs 18. The runner
count includes old-reader decoding, broken-control machinery, compiler process
management, form adapters, and boundary assertions. The independent oracle is
another 558 lines plus its one-line hash. These counts include the machinery;
they are not implementation-effort or change-size measurements.

[inferred] This demonstrates a bounded host-language technique for preserving
application boundary semantics while adding one nullable field. It measures no
Laser checker/compiler behavior, nominal record identity, developer or agent
time, runtime speed, UI quality, or whole-product quality. SQLite is real but
in-memory per scenario; there is no process-death/durability, concurrent writer,
network, authentication, real browser form, or Interview integration claim.
Validation is deliberately small (name 1–80 code units; nickname at most 40).
Errors with multiple invalid keys have no specified precedence in this table.
The ambient SQLite declaration describes only calls used here and is not a
replacement for the complete Node API declarations. The common form/storage
helpers limit independence: the oracle and controls check the observed seam,
but agreement between arms alone would not establish correctness.
