# Pose group

This group supplies the value operations in [the core plan](../PLAN.md).
The [ledger](coverage.csv) records implemented scope. See the [audit response](AUDIT-RESPONSE.md) for the regression cases. The interface below
also includes the internal calls used by tree.

| Rust | K | Who owns the result |
|---|---|---|
| Transform(Pose) | GcTransform(pose) | World owns the saved local component. Game writes it. |
| WorldPose(Pose) | GcWorldPose(pose) | Tree publishes derived rows. An absent own row borrows Transform. |
| Default, PartialEq, value copy | gc_pose_default, gc_pose_equal, record assignment | Callers own the copied values. |
| Data, Named, SavedField | gc_pose_descriptor, gc_data_encode_transform, gc_data_decode_transform, gc_data_encode_world_pose, gc_data_decode_world_pose, gc_data_skip_pose | K owns wire bytes, progress and descriptor. Data supplies the field and the cursor for evolved saves. |
| World::pose_admissions | gc_world_pose_admissions | World keeps the development count. |
| World::admit_world_pose | gc_world_admit_world_pose | K selects the source from page and own-slot observations, returns pose and updated count. |
| Read::admit_pose_slot | gc_read_admit_pose_slot | Read records K's column dependency before admission. |
| Read::admit_world_pose | gc_read_admit_world_pose | Read records K's row dependency with the supplied entity before admission. |
| bind_fallback | gc_pose_bind_fallback | K identifies the two columns. Store installs the typed binding and owns borrow exclusion. |
| components! / list | gc_list, gc_pose_column_id, gc_pose_list_id | Schema consumes the ordered column declarations, classes, writers and ids. |
| finite(Pose) | gc_pose_finite | Caller receives the ten-field predicate. |
| Affine, of, read, linear, mul, scaled, finite, det, invertible, shears, cofactors, inverse, nearest, polar, squared, columns | GcPoseAffine and `gc_pose_affine_*`, gc_pose_factor | Caller owns the four columns and all returned values. |
| Frame, ROOT, child, root, affine, stored | GcPoseFrame and `gc_pose_frame_*`, gc_pose_frame_identity, gc_pose_stored_request, gc_pose_compositions | Tree lends parent and local values, publishes returned pose and optional matrix, and retains the composition count. |

No pose operation retains storage or allocates on the heap. Inversion is
arithmetic even for singular inputs. Tree checks invertibility and finiteness
before publishing a reparent. World supplies checked entity and column reads.
The adapter transports those observations and effects through the existing
Rust world. The Rust tests remain the oracle.

The [handoff](NOTES.md) specifies the calls for world, reads and tree.
Rust keeps the typed ABI shells, Debug formatting, marker traits, static
component types and registration in the integration build. The K column
list drives the static component declarations. The schema probe checks
them against the reference before compiling the adapter. Every list()
call consults K for the list ID and each column ID, class and writer.
K supplies the positional tag and inline constant. Each codec and
shape call checks the full descriptor against the typed field.
The Rust store performs its unsafe typed fallback installation after K validates the
binding. The other core files retain their original implementations.

## Reproduce

Set LASER, LASER_LEAN_CHECK, CARGO_TARGET_DIR and LASER_CACHE_DIR per
[PORTING](../../../PORTING.md). Use a writable build directory. Set
RUST_TREE to the Exact3 checkout for the oracle and bench. Use the
pinned workspace toolchain (RUSTUP_TOOLCHAIN=1.100.1), offline locked
Cargo dependencies, Python 3.9+, Node and the Bun version from the
reference package.json. Set BUN to the executable if needed. The runner
also recognizes the versioned installation under HOME. With standalone
binaries or source archives outside the coordinator environment, supply
K_PIN (also LASER_PIN or COMPILER_PIN) and EXACT3_PIN as full Git commit IDs. The runner otherwise
uses the coordinator pin files or the source checkouts.

* `./check.sh build` verifies and builds production on native64 and wasm32
  from K alone. [join](join) follows the shared declarations, UTF-8 and digest.
* `./check.sh` also harvests and replays the vectors, checks the world
  interface and seeded edits, replaces both Rust bodies in scratch and
  runs core and drift. A seeded native comparison checks both codecs
  on more than a million byte inputs each. Arithmetic NaNs compare by
  class, other results by bits. Decode preserves NaN payloads. Encode
  canonicalizes NaNs. A separate call trace checks each adapter entry,
  then substitutes the original Rust files and requires the missing
  calls to be detected. The suite compares two explicitly ignored diagnostic
  tests with the original and runs the ignored release timing case. One
  diagnostic fails in both. See [research](research.md). The last step
  writes a new evidence.json alongside logs in the first printed scratch
  directory. With two Cargo jobs the runner overlaps the two scratch
  builds in separate target directories. The [committed receipt](evidence.json) is a snapshot. [samples.hex](oracle/samples.hex) retains representative
  rows as stream name, zero-based row index and little-endian bytes.
* `./check.sh bench` prints 11 pairs of elapsed nanoseconds and process
  peak KiB for 505,000 admissions using the time executable on PATH
  (GNU time on Linux or BSD time on macOS).
* `python3 oracle/probe.py` runs the private edge cases on all three
  arms and compares Wasm with the three packed Rust streams committed
  under oracle/. The full suite also checks the streams byte for byte
  against fresh Rust output. To repeat the independent fault checks from
  this directory, use the commands below. Each copy receives the shared
  core prelude. It reads all six implementation files from the copy.

```bash
export POSE_SHARED="$(cd .. && pwd -P)"
while IFS= read -r file; do
    kmutate "$file" --root . --seed 2 --run 'python3 -B oracle/probe.py' \
        --out "$CARGO_TARGET_DIR/$file.tsv"
done < join
```

The oracle has 1,581 lines of harness code and 720 lines of adapter and test code
under oracle/adapter. Counts exclude vectors, generated bindings, the
top-level runner and all production code. Neither counts as ported Rust.
