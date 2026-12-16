# Camera rigs

Experimental port of exact-game-camera. The Rust test interface stays intact.
See [coverage.csv](coverage.csv) for the evidence for each Rust file. Build order follows the game experiment because signatures use
nested records containing floats.

## State and public interface

Each view owns its rig. The host lends independent word storage and opaque
game objects to each instance. K alone changes camera state. Commands enter
cam_call and either finish, refuse with a code and arguments or request a
host action. A request resumes with the result of that action. The host
keeps arbitrary Rust trait objects, component access and WorldInstance tokens
alive across calls. Cloning copies the K value and clones each owned callback
or child. A cut resets history before the next publication. A trap discards
unpublished work. There is no clock, device or filesystem input to a rig.

| Rust surface | K counterpart | Owner |
|---|---|---|
| safe_rect | cam_safe_rect | Caller owns the returned GcRect |
| look_rotation | cam_look | Caller owns the GMQuat |
| Rig, RigTick, Shot reexports | cam_call, CamTick, CamShot | Core supplies geometry, world and tick. K computes the shot |
| All six Rig implementations of step, reframe, reframe_shot, cut, clone_rig and Clone | cam_call commands step, project, project with previous, cut and value copy | Each instance owns motion and the last projection. Child slots own framed shots |
| Bounds, min, max, new | CamBounds and cam_bounds | Checked value copied into Follow |
| Follow, new, offset, rotation, look_from, dead_zone, half_life, look_ahead, bounds | cam_follow, cam_config and cam_constrain | Follow owns target binding, lens, limits, focus, tracking, velocity and previous point |
| Clearance, clear, clone_clearance, closure implementation, Box clone | cam_orbit clearance request and callback clone | Orbit owns the callback. Game supplies the fraction |
| Orbit, new, pivot_offset, distance, aim_half_life, pitch_limits, clearance, distance_half_lives | cam_orbit and cam_config | Orbit owns pivot binding, aim, limits, sweep cache and displayed arm |
| Frame, new, rotation, margin, limits, half_life, outside_count, targets_read, reset_work | cam_frame and cam_config | Frame owns sample validity, retained positions, fit, lag, displayed projection and counters |
| Shake, new, max, max_translation, max_rotation, frequency, inner, inner_mut | cam_shake, cam_config and child slot zero | Shake owns one child, noise parameters and trauma sample. The host lends the typed child |
| Blend, of, between, blend_to, cut_to, is_blending, elapse_to | cam_blend and cam_config | Blend owns the source and destination slots, interruption, curve and elapsed count |
| Director, new, blend, cut_on_switch, live, is_blending, blend_nodes, rig_mut, elapse_to | cam_director and cam_config | Director owns indexed children, active index and one transition including a fixed source across interruption |
| refusal.rs templates, fragments and frame_lens; Lens::validate and clamp_f32 panic text | cam_refusal, cam_message and cam_arguments in refusal.lsrk and message.lsrk, with base 006 `base_display` for f32 | K selects the refusal, renders every byte of its panic text (f32 Display and Debug, integers, lens Debug) and lists its delivery arguments. The host raises the text, or converts the list to core's `Refusal`, keeping each distinct delivered string once (interned) because `Refusal` holds `&'static str` |
| seeded on each rig and CameraFault | cam_config fault tag, declaration order starting at one | Instance local, except deliberately shared test motion and clearance |
| CameraFault variants IgnoreDeadZone, BoundsOnCenter, BoundsUnrotated, IgnoreClearance, ClearanceWrongSegment, FrameWholeView, FrameBreaksLimit, FrameWalksTwice, FrameSkipsUnchanged | tags 1–9 | Follow, Orbit and Frame |
| StatefulShake, ShakeEmptyStepsInner, ShakeEmptySkipsCut, BlendLongArc, BlendSkipsFrom, BlendInterruptDropsRunning, ZeroBlendSkipsReset, CutSkipsReset | tags 10–17 | Shake, Blend and reset paths |
| CloneSharesMotion, CloneSharesClearance, DirectorSkipsInactive, DirectorStickyCut, DirectorNestsBlends, DirectorSwitchJumps, DropCut, DropMoving, SnapBelowResolution, StepPastAim | tags 18–27 | Copy, selection, shot publication and smoothing |

## Run the checks

Use the port environment's `LASER`, `LASER_LEAN_CHECK`, `K_PIN` (or
`LASER_PIN`), `EXACT3_PIN` and `RUSTUP_TOOLCHAIN`. Set `RUST_TREE` to the
pinned Exact3 root for comparisons. See [evidence.json](evidence.json)
for both commits and the Rust version. The harness uses Bash, Python 3,
Cargo, clang, Node and the compiler's wasm linker. The build-only path
needs no Rust source. It uses the same committed K join on both hosts.

The first line of stdout gives the unique work directory. All generated
files go there, including `evidence.json`, `benchmark.json` or `audit.tsv`
as applicable. Set `CARGO_TARGET_DIR` and `LASER_CACHE_DIR` to reuse caches.
Without them the check uses temporary storage. The files in this checkout
are reviewed snapshots. Running a check leaves them unchanged.

| Command | Result |
|---|---|
| `./check.sh build` | Verify both targets with Lean. Build a static library, native example and freestanding wasm module. No Rust tree required |
| `./check.sh` | Also regenerate and compare the vectors, run the three K builds, exercise both exports, render every recorded Rust panic text in K on all three builds and wasm32, reject the named faults in oracle/faults.py, run the camera and session suites, compare traces, panic text and generated inputs, detect skipped calls and write evidence.json |
| `./check.sh audit` | Additionally run kmutate on each first-party K file: every condition and arithmetic fault and 40 constants chosen with seed 1 (`oracle/sweep.py`). Each candidate library must pass `oracle/mutant.sh`: the vectors, texts and typed refusals, the private tests, the unit tests, the traces, the generated comparisons and the random rig trees. Only changes explained in mutation-survivors.tsv may survive. Takes hours |
| `./check.sh bench` | Run one warmup and seven alternating release pairs of the unchanged 600-tick example. Prints samples and writes benchmark.json |

For a separate entry count, run `python3 oracle/reach.py "$workdir"` using
the directory printed by a completed default check. It requires clang's
profiling runtime and a matching `llvm-profdata` on PATH (or set
`LLVM_PROFDATA`). It profiles the emitted code while running the example,
integration tests and internal tests, and fails if a first-party function
has zero calls. An entry count alone says nothing about branch coverage.

The native executable writes the bytes returned by `cam_print`. The
wasm shim translates the checked result of `cam_camera_digest` to the
example's no-argument `camera_digest() -> u64`. Both examples run the
script in K, including the fixed scene, six rig types and SipHash.
Only the timing comparison runs the original Rust script on both sides
to hold world setup, simulation, calls and digesting constant.

## ABI and state lifetime

A rig occupies 200 little-endian u32 words. `codec.lsrk` names each word.
Create it with a zeroed input and operation 5. The first argument selects
Follow (1), Orbit (2), Frame (3), Shake (4), Blend (5), Director (6) or
a framed child (7). Keep the returned value opaque. A call needs disjoint
state and destination slices, 50 argument words and an optional word
slice for query data. Durations and slice lengths are u32, ticks, work
counts and seeds are u64. Float fields cross as IEEE binary32 bits.

| `cam_call` operation | Meaning |
|---|---|
| 1–4 | Step, reframe, reframe with previous shot, cut |
| 5–9 | Construct, look rotation, bounds, seed fault, private blend test |
| 10–16 | Offset, look from, rotation, dead zone, half-life, lead, bounds |
| 17–20 | Orbit distance, pitch limits, replace clearance, distance half-lives |
| 21–26 | Margin, limits, reset work, shake translation, rotation, frequency |
| 27–34 | Blend to, cut to, elapse, director blend, cut on switch, borrow a child, retain an interrupted blend, pull shared test motion |

Step and projection arguments start with size, safe rectangle, tick,
reduced motion, revision, world tick, instance equality and a flag asking
K to request the world stamp. Word 15 records presence. Words 16–32 hold
the completion or previous shot, with previous cut and motion in 33–34.
A shot consists of translation, quaternion, scale, lens tag, size, near,
shift, cut and moving. A successful answer begins at destination word 183.

| Result | Action |
|---|---|
| 0, 1 | Publish, or report absence and retain the prior shot if supplied |
| 10–15 | Read admitted position, aim, clearance, frame targets, trauma or director choice |
| 16–18 | Step, project or cut the child at word 3 |
| 19 | Release the completed source and publish |
| 20–25 | Replace, replace and cut, retain the previous blend, share motion, share clearance or insert a destination |
| 26–29 | Child reframe or reframe_shot, world stamp without or with the world tick |
| 30–33 | Drop source and cut destination, reset to destination, step or cut the enclosed rig |
| 100 and above | Refuse. The destination holds the state as K wrote it before the refusal, with the operation ended, because a Rust panic keeps every field a rig wrote before it; the host commits it for a rig operation and discards it for a builder, which Rust consumes. Words 183 to 189, over the reply, carry code, argument identity and payload on a domain refusal. 255 denotes malformed protocol |

Service a read or child request and resume the same operation on the
returned continuation. Builder results are terminal. K chooses sample
reuse, publication and work accounting. A frame row has three words,
a trauma row one. `cam_collect` returns the used length in its low word.
A high word requests a larger loan and retry of the same row. All ones
rejects an invalid or unrepresentable loan. The adapter checks director
lengths before converting them to u32. Director choices and indices use
both words of the original 64-bit index. Before each request that may
panic (a child, or a callback the caller supplied) the host keeps K's
state with the operation ended, so a panic there keeps what the wrapper
had written, as Rust's does. Partial batches and intermediate
states stay private until completion. Cancellation drops these values.
A completed external callback or child operation cannot be rolled back.
There is no asynchronous cancellation API in the Rust crate.

The adapter performs Rust trait dispatch, typed queries and pose admission,
world-token equality, buffer loans, handle movement, cloning, locking for
seeded faults, cleanup, and raising a refusal: it panics with the bytes K
rendered, or builds core's typed `Refusal` from the argument list K chose.
It holds no message template and formats no value. It exposes the original getters
by reading K fields. Game code supplies arbitrary aim, clearance, trauma
and selection callbacks. The K library does no system I/O.

## Scope of the evidence

`oracle/record.py` links the unmodified crate. Rust generates 142 rectangle
cases, 1,169 calls and completions, 125 panic texts with the typed refusal
of each, 209 boundary texts and 13 digest prefixes. The three K builds run
all the rectangular and rig rows, render every recorded panic text and
typed refusal, run the private protocol tests and the first three
prefixes (92 tests). Optimized native and wasm32 also run all 13 prefixes
through tick 600; wasm32 replays the 1,311 rows and renders the 334 texts. The
complete integration suites run on native. A separate recording facade
re-executes the original public tests and internal projection tests
against both subjects. It compares 139 ordered binary traces, retaining
lengths and SHA-256 in `oracle/traces.json`. Computed floating-point NaNs
compare by class (R4). Other float results compare by bits, including signed
zeros. Copied input words retain their raw bits. Two clamp tests exercise
game-data alone and the Send test checks trait bounds only.

The adapter reruns both vector generators. Their results and every
panic message must match the pinned Rust programs. Built for typed
delivery, the same programs record each `Refusal` Rust raises
(`oracle/*.typed`); the K replay compares K's argument list and texts
with them, and the adapter must raise equal values. The crate's own unit
tests also run against K through a dynamically linked binary.
The seeded numeric generator compares 1,262,144 inputs each for
`safe_rect` and `look_rotation` and reports the first difference in hex.
`oracle/text.rs` compares K's refusal text with `format!` for five
templates on 1,002,604 generated values. `oracle/fuzz.rs` builds 20,000
seeded random rig trees (all six rigs and callers' own rigs, nested,
random configuration and seeded faults) and drives each through 40
random operations under random views, including ones that refuse every
lens; a panic is recorded and the same rig continues, so what each side
keeps after a refusal is compared too. Stock and adapter transcripts must
be equal byte for byte. `oracle/depth.rs` nests 1,024 to 8,192
interrupted blends on an 8 MiB thread, and `oracle/alloc.rs` requires
caught refusals to keep no heap memory, ordinary and typed. Camera has no text or
byte parser. A separate test makes each of the seven K exports, the seven step paths
and 33 other operations return early (47 probes), and requires
the probe that depends on it to notice both that K was not called and
that its answer changed.

The scratch overlay retains the original examples, test files, inline
test modules, doctests and CameraFault declaration. The adapter replaces
the production camera modules. The observer separately compiles the
stock blend helper for one expected value in reframing_tests. The
integrated replacement does not link that helper.

There are 2,367 first-party K lines (15 files) and 2,597 vendored K lines.
The adapter uses 1,015 Rust lines plus 73 lines of shared packing. The
other Rust harnesses (vector programs, edges, generator, depth, allocation,
text and digest comparisons, observers) use 3,885 lines. The replay and
driver files under oracle comprise 462 K, 813 Python, 45 shell, 79 JS
and 71 C lines, including both example shims. The check and join scripts
add 68 shell lines. Bindings are generated in scratch.
See [research.md](research.md) for limitations and the benchmark.
