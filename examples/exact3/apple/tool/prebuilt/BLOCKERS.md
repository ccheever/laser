# Apple tool prebuilt blockers

## Providers and tests

* dev_host.rs still obtains a prepared simulator host or a device
  product and recursive copy through Rust. K formats the invalid commit
  error. Both JSON writers and request ordering
  run in K. The SDK and build replies in pack_trace.rs are controlled.
* The local and general prebuilt tests need those full paths to count
  as replayed. The resident specimen passed with both product builders in Rust. Two
  resident_sources tests create and boot a shared simulator, install an
  app and launch it outside the lane. They were left ignored. The
  library test terminating_an_exited_process_is_done_and_a_refused_signal_is_not
  signals PID 1 and was excluded by the lane's process fence.
* The Rust and linked ratchets::tests::a_proxy_far_above_earlier_readings_passes_and_remains_in_the_result
  fail in apple/tool/src/ratchets_tests.rs at line 119 with
  “Swift has 23066 lines, ceiling 23000; reduce its source”.
  The ceiling and Swift tree are outside this group. The complete
  diagnostic and test command are in evidence.json.

## Friction

The file ordering arena originally used this form while porting
hash_files and its BTreeSet in prebuilt.rs.

```text
var tmp: Arena[u64]=arena_new(0)
if not tmp.push(0): return -1
tmp.set(0,rows[0])
```

The attempted method statement reported “K line 592: use an explicit
return, binding or assignment”. The working K is tmp[j]=rows[a].
Indexed assignment is the desired form. The older Beam quickstart
still illustrates method syntax. This issue is resolved.

A narrow selection join reported “unknown K function `base_json`”
and “unknown K function `ms_rows`”. The full lead graph supplies
both dependencies. The small build projects the private helpers
it needs and reserves wire.lsrk for that graph. I would prefer one
import of the public selection reader with its private constructors
kept inside its provider.

The compiler reports either LEAN a/b or a/b CheckIr sites approved by
Lean. Match the label before reading the count because CAS hits also
appear as a fraction. A single JSON proof summary would help. There
is no outstanding compiler failure requiring Rust substitution.

The Rust archive lacks Git metadata. In scratch only, the check
initializes a local index and stages apple/images. The image fixture
can then list tracked and untracked inputs. It never edits the pinned
Rust tree.

## Provider probes after Update 7

Line counts are the sizes of the affected rows. A missing capability
prevents promotion of the whole row, including already linked paths.

* prebuilt.rs (1,005) needs a live catalogue resident compilation
  handoff. See repro/compile.lsrk. A release driver already exists.
  A release alone cannot produce the locked completion. K now owns
  the Cargo token walk and environment order. Rust still assembles the
  selection map, probes ancestor config files and drives product builds.
* prebuilt_local_tests.rs (775) needs a call from the unmodified seed
  into the port. See repro/workspace.lsrk. The missing-parent closure
  runs fs::create_dir directly and bypasses workspace. The agreement
  forbids replacing this Rust test body. Its direct OS result cannot
  be counted as a K replay.
* prebuilt_tests.rs (536) needs the recursive copy provider, including
  symlink skips and descendant refusal, behind resident::copy and
  images::copy_assets. See repro/copy.lsrk. These calls enter neither
  the prebuilt adapter nor the K plan reader.
* prebuilt_local.rs (405) needs the live locked ResidentInputs from
  repro/compile.lsrk. K now owns the two-field JSON visitor, lease
  transitions and ordering of the reread, configuration check, key
  comparison and verified release. Rust supplies the ReadFiles and
  catalogue methods and retains the descriptor and clock. Only the
  unmodified Rust tests require a Deserialize implementation.
  Invalid typed numeric values with a noncanonical exponent or
  escaped strings in place of a PID still need serde display parity.
* tests/resident_sources.rs (203) needs an isolated simulator session.
  See repro/launch.lsrk. The two ignored launches install and start
  an app and terminate its process on a shared simulator. The lane
  can neither reserve that device nor terminate another process.
* dev_host.rs (187) needs the published host provider in
  repro/prepare.lsrk. K decides whether to request the prepared host
  or core device product, but Rust still supplies their paths and
  copies the bundle. The invalid commit diagnostic now uses K.
* tests/resident.rs (33) needs both products from one K build path
  to compare the size deltas against stock Rust. See
  repro/specimen.lsrk. A linked K key during preparation supports
  rung 1 only.

## Friction after Update 7

The first metadata traversal failed the Lean cutpoint check with
a while loop over the pending stack and two nested scans over
dependencies and kinds. The caller lost its proof too. Separate
at_pb_edges, at_pb_seen and at_pb_member functions pass. I wanted
the same induction over the nested walks in one function.

A private named operation accepts a plain function parameter. Exporting
that parameter directly failed with LSR0105. The workspace fixture in
repro uses a concrete public wrapper. There is no capture across the ABI.

## Capacity and diagnostic limits

SHA updates and framing split payloads larger than a u32 window.
The holder writer caps its retry size at u32::MAX. A single giant
metadata JSON value, holder text, pack manifest or aggregate list of
arguments still requires a contiguous ABI slice. A streaming typed
reader and windowed output are needed to establish equivalence beyond
that boundary. Such allocations have no measured result in this run.
No completed production row is claimed from smaller cases.
