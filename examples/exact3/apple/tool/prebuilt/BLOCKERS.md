# Apple tool prebuilt blockers

## Providers and tests

* prebuilt.rs still needs the full Cargo metadata, package and
  configuration discovery path. The joined catalogue_inputs graph takes
  decoded rows. The K discovery and locking providers do not yet supply
  all of the resident compilation inputs. Real stamp calls also need
  admission, products, source copying, assets, signing and publication.
  The isolated job tests can observe request order and release, but
  cannot certify those providers.
* prebuilt_local.rs still calls the Rust holder decoder, ReadFiles,
  DeviceWrapper, compile_resident_in and product link path. The complete
  K preparation path needs their live ownership transfers. The local
  builder, deadline, cleanup and publication decisions do run in K.
* dev_host.rs still obtains a prepared simulator host or a device
  product and recursive copy through Rust. The invalid commit error
  uses Rust debug formatting. Both JSON writers and request ordering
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
