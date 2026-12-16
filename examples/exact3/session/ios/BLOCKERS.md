# Session iOS

## Friction

The machine-readable result of laser test on an expiry boundary mutation
reports counts only. The check uses failed > 0. A list of failing K test
names in JSON would identify the exercised boundary without a second run.

## Dependencies

At the initial checkout exact-apple-tool supplies selection and controls,
but not simulator, calls_wire, resident or leases_command. The session root
has no carrier or edit port. These are distinct from session/api and
session/host. Native tests marked ignored that boot or modify a real simulator
would write the machine registry, CoreSimulator devices and other files
outside the lane. The lane fence precludes those effects. Keep them ignored
and do not infer their results from fake devices.

### Lean cutpoint on speculative insert

Rust design.rs inserts string replacements into a BTreeMap and refuses a
conflicting value. I wrote one K loop to shift the order vector and undo
the shift on duplicate. I wanted Lean to accept the checked loop with
runtime bounds checks. The reduced K below fails even without the UTF-8
dependency. `laser verify order.lsrk --lean --json` reports exactly
`"certification_errors":["order.function 1 failed Lean cutpoint check"]`.
The full program reports `ios.function 23 failed Lean cutpoint check`.
The workaround separates the search, equality decision and shift.

~~~
// The compiler supplies typed observations. The store contains names and
// CSS as contiguous UTF-8, each referenced by an offset and byte length.
fn ios_span_eq(store: Slice[u8], a, n, b, m: u32) -> bool:
	if n!=m or a>store.len or b>store.len: return false
	if n>store.len-a or n>store.len-b: return false
	return store.eq_at(a, store.tail(b).take(n))

// Entries = string ID, CSS span, value changed. Insert unique string
// edits in ID order. Shared IDs with different replacements force rebuild.
// A negative count means invalid input or insufficient private workspace.
@export_abi
pub fn ios_values(store: Slice[u8], entries: Slice[u32], edit order: Slice[u32]) -> i64:
	facets fuel
	if entries.len%4!=0: return -1
	let count=entries.len/4
	if order.len<count: return -1
	var n: u32=0
	var moved=false
	for i in 0..<count:
		let p=i*4
		if entries[p+3]!=0: moved=true
		if entries[p+1]>store.len or entries[p+2]>store.len-entries[p+1]: return -1
		var j=n
		while j>0 and entries[order[j-1]*4]>entries[p]:
			order[j]=order[j-1]
			j-=1
		if j>0 and entries[order[j-1]*4]==entries[p]:
			let q=order[j-1]*4
			if not ios_span_eq(store:, a: entries[p+1], n: entries[p+2], b: entries[q+1], m: entries[q+2]): return 0
			// Undo the speculative shifts when the ID is already present.
			for k in j..<n:
				order[k]=order[k+1]
		else:
			order[j]=i
			n+=1
	if not moved: return 0
	return as_i64(n)

~~~

## Integration scope

The pinned resident_tests.rs case unpresentable_app_source_plan_is_refused_before_build
uses caltrain::Scratch::new, which creates and deletes a hard-coded /tmp
path. The check copies that case into a private test with its scratch path
relocated. It records the original exclusion separately. exact-cli's studio
fixture also creates and removes hard-coded /tmp directories. Selected
dependent targets cannot qualify the full dependent. Real iOS tests have
device and host prerequisites that cannot be simulated by this lane.

## Friction with adapters

The first Wasm driver cached a typed view before the call. K's new
Arena support can grow memory, detaching it. The probe called
ios_plan with a 299-byte destination, observed a successful return code
and an undefined result slot. Reacquiring the view returned 1. An example
caller that reads outputs through the current memory would help.
The flags and offsets of the Plan codec currently require joined K.
A record containing slices or Arenas and functions accepting shared
records would remove the text join. The frozen PlanText definition
needs its bool lent field and the table reader accepts Arena[PlanTable].

## Remaining file boundaries

* carrier.rs relies on session/src/carried.rs and Apple calls_wire.
  Session/carriers has an interface and no K implementation here.
  A native channel still needs the concurrent wake, delivery and cancel
  protocol and typed nested replies. Ticket ordering alone is insufficient.
* replay.rs relies on the typed session journal, logical capabilities and
  origin callbacks. K can match and advance a prefix, but cannot adopt a
  live Rust session or recreate foreign callbacks through a scalar ABI.
* edit.rs and design.rs need the contract compiler session, captured source
  graph, Forma token resolver and typed edit and publication values. The
  available Plan codec covers the publication image only. No K overlay
  currently provides all of those inputs.
* lib.rs and pool.rs rely on Apple resident publication, simulator inventory,
  leases, live listener and process identity. The present Apple tool port
  covers other groups. A live test would affect CoreSimulator and shared
  device state. No permission exists to write outside the lane.
* main.rs implements the missing Apple lease command locally. Exact behavior
  on all malformed serde_json inputs and unbounded OS path and buffer sizes
  has not been established. The driver retains path assembly and allocation.
* resident_tests/borrowed_simulator.rs exercises real foreign apps. Its
  platform operation is the substance of the file. Other ignored simulator
  cases and helper files supporting those cases have no full replay.
  Some unignored tests exercise only Rust setup or validation, so a Cargo
  pass alone gives no replay credit.

## Friction with evidence

K witnesses return bool. I wanted laser test --json to identify individual
failed witnesses. The expiry run exposed only counts. For the larger seeded
run I used separate test_ios_seed_N functions in a single Wasm binary and
invoked each export individually. This is fault sampling, not a proof that
all boundary changes are observable.

### Provider update

The merge to 74a884c05 supplied session/carriers and Forma edit and
folding K. These supersede the earlier inventory. They are vendored.
The channel port is partial and reports its own pipe timeout. Rust
still provides the typed cross-crate handoffs, compiler session,
contract parameters, Apple operations and worker callbacks.

### Apple device update

At 549c1a092f the Apple device port supplied a partial simulator and
the command and traversal jobs. The command now uses the new provider.
The upstream resident publication and contract::forma_params rows
remain untouched. The session channel port still calls foreign code
and retains typed replies in Rust. The native device and real UIKit
tests remain outside the allowed filesystem boundary.

## Final status at aa4e82d684

This supersedes the initial dependency inventory. The lease command,
traversal and JSON writer use the Apple provider. The remaining main
boundary is OS path construction and buffer growth in the driver, plus
unverified malformed JSON diagnostics and oversized paths. Device K
does not replace the resident publisher, inventory, listener, registry
claim lifetime or all the error and cleanup paths in lib and pool.
The earlier local command stand-in is gone.

Session carrier factory requests and checked edit providers are also
present. Their coverage still leaves opaque replies, process callbacks,
source component discovery and proof with Rust. They do not supply a
typed live journal or the compiler and Forma overlay required by replay,
design and edit. contract/cli/forma_params still lists its source as
untouched. K decision kernels here cannot be counted as replacing the
remaining Rust objects. See coverage.csv for each unreplayed test file.

The full integration stopped with two independent pinned test failures.
Both reproduce without the overlay. The unmodified navigation seed fails
with `Error: Internal("seed anchor \"  action save\\n\" matched 0 times")`.
The unmodified library fails in resident_tests.rs at 723 with
`[forma-unreadable]` and a temporary design path. The expected relative
captured-input refusal is absent. See the two JSON records for output.
The replacement builder successfully published to the private cache on
the final run, resolving the earlier concurrent refresh problem.

An early preview created Apple cache metadata under the default home
despite using a private TMPDIR. It was stopped before publication.
No files were removed outside the lane. The check now uses a private
HOME, module caches and offline Cargo configuration.
