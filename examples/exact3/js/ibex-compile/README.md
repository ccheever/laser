# exact-js-ibex-compile in Laser K

Experimental port of `js/ibex-compile/src/lib.rs`. The Rust source is the oracle.
The table fixes the intended interface before implementation. See coverage.csv
for what has actually been demonstrated.

| Public Rust item | K counterpart | Ownership |
| --- | --- | --- |
| `compile_module(module_name, source)` | `jic_compile_module` | Caller lends UTF-8 name and source. K runs app admission before selecting TS by suffix, requesting a namespace and constructing the result. |
| `BundleInput<'a>` | `JicBundle` | The caller retains the immutable source for the lifetime of the admitted byte range. K checks and publishes the range. Bindings do not survive admission. |
| `BundleInput::admit(source, range, bindings)` | `jic_admit` | K checks source, range and each local in order. It ignores public aliases and publishes nothing on failure except the first fault. |
| `compile_bundle(module_name, input, range)` | `jic_compile_bundle` | K compares the optional range against the admitted one before requesting a JavaScript namespace. The source stays borrowed. |
| `PACKAGE_MAX_FUNCTIONS` | `JIC_PACKAGE_MAX_FUNCTIONS`, `jic_package_max_functions()` | K constant. Only the graph uses this larger budget. |
| `compile_module_graph(entry, modules)` | `jic_compile_module_graph`, `jic_resolve` | Caller lends ordered names and sources. K skips app admission and selects the first exact match, with ES module, app package, side effects and no injected globals. |

Portable offsets and lengths are u32. Rust range endpoints arrive as u64
and are checked before narrowing. Each call has one publisher. K owns scratch
layout, ordering, errors and output extents. The caller provides the backing
storage and drops it on trap. Unpublished scratch has no meaning after a call.
The result carries js/api's Ibex format or the first RuntimeFault with its
UTF-8 payload. No mutable global state.

## Measurement plan

Measure successful bundle admission including source and local scans, range
validation and result checks. Alternate release Rust and native K in separate
processes on identical input batches. Report raw elapsed nanoseconds, peak RSS
and a Rust repeat for noise. No shipping or parity decision follows.

## Current compiler boundary

The adapter in `oracle/adapter` calls K at run time. It lends slices, retries
short workspace, retains the original source, looks up the source at the row
K selected and constructs the public Rust types. A build probe reads the
constant limit from K. The adapter has no Rust compiler fallback.

`jic_lower` recognizes a subset of single-module ES and TS. It emits compact
IBC v2 for empty exports, one nonnegative signed 32-bit constant and some
one-parameter functions. The latter include length and scaling, a guarded
loop, a captured counter, a shaped result and string interpolation. K writes
atom references, pooled strings, instruction operands, exception records,
function tables and source positions into caller storage. These paths can
run through any of the three compilation APIs subject to admission and
language options. No import traversal or general JS compiler is available.
Unsupported inputs leave status 6 outstanding. The adapter surfaces this
as an explicit unsupported-fragment error. This differs from the Rust API
on those inputs. See research.md for bounds and evidence.
