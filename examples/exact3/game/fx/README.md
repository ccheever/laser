# exact-game-fx

Experimental hostless particle and trail library. The interface below records
the ownership boundary. See coverage.csv for what
has evidence. The unmodified Rust library supplies answers. Lantern Field
is the dependent for integration.

| Rust interface (including re-exports) | K counterpart and owner |
|---|---|
| definition::{fx_sub, fx_mul, fx_mix, fx_draw, fx_fraction, fx_admit, fx_div, fx_offset, fx_slot} | Same names, pure addressed draws and nine-byte clock. No mutable generator. |
| definition::{fx_a, fx_b, fx_motion, fx_velocity, fx_life, fx_origin, fx_direction, fx_frame, fx_initial, fx_place, fx_tint_channel, fx_tint} | Same names, scalar calculations with game/math. |
| definition::TEXT, WGSL, LOCAL_WGSL, CheckedConstants | fx_shader and checked constants, immutable UTF-8. The adapter exposes constants and the compile-fail marker. |
| minify::{compact,text} | fx_compact and fx_text validate bytes and publish only a successful prefix. Caller owns destination. |
| Tick, Curve, Picture, Id | u64 tick, u32 curve tag, asset handle and u32 row index borrowed by value. |
| Shape, Effect::{burst,rate,life_ticks,jitter,spread,gravity,drag,spin,stretch,size_curve,colour_curve,life,speed,size,colour,sphere,cone,box_shape,picture,frames,additive,world,definition} | fx_effect, fx_shape, fx_picture and fx_style_edit on a value. Shape kind and extents travel together. |
| TrailEffect::{points,life,width,colour,curve,picture,additive,spacing,definition} | fx_trail_effect and fx_style_edit for changes to style, spacing, point count and repeat. |
| Frame::{Cell,Rect,Picture}, FramedEffect::definition, REGION_VERTEX, REGION_PICTURE | Tagged frame run in caller content, immutable region shader bytes. |
| Definition::{Particle,Trail,Framed}, Named::{new,checked}, effects! | Tagged named rows, fx_compile. The declaration site owns names, stable indices and frame references. |
| Refusal | Status selects code, field and remedy. Caller supplies row name, declared and installation rates. |
| Compiled::{reach,payload} | fx_reach, fx_payload. Compiled row owns q, m, slots, period, hz, longest and drawn rate. |
| Build::default, Table::{build,build_with,rows,effect,trail,ring,trail_points} | FxStore.append_row, FxStore.lookup and history constructors. Publish the ordered table only after every row succeeds. Restore depth belongs to the table. |
| Table::pack_regions | fx_request, fx_region and fx_complete own the cursor and offsets. Renderer supplies one resolved record per request. |
| Constants::{new,deref}, Content::{regions,compile} for arrays, slices and constants, Prepared::into_parts | fx_regions, FxStore.append_row and FxStore.publish. Installation selects fx_install or fx_compile and packs the bytes in K. Constant declarations need Rust const evaluation. |
| Generation::{density_word,seed_word,payload,deadline} | fx_density, fx_seed, fx_look, FxStore.generation_deadline and fx_deadline. Owner address and ring locations are borrowed. |
| Emit::{stream,burst,at,since,until,seed,earlier,phase,density,extent,scale,tint,layer,key,order_y}, Trail::{of,payload}, list | fx_emit, fx_generation_edit, fx_earlier, fx_trail_of and fx_trail. fx_component enumerates the two game/core types. |
| Entry::payload, Restored::{Retained,Reset} | fx_entry and restore status. Each history controls validity, sample and break flags. |
| Ring::{new,with_depth,capacity,earliest_restore,base,payload,entry,sample,sample_density,restore,birth,writes,visits,markers,reset_work} | FxStore.create_history, fx_sample, fx_restore, fx_birth, fx_pack and accessors. One history owns entries, markers, anchor, base, horizon, initialization and work counters. |
| TrailPoints::{new,with_depth,sample,points,payload,earliest_restore,base,restore,deadline} | FxStore.create_history, fx_append, fx_restore, fx_pack and views. One bounded queue owns visible and restorable points. |
| Candidate, admit | fx_admission orders by owner and part, charges both budgets and refuses the suffix. Caller keeps all rows. |
| Particle, Time, Particles::at | fx_particle borrows compiled content, look, owner, pose and history. Returns absence, refusal or all sixteen report words. |
| reading::main, reading_wasm::{fx_digest,fx_frame} | fx_frame_report and fx_digest over derived words. Host owns timer, printing and export names. |

Portable indices are u32 and byte counts u64. Float payloads travel as raw
words. A trap discards unpublished work. The boundary never retries a trap.

## Runtime coverage

Three source rows are partial. The stable Rust toolchain cannot call
the native K exports from a const fn. See research.md for the current compiler results and
AUDIT-RESPONSE.md for the earlier review.

* Effect and TrailEffect builders, Constants::new and Named::checked
  use generated Rust expressions even if called at run time. Table
  installation for both source kinds, reach and payload call native K. The last
  two methods lose const qualification.
* Emit builders and Trail::of call compiled K. The adapter exposes
  these 16 public methods as runtime functions only.
* Public minify::compact and minify::text use generated Rust expressions
  so game/2d can compile static shaders. The standalone inclusion and
  runtime_text call native K. The public module has differential credit.

The admission permutation follows the pinned Rust unstable sort for
Candidate. Tied costs can change the accepted prefix. The check compares
every output index with Rust across 2,680 seeded lists. The portable
suite replays ten more lists around the sort thresholds, comparing
the admitted count and every position in the refused suffix too. Shader assembly
uses caller storage and a twelve-byte identifier prefix. Longer words
stream directly to the destination.

## Reproduction

Use the pinned compiler, Lean checker, Python 3, Node, Clang, ar and
wasm-ld. Building the shader expander requires a Wasm linker even
for the native adapter.
Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and
RUST_TREE (the Exact3 checkout containing game). Supply LASER_PIN or K_PIN
with the compiler commit when running outside the pinned environment. Cargo uses the pinned
toolchain and runs offline with the lockfile. Run from this directory.

| Command | Result |
|---|---|
| `./check.sh` | Rebuild, compare with Rust, run the three test arms and Wasm, reject edits, run both Cargo suites including ignored tests, write evidence.json in scratch on success |
| `./check.sh build` | Build and verify portable K, native owner and shader outputs without reading Rust |
| `./check.sh reading` | Run the native example and compare the Wasm digest without reading Rust |
| `./check.sh bench` | Ten paired samples per workload, elapsed nanoseconds and shared process peak KiB on Linux or macOS |
| `./check.sh dev` | Differential checks without mutations or Cargo integration |
| `./check.sh integration` | Both Cargo builds and comparison of all FX test verdicts |
| `FX_JOBS=2 oracle/sweep.sh *.lsrk` | After the default build, join and test each kmutate copy using committed vectors |
| `python3 oracle/recheck.py` | Reconstruct the surviving edits from oracle/sweeps, verify the source and rerun after adding probes |

The full run takes several minutes. Its scratch directory defaults to
`$CARGO_TARGET_DIR/fx-work`. Set FX_WORK to isolate another run and
FX_SERIAL=1 to run portable checks, Rust tests and adapter tests in
sequence.
The full run writes `$FX_WORK/evidence.json` there. Copy that result to
the crate to update the committed evidence after checking the run.
No mode of check.sh writes to the checkout. The build and reading modes
work with RUST_TREE unset.

Run `./check.sh build` before an isolated mutation sweep. The sweep
reads three math fragments from the same work directory and writes
the reports under `$CARGO_TARGET_DIR/fx-mutations/reports/`. To recheck
a fresh report, pass its path to `python3 oracle/recheck.py`.
oracle/sweeps/PINS records each file's compiler pin, source hash and
input fingerprint. `python3 oracle/sweep_hash.py look.lsrk` computes a
fresh fingerprint for the current checkout. The sweep input includes
the whole K join, vendors, test sources, vectors and compiler pin.
The reports are historical samples. Eleven files retain their Update 4
sweeps and two owner files retain their first Update 7 sweeps. This
audit resampled look and history. The default check independently runs
all targeted edits on the current checkout.

The default check compares every Unicode scalar in both cases against
Rust, checks all vendored base files against the newest snapshot,
generates a million shader and prefix inputs per entry point and
attempts another 50,000 malformed UTF-8 compact calls. It compares
the public const text implementation and runtime adapter on the same
strings and prefixes. A separate generated test compares the native owner
with Rust on 4,806 effect and trail inputs, including refusal details.
It checks all published bytes, 801 reach components and 801 look inputs.
A compiled declaration probe checks Rust constants against native K.
The seed replay uses 588 Rust-derived rows, including overlapping bits
in the effect ID and the low tick word, multiword ticks, both owner
variants, raw keys and explicit seed zero.

## Runtime attribution

The check enumerates public runtime methods, trait implementations,
history clones and the private frame validator. The same 92 probes in
oracle/routes.rs run against the original crate and the installed
adapter. Setup runs before each observation. For borrowed views, the
probe observes the operation that fills the view and reads its result.
For every named dependency the check counts entries in the generated
native code and then changes that response in a disposable binding.
The correct result must equal Rust and the changed result must differ
or be refused. A separate executable per entry discards the adapter
answer and returns the unmodified Rust observation. Each must fail.
The check also installs Rust admission and frame validation directly
into scratch copies. Both must match the value with zero native calls
and fail the call check. Compilation errors cannot satisfy the controls.

An additional Cargo example counts native motion entries across 180
readings. A separate Cargo pass replaces runtime K calls with neutral
results in scratch. It requires a verdict for every FX test and a
failure in the emitter history test. It restores the generated files
afterwards. Counts come from each test runner's output.

The two example hosts call the scalar ABI
in reading.lsrk. Import `reading(bytes)` from examples/reading_wasm.mjs
to get fx_digest and fx_frame, both returning BigInt. The two shader
scripts drive K using Wasm memory. The join order is in order, including
four fragments produced by the vendored K shader expander.

## State and failure boundaries

* Each installed table has one native FxStore session. The K record
  FxTableRow holds kind, frame count, longest lifetime and byte offset.
  append_row validates the row and packs its 192 bytes in K. If either
  arena fails to grow, K discards that row's bytes. A failed installation
  drops the unpublished table. K checks IDs and kinds, resolves generation
  deadlines, supplies frame counts and fills the result of into_parts.
  Rust keeps an immutable boxed view for rows(), effect() and trail(),
  including names and borrowed frame references. Constants retains the
  declarations and seven timing words per row. Packing now happens at
  installation. Installation reuses the declaration's interval calculation.
* Each history has a separate FxStore arena. K computes the layout and
  owns all marker, anchor, horizon, work and restoration transitions.
  fx_change publishes a read image for shared borrows. The adapter
  decodes references, imports private fault-injection edits under
  cfg(test) and forwards clone snapshots. Generated session drop handles
  cleanup. Wasm and the portable tests lend the same layout as a slice.
* fx_trail_life computes the full u64 tick count even when the caller
  constructs a trail outside a validated table. A deadline must pass
  fx_deadline_valid before the host reads fx_last_tick. The adapter
  uses the host addition to honor the build's overflow setting. With
  checks disabled, fx_wrapped_tick returns the last sample, including
  tick zero. The check tests both settings independently of debug
  assertions and verifies the state after a caught panic. A frame run
  must fit u32 before the cursor uses it. K checks the row offset
  against the byte span before requesting a resolver call.
* Inputs from the typed API satisfy the word counts in oracle/adapter/fields.rs.
  The low-level ABI expects well-formed spans and disjoint output loans.
  Content and look errors select refusals.tsv. Zero means success for
  compilation, absence for a particle and reset for restore. A particle
  status of one publishes sixteen words. Status 99 denotes invalid storage.
  Short outputs and invalid setups fail before publication.
* The host binds the component tags from K to Rust types, maps Refusal
  tags to static strings and calls the frame resolver requested by K.
  Rust owns typed references, permutations returned to the caller, arrays
  and byte buffers. K controls the sequence of frames and the cursor over
  static content. Rust cannot call generated FFI during const evaluation.
  oracle/adapter/const.py translates the K functions for those declaration
  sites and for const-capable value builders. Compiled::reach and
  Compiled::payload use native K and lose const qualification in the adapter.
  The standalone minify inclusion uses K at runtime. The 2D producer
  also needs the constant expression form.
* Numeric vectors use exact words, including signed zeros. Invalid
  nonfinite inputs are checked by refusal and published bytes by value.
  Arithmetic NaNs compare by class under R4. In a separate bitwise check,
  reach returned 0x7fc00000 where Rust returned 0x7fceb244 on all three
  axes for extent 0x7fceb244. The other 798 reach results matched by bits.

The differential harness has 4,104 source lines under oracle/ outside
adapter (Rust, Python, K, JS and shell). The adapter has 1,613 lines including
1,503 Rust lines of declarations, macros, conversions, views and forwarding
and 110 Python lines of const lowering. Counts exclude data, generated
bindings and the two example hosts. None of these counts is port credit.
