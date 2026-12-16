# Game audio in Laser K

Experimental port of exact-game-audio at Exact3 fa6a2bcc. See the
[lane contract](../../PORTING.md), [file evidence](coverage.csv),
[measurements](research.md), [audit response](AUDIT-RESPONSE.md) and
[recorded checks](evidence.json).

## Build and check

Use Bash with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and an absolute
CARGO_TARGET_DIR set. The check uses the existing Clang, LLVM ar, rustc,
Cargo, Node and Python tools. Set RUST_TREE to the pinned Exact3 root
containing game/audio. Set RUSTUP_TOOLCHAIN=1.100.1 and K_PIN to the
revision of the LASER executable. If set, LASER_PIN must agree with
K_PIN. The report records the executable hash and rustc version.
If the reference is an unversioned copy, set EXACT3_PIN to the
original revision. No K source is generated from Rust at build time.
The check disables release LTO so the standalone rustc clients can
link the Cargo output. It checks the three base files against the
latest published snapshot in the repository. An isolated crate export
uses the committed snapshot 007 hashes. Set EXACT3_BASE_SNAPSHOTS to
the published snapshot directory to compare an export byte for byte.

* `./check.sh build` builds the K library for native64 and wasm32 with
  Lean. This mode needs no Exact3 checkout. Rustc locates the Wasm linker.
* `./check.sh` also runs the Rust oracle, compares the checked-in fixture
  bytes, runs three-arm differential tests and mutations, executes the Wasm
  exports, compares the native example and tests the disposable Cargo
  overlay. Separate clients compare public outputs in debug and release,
  exercise all seven byte readers on one million generated inputs each
  and require two individual bypass failures for every adapter entry:
  one when the entry returns early and one when its answer is perturbed.
  `oracle/large.sh` compares stock and overlay on inputs of up to
  4 GiB. Each client peaks at 8.4 GB resident. The overlay and logs stay
  in CARGO_TARGET_DIR/game-audio.
  A successful run writes `$CARGO_TARGET_DIR/game-audio/evidence.json`.
  The committed copy records a prior run. No tracked file is updated
  by the check.
* `bash oracle/full.sh` runs both complete example digests after
  either build. It gives Pilot 200 million steps and records the
  three-arm results in the build directory's full.json.
* `./check.sh bench` prints nine alternating pairs for the reverse stereo
  window. The workload checks output equality between timed samples.
* `bash oracle/codec_bench.sh`, after a check, prints five alternating
  stock and overlay runs of four codec workloads (batch and bank encode
  and decode). Each run reports medians of nine repetitions and an
  output hash. research.md records one run.

## Repeating the fault sweep

Run `python3 oracle/sweep.py "$CARGO_TARGET_DIR/new-audio-sweep"` with
a fresh output directory. It invokes kmutate on every local implementation
including the replay and both example exports, using the default seed and
40 edits per file where available. It prints the counts on stdout and
checks the identities of all survivors against
[the equivalence notes](mutation-survivors.tsv). It reports timeouts
separately. The regular check runs its own targeted mutations.

The check does not re-sweep. [oracle/sweep.tsv](oracle/sweep.tsv) keeps
one row per swept file with its counts, the compiler pin of the sweep
and the sha256 of the K file as it was swept. Rows swept this round also
name their raw kmutate table under oracle/sweeps/ and its sha256.
check.py fails when a swept file's hash differs from its row, when a
raw table disagrees with its counts, or when a table's survivor is
missing from the equivalence notes. A file whose K changed is swept
again with `kmutate FILE --root . --max 40 --jobs 2 --fast
'AUDIO_PILOT=... bash oracle/seed.sh' --run 'bash oracle/seed.sh'`.

For one module, use
`kmutate mixer.lsrk --root . --run 'bash oracle/seed.sh'`.
Each invocation uses the files in its temporary copy. The default runner
uses laser test. Set AUDIO_WASM=1 to include both full example digests
in Node. The sweep selects this mode for oracle/digest.lsrk.

To repeat the faster Pilot sweep, set AUDIO_PILOT to the absolute path
of an executable built from oracle/runpilot.rs. This optional driver
needs the compiler checkout's release rlibs and their matching rustc.
For the recorded build these were made by the installed stable toolchain.
The Rust reference stays on 1.100.1. From the crate directory in Bash run

```bash
d="$(dirname "$LASER")/deps"
args=()
for name in ir pilot syntax; do
  for file in "$d"/liblaser_"$name"-*.rlib; do
    args+=(--extern "laser_$name=$file")
  done
done
export AUDIO_PILOT="$CARGO_TARGET_DIR/audio-pilot"
rustc +stable --edition 2021 -L "dependency=$d" "${args[@]}" oracle/runpilot.rs -o "$AUDIO_PILOT"
python3 oracle/sweep.py --jobs 3 "$CARGO_TARGET_DIR/new-audio-pilot-sweep"
```

## Function entry coverage

After the check, `python3 oracle/entries.py` uses the same optional
compiler rlibs and matching stable rustc. The driver emits checked C
for the joined suite and adds a flag at each local function entry in
scratch. It runs every test and verifies both full-length digests. Any
untouched local function fails this separate audit. The flags measure
function entries only. The main check runs uninstrumented code.

## Public interface

The middle column omits `ga_` on functions and `GA_` on constants.
Portable command rows contain 32 u64 words. Sound rows contain 24.
The Rust facade maps standard traits, views, range arguments and public
struct literals onto those rows. IDs, absolute ticks, sequence numbers,
sample positions and charges use u64. Indices and counts use u32. Float
codecs carry raw words. Names use checked UTF-8. The modules facts, modal
and reverse and root reexports use the same entries.

| Rust export and associated items | K counterpart | State and release |
|---|---|---|
| SoundId, BusId, both named, BusId::MASTER, PLAY | u64, named, master and exact.audio.play FNV names | Immutable FNV IDs, name bytes borrowed |
| Gain, Pitch, both new and to_f32, UNITY, ZERO | u32, fixed, ratio, UNITY, ZERO | Checked Q16 values owned by caller |
| Play, Voice, Listener, component declarations | Play and Voice command rows, listener tag | World owns cues and looks |
| Voice::new, bus, gain, pitch, gain_track, pitch_track | builder operations 0 through 5 | Builder owns track values |
| play, Shot::at, at_seeded, bus, gain, pitch, Drop | builder, shot_begin, shot_reply, shot_end, seed_point | Shot stages one cue, world accepts it once on normal exit |
| Fault, all debug variants | u32 tag in declaration order plus one, zero disables | Test owner supplies seed per instance |
| VoiceKey::Entity, Instance, of | row words 3 and 4, voice_key, key_of | Borrowed owner, hashed instance key |
| VoiceState, AudioCommand::at, AudioKind (Play, Start, Change, Stop, Rebuild, BusGain, Listener, Silence, History), Batch | command_at, declare, wire tags 0 through 8, five-word batch header | Batch owns ordered command rows and header |
| Commands::from_delivery, from_looks, from_poses, seeded | delivery, changes, query_next, look, scan_row, mark, query_listener, query_place, declare | Core lends the read set, producer emits a new batch and inspection counts |
| Stream::begin, batch, retry, placed, seeded | stream_begin, stream_room, batch_finish, retry, placed prefix, seed_stream | Stream owns numbering, sorted places and last undo log, retry unwinds in reverse |
| encode, decode, decode_into, decode_seeded | wire_begin, wire_read, wire_write, wire_reason, writing and seed flags | K requests windows with u64 offsets. Writer publishes prefix on success. Reader clears commands on failure and preserves header |
| LEDGER, Ledger::new, seeded, push, clear, keys, beyond, words | LEDGER, ledger_init, ledger_apply, ledger_clear, ledger_snapshot, ledger_equal, ledger_beyond | Ledger retains first 4096 sorted keys, overflow and five-word projection |
| PcmReverseRing::new, capacity_frames, len_frames, push_interleaved, read_reversed, clear | ring_request, ring_bind, ring_capacity, ring_len, ring_loan, ring_push, ring_output, ring_read, ring_clear | Ring owns stereo slots, head and retained length. Reads publish complete frames |
| Audio::new, bus, sound, filter, distance, buses, sounds, sound_name | bank_new, bank_room, register operations 0 through 3, bank_text, bank_samples, bank_span, lookup | Bank owns ordered names, clips and heard prefixes. Reject before insertion, copy names and samples in parts |
| Audio::encode, decode, decode_plain, decode_seeded | bank_write_begin, bank_write, bank_begin, bank_step with plain and seed arguments | K requests windows with u64 offsets. Decode into detached bank, release on first error |
| Source::Samples, Oscillator, Noise, refusal, Wave::Sine, Square, Saw, Triangle | GaSource, source_refusal, sound_reason, source tags 0 through 5 | Bank retains PCM payload and waveform parameters |
| Samples::mono, stereo, frames, Envelope, Oscillator, Noise | source_defaults, frames, GaSource fields | Sample words belong to clip, length is in frames |
| Filter::low_pass, high_pass, refusal | source_defaults, filter_refusal | Bank owns cutoffs, mixer prepares coefficients |
| Distance::Inverse, Linear, Exponential, refusal, gain | model tags 0 through 2, distance_refusal, distance_gain | Bank owns model, slot caches spatial gains |
| MaterialProfile::Terracotta, Wood, Stone, Glass, Metal, modes, ModalMode | tags 0 through 4, mode_bank, mode, GaMode | Immutable coefficient table |
| ModalImpact::new, synthesize_modal_impact, estimate_zero_crossing_hz | impact_defaults, impact, modal_finish, synthesize, crossings | Synthesizer releases scratch after publishing mono PCM |
| SoundKey::Voice, OneShot, Span, Late, Level | key words, span, close, levels, report rows | Mixer appends timeline, dropped keys, lateness and per-tick levels |
| Rendered::bus, master, digest | bus_query, named, digest | Published render owns samples and reports, digest reads in order |
| Mixer::new, plain, seeded, make_room, queued, frames_mixed, filter_reads | mixer with plain and seed, room, make_room, queue_room, profile, count | Mixer owns queue, slots, active order, filter memory, bus ramps, work counters and spare storage |
| Mixer::push, shift, render, render_unclamped | push, shift, reserve, render_finish, render with clamp flag | Validate before clock commit, reserve before rendering, exchange output on success |
| AudioFacts::from_rendered, check, AudioExpect::clean_audible | master_index, facts, check, findings, clean_audible | Snapshot owns aggregates, check publishes ordered failures |
| batch_refused, Refused::code, data, Display, Debug, Error, Receipt::write, RECEIPT | offset, refused, refused_same, arity, argument, display, debug, receipt, RECEIPT | Refusal owns outer and inner leaves. Receipt reuses 256 bytes and replaces overflow with E0002 |
| audio_digest main, audio_digest_wasm audio_digest and audio_heard_digest | audio_digest, audio_heard_digest, replay | Example host prints or exports two u64 results |

## Inputs in parts

No length of a wire or bank input passes through a u32. The encoders
and decoders are resumable K state machines (`ga_wire_begin`,
`ga_wire_read`, `ga_wire_write`, `ga_bank_begin`, `ga_bank_step`,
`ga_bank_write_begin`, `ga_bank_write`). Each step names the next window
by u64 start and length and the rows it needs. The host lends exactly
that range. K decodes an item only when the window holds all of it or
reaches the end of the input, so answers and offsets equal a decode of
the whole input. Windows are at least the longest command (100 bytes)
or a sound's fixed fields (64 bytes). A bank row holds the offset and
length of its samples, which the host copies after the decode. Names
and instance keys are hashed in parts. A batch of more than 2^32−1
commands, or a bank section longer than 32 bits, is reported as a
stage the adapter turns into Rust's panic. `Audio::render` still lends
the whole bank data to K (the `mixer.rs` row is partial).

## Ownership and limits

K chooses growth requests, sets logical lengths, maintains the live prefix
of the queue, sorts slots, advances the clock and publishes counts. A push
checks the batch before committing it. A render requests capacity before
changing the timeline. A failed reservation is reported to K. Expected
refusals preserve committed state except under explicit seeded faults.
A trap discards unpublished work with unknown charge.

The caller lends contiguous storage. The Cargo adapter allocates and
drops Vec and Arc backing, translates the public types and maintains
borrowed CueKey and Entity slices from K updates. A render exchanges the
spare buffer only after K publishes its header. K uses indices for names,
clips and queue entries. The standalone examples use fixed arrays. No
growable Arena or borrowed field crosses the native or Wasm ABI.

The reverse ring uses u64 frame counts and positions. K requests
contiguous stereo loans of at most 2^31−1 frames. For a larger ring,
K splits the transfer at the physical wrap or the maximum loan size.
The host allocates one zeroed buffer and lends the indicated ranges.
A request of zero signals an unrepresentable Vec layout. The u64
maximum signals overflow in the stereo sample count. Neither value
can be a valid sample count because the ring holds at least one pair.
The public tests reserve up to 32 GiB of virtual address space for
the largest ring. They touch only the first few frames. K tests
exercise the far end and wrap using small buffers.

The host supplies the debug-assertions flag when it creates a mixer.
K suppresses work counters in release builds. The crossing estimator
uses -1 Hz as a reserved failure result for a nonempty input with an
empty analysis window after the initial guards. The adapter raises the
same slice panic as Rust. K formats Refused Debug, including the
address of the adapter's Display function. Process-specific addresses
are normalized for comparison. The derived Debug view of Audio shows K rows.
Floating-point observations compare NaNs by class and signed zeros by
bits. The math dependency uses libm 0.2.16 and hardware square root.
The distance falloff uses a local binary64 series.

The Shot and command protocols request world observations and publication.
The core store owns its live borrows, private column metadata, debug
counters and actual cue delivery. Rust executes those requests, supplies
admitted poses, reports panic status and implements component derives.
K chooses the next query, orders emissions, counts inspections and
handles cancellation. The adapter also provides static strings and
mode slices from the K tables. The bindings crate alone uses rustc's
`const_eval_select` intrinsic with `RUSTC_BOOTSTRAP=audio_ffi` on the
pinned game toolchain. Rust constant expressions can use the shared
core hash and literal preset views. Ordinary name and mode calls select
K at runtime. A separate dispatch check passes conflicting constant
values and verifies the runtime results.

The fixed order in modules joins the audio and shared sources. The header
in oracle/prepare.sh selects shared UTF-8 helpers, math definitions and
core's float track sampler. Shared audio records live in types.lsrk.
Core's frozen file is retained verbatim in vendor/core. Record-valued
calls still require a single compilation unit.

## Size and evidence

By newline count the 15 local K modules listed in `modules` hold
3,697 lines, and sampling.lsrk adds 55 (vendor copies excluded). The
examples, replay and fixture literals add 47 lines. The differential harness contains 4,557 K,
2,440 Rust, 911 Python, 229 shell and 22 JavaScript lines. The adapter
contains 1,775 Rust, 139 Python and 21 shell lines. The top-level check
adds 67 lines and the Clang wrapper six. Generated ABI files, vendor
copies, tests and scaffolding are excluded from ported source totals.

Twelve sources and both examples are complete under the caller-lent
storage convention. `mixer.rs` and `sound.rs` are partial: some
buffers are still lent as one slice with a u32 length, and the rows
name the sizes where Rust answers and the binding traps. BLOCKERS.md
in the lane names the missing capability (a slice length above u32)
and the lines it holds back. Ten test files are replayed. The four
files of the nested `web` package belong to the web lane and are listed
in [web/coverage.csv](web/coverage.csv). check.py asserts the two tables
split the Rust files between them. All 24 rows here have rung 3 evidence, across
10,199 Rust lines by wc -l. The unchanged Cargo tests and the detailed
traces run natively. Three-arm and Wasm checks use bounded vectors.
The 96,000-frame streams run on native and Wasm. The regular Pilot
suite uses the shorter replays. Both complete streams also pass the
supplementary three-arm run. The verifier reports one precondition
violation on a direct call to a private core helper. See research.md
for the input and the production-path regression.
