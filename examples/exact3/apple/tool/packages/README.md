# Apple native packages

This group owns the native_views modules in apple/tool. The table names
the interfaces and owners. See coverage.csv for the verified subset. Shared
records and job identity follow ../PLAN.md. The build owns the package
and byte stores, including all surviving outputs. Each call borrows inputs
and exclusively edits its own staging window. Release failed staging
before retry and publish only a successful prefix.

| Rust interface (relative to build::native_views) | K interface | Owner |
| --- | --- | --- |
| NATIVE_VIEW_HOOKS | at_packages_fragment | immutable Swift bytes |
| discover_swift_sources, walk_swift | at_discover_swift_sources, at_swift_paths_index, at_packages_native, at_packages_visit, at_packages_order | K owns traversal, duplicate detection and merge order. The host lends path storage and executes filesystem requests |
| select | at_packages_native, at_packages_select | iOS build owns admission refusal |
| calls::{WORKER, HEADER, HOST, VIEW_ONLY_ACK, pump} | at_packages_fragment, at_packages_pump | immutable fragments, links writer owns composition |
| calls::Operation {key,module,name,grants}, registry | AtOperation, at_package_operation_add, at_packages_registry | registration job owns ordered operations and commands |
| calls::{input,encode,adapter}, views::emit | at_packages_conversion, at_packages_adapter, at_packages_views | provider owns schema, byte layouts and generated bindings |
| local::Packages including legacy, legacy_root, purposes, routes, callbacks, views, calls | AtPackageOwner, AtPackages, AtNativeProvider, at_packages_job, at_packages_providers | K owns the ordered provider rows. The build still supplies live plan and receipt data |
| local::{has_calls,has_views} | AtPackagePlan, at_package_plan_flags, at_packages_job, at_packages_has_local | plan owns package strings |
| local::{macos,resolve} | at_macos, at_packages_resolve, at_packages_requested | resolution owns selected package rows and first error |
| local::Build {out,cache,resources,sdk,sdk_name,triple,clipboard} | AtPackageBuild, at_packages_job | build lends inputs through compile completion |
| Packages::{selected,local_views,can_reuse_host} | at_packages_selected, at_packages_local_views, at_packages_can_reuse | package owns lists and flags |
| Packages::{attach,attach_development} | at_packages_attach, at_packages_providers | K owns ordered sources and compile jobs. The host invokes Swift |
| Packages::{url_schemes,route_source} | at_packages_url_schemes, at_packages_route_source | package owns ordered routes and callbacks, writer owns registration and host windows |
| sdk::{entries,Graph}, Graph::{select,frameworks,link,build} | AtGraph, at_sdk_map_publish, at_packages_sdk_store, at_packages_entries, at_packages_sdk_select, at_packages_link, at_packages_sdk_build, at_packages_swiftpm | SDK job owns sorted maps, staging and command arguments |
| frameworks::embed, sign_frameworks (re-exported) | AtSdkFramework, at_packages_version, at_packages_image, at_packages_embed, at_packages_stage, at_packages_nested, at_packages_framework_name, at_sign_frameworks | K owns image rows and schedules effects through the first missing dependency. Rust inspects files and executes commands |
| reuse::{cache_flags,sdk_directory,clock_object,host_object} | at_swift_arguments, at_packages_reuse, at_packages_cache_flags, at_packages_driver, at_packages_artifact, at_packages_tool_args, at_packages_sdk_directory, at_packages_clock_object, at_packages_interfaces, at_host_object | compile job owns arguments, interface copies and object paths |

## Shared package inputs

The order file imports the lead's shared declarations and original plan
reader. The standalone harness projects the same plan functions as the
lead and keeps helpers private to the flattened Wasm module. There is
no second declaration of the shared records. Mode zero of at_packages_job
reads plan flags. Modes 1 and 2 read schema membership, 4 through 7 read
build flags and 16 through 31 publish a package snapshot. The caller lends
framed columns and retains the successful bytes. K applies purpose updates
in provider order and removes callback schemes from protocol routes.
AtPackageOwner releases its column spans before the discovery bytes.

The reuse job keeps the original host prefix for the cache predicate.
Mode 7 passes that prefix and the driver result to at_swift_arguments.
The host executes the returned argv. Framework staging uses six spans
per image and a separate fat flag. The missing version sentinel keeps
unversioned frameworks out of the alias sequence.

## Production boundary

The call and view writers borrow validated module-schema rows. K
computes the Pascal names, Swift type spellings, record layouts, stream
branches, commands and dispatch. The row reader accepts a projection
of the schema owner's format. The host lends the fields used by this
group. It must validate declarations first. The schema tool still
owns generation of the shared ExactModules declarations. No test
passes a generated Swift answer into a K call.

The production adapter preserves the framed operations as opaque bytes
from the provider to the registry. Only the probe creates Rust Operation
rows. The first path in at_host_object is an OS byte field. The API
and object display paths, compiler arguments and source paths following
it are UTF-8. See oracle/paths.rs for non-UTF-8 and trailing separators.

The host supplies ordered, admitted scheme names and URL templates.
K merges them with the callback set, suppresses duplicates, quotes the
templates and writes the registration and host sources. The route
writer matches the pinned JSON escaping for control characters. K emits all five
constant fragments. Only those constants are frozen by the adapter.

The ABI uses borrowed bytes and scalar fields. Repeated text and paths
use a little-endian u32 byte count followed by the payload. The
directory job keeps OS paths as bytes. The host sends the request
identity back with each filesystem result. A nine-word directory request
carries the generation and sequence. K returns accepted path frames. A ten-word request gives the shared
index the successful terminal prefix, sequence and page capacity. K chooses the next operation or reports
the first error. The host owns the directory iterators, path bytes and
backing arrays. K probes the index with collision checks and selects
each output path in a bottom-up merge using 64-bit cursors. The
sixteen-word interface job transfers one 16 KiB chunk at a time. The
host keeps one source file in memory through comparison and writing.
Only the eight-word fixture reader still accepts a recorded transcript.

For registration, bit 0 chooses a separate library and bit 1 enables
the legacy view fallback. Modes 4 and 5 emit host imports without and
with call forwarding. The build retains plan checks, schema loading, grants, receipt,
framework inspection, filesystem effects and process execution in Rust. The SDK job owns insertion
order by folded stem, dependency text and linker flags. The host stages
the directory and invokes SwiftPM. The framework writer borrows
tool output. It parses the target, writes the install name and linker
search path, and drops platform libraries from the dependency list.
The stage check returns the first missing dependency in input order.
The cache probes choose compiler
features. K requests the three interface copies and owns the read, compare, write
and close sequence. The host lends a single file slot and invokes
the toolchain. Failures close the current file before publication.
The interface job preserves any previously written file on error.
See NOTES.md for the remaining resolver and publication requirements.

## Reproduction

Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR,
RUST_TREE, EXACT3_PIN, K_PIN and the pinned Rust toolchain as in
the lane environment. RUST_TREE defaults to EXACT3_BASE. Use an offline Cargo cache.
On macOS leave SDKROOT unset for Cargo and Swift. The Apple tool
and fixture tests require Xcode. Other hosts record that omission and
run the portable differential, scale, route and replay checks.

* `./check.sh` builds the production archive in order, regenerates the
  vectors in a private copy of Exact3, compares them byte for byte,
  runs three native arms and Wasm, rejects the hand-seeded faults,
  and runs the linked tests. See evidence.json for commands and counts.
  Set AT_PACKAGE_SERIAL=1 to finish mutation checks before the host
  build if other compiles are sharing the machine.
* `./check.sh replay` runs only native replay. `./check.sh verify`
  includes Wasm and hand-seeded faults without Cargo.
* `./oracle/sweep.sh reuse sdk` samples five mutations per named
  implementation file with seed 1024. Use the basenames in order,
  excluding vendor. Set LIMIT up to 40 and SWEEP_JOBS up to two.
  The first stage runs the file's named Wasm tests. Only a survivor
  runs the full native replay. See oracle/audit-samples/README.md.
* `./check.sh bench` measures the eight pump flag combinations and
  replaces baseline.json. See research.md for interpretation.
* `./check.sh extended ratchet` runs the Swift budget assertion against
  the Rust probe binary and again against the linked library. It returns
  failure if either fails. The assertion is unchanged.
* `./check.sh extended device` and `./check.sh extended tool` use
  the already installed overlay. The tool run omits the unrelated
  test that targets PID 1. Both preserve the exit code in separate
  evidence files. If the scratch device catalogue is missing,
  `./oracle/device.sh` builds the 50 offline archive recipes before
  running the same test executable from the publisher's shell.
  `./check.sh extended device-direct` launches the compiled binary
  from the Python harness without Cargo. These launchers can produce
  different catalogue keys.
  `./check.sh extended appkit` selects the ignored dependent cases for
  these fixtures. The product checks can take substantially longer than
  the scoped replay.

The 990 adapter lines and 4,342 other lines of check scripts, Rust
probes and private tests are scaffolding. These counts exclude the
vector data, generated bindings and measured results.

The linked check uses the lead graph for symbols and packages in that
order. The extra ledger adapter only forwards live_symbols and converts
the returned spans. The separate package probes invoke the original
fixture builders for both platforms. They stage the PDF framework in
temporary probe bundles, use ad hoc signatures and call the unmodified
verifier. They do not drive a display or launch a simulator.

For the AppKit comparisons set EXACT_TS_TOOLS_DIR to an existing
esbuild 0.28.2 and tsc 7.0.2 tool tree before running each command.
The build uses a private HOME. Use `./check.sh extended appkit` for
the linked four cases, `./check.sh extended stock all` for the
same cases in an isolated Rust reference tree and target directory,
and `./check.sh extended stock` for just the reference PDF check.

Use compiler 3214567e or a compatible version with version 2 test
reports. The checker matches the path and test names to each generated
file, requires a complete entry, and credits a deliberate fault only
for a failed named case. An invalidated entry gets one retry.

### Provider storage

The shared AtNativeProvider row references a package ID, module, OS
directory, binding text and an ordered range of source IDs. at_packages_providers takes
one of five requests. It checks a new name against prior owners,
creates an admitted row, requests framework directories or emits
inline or separate compile jobs. The jobs carry registration text,
link argument, binding contents and ordered paths with glue last.
Only the schema loader supplies the validated slug and contributions.
The adapter holds opaque bytes between calls. Tests that index
.providers directly receive a test-only view of the bindings from
the resulting K row.

The generator in oracle/ownership.py uses the pinned Rust fragments
in oracle/ownership.rs. The normal check runs the recorded examples
and sixteen million seeded native comparisons. Four million cover the
plan, build, schema and package map loans. Five million exercise
the compiler job, one million for each entry operation. The rest
cover discovery, iOS admission, provider jobs, image staging, SDK
insertions and reads, SwiftPM requests and requested view validation.
The linked route probe separately tests one million generated maps
against the original mapper, both platforms with and without separate
registration, and the URL scheme set. See route-probe.json.
The linked audit compares the installed source bodies to
oracle/bodies.json and verifies actual successful ABI returns in a
fresh run directory. Each body digest covers the scratch source
after insertion, before expansion of includes. The generated bindings
stay unchanged. A scratch copy logs successful returns for this
check only. Six host writers are challenged by changing one returned
byte and requiring the actual host answer to change. The binding
controls in oracle/returns.py separately test each required scalar
return against a reference and a compiled fallback specialization.
See AUDIT-RESPONSE.md for the scope of these controls.

Every base dependency here, including 006/text.lsrk,
is byte-identical to snapshot 007. The check compares all four.


### SDK and framework effects

The SDK job publishes one immutable byte store. AtGraph holds three
handles to the map spans in packages, frameworks and bundles order.
K orders each list by folded stem. A failed insertion leaves the
previous graph intact. The host passes filesystem observations into
the lock operation. SwiftPM build and product lookup use the same
arguments with one extra option for lookup. Resource copy requests
carry OS paths. Rust performs destination checks and the resident
copy. The stage job carries image metadata and tells the host when
to copy, create aliases, remove directories and thin a binary.

After the full check run `python3 -B oracle/sdk_bench.py` with the
same target directory and RUST_TREE. It checks the selected paths
against the three original maps, then writes sdk-baseline.json. The
timed executable and the allocation counter run separately. This
benchmark excludes filesystem operations.

After the linked run use `python3 -B oracle/costs.py` to measure
host allocation requests for both walks and the interface copy, plus
the cost of checking plan view tags including framing. The script
uses the same generated Rust bodies as the check. See costs.json.
