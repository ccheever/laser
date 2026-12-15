# Game audio in Laser K

Experimental port of exact-game-audio at Exact3 fa6a2bcc. See the
[lane contract](../../PORTING.md), [file evidence](coverage.csv),
[measurements](research.md) and [recorded checks](evidence.json).

## Build and check

Use Bash with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and an absolute
CARGO_TARGET_DIR set. The check uses the existing Clang, LLVM ar, rustc,
Cargo, Node and Python tools. Set RUST_TREE to the pinned Exact3 root
containing game/audio. The lane environment supplies defaults. No K
source is generated from the Rust tree at build time.

* `./check.sh build` builds the K library for native64 and wasm32 with
  Lean. This mode needs no Exact3 checkout. Rustc locates the Wasm linker.
* `./check.sh` also runs the Rust oracle, compares the checked-in fixture
  bytes, runs three-arm differential tests and mutations, executes the Wasm
  exports, compares the native example and tests the disposable Cargo
  overlay. The overlay and logs stay in CARGO_TARGET_DIR/game-audio.
  Only a successful run replaces evidence.json.
* `./check.sh bench` prints nine alternating pairs for the reverse stereo
  window. The workload checks output equality between timed samples.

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
| play, Shot::at, at_seeded, bus, gain, pitch, Drop | builder operations 0 through 3 and 6, seed_point, publish | Shot stages one cue, world accepts it once on normal exit |
| Fault, all debug variants | u32 tag in declaration order plus one, zero disables | Test owner supplies seed per instance |
| VoiceKey::Entity, Instance, of | row words 3 and 4, key_of | Borrowed owner, hashed instance key |
| VoiceState, AudioCommand::at, AudioKind (Play, Start, Change, Stop, Rebuild, BusGain, Listener, Silence, History), Batch | command_at, declare, wire tags 0 through 8, five-word batch header | Batch owns ordered command rows and header |
| Commands::from_delivery, from_looks, from_poses, seeded | delivery, changes, look, listener, pose, declare | Core lends the read set, producer emits a new batch and inspection counts |
| Stream::begin, batch, retry, placed, seeded | stream_begin, stream_room, batch, retry, placed prefix, seed_stream | Stream owns numbering, sorted places and last undo log, retry unwinds in reverse |
| encode, decode, decode_into, decode_seeded | wire_room, wire, writing and seed flags | Writer publishes prefix on success. Reader clears commands on failure and preserves header |
| LEDGER, Ledger::new, seeded, push, clear, keys, beyond, words | LEDGER, ledger_init, ledger_push, ledger_clear, ledger_words, ledger_equal, state words 0 and 1 | Ledger retains first 4096 sorted keys, overflow and five-word projection |
| PcmReverseRing::new, capacity_frames, len_frames, push_interleaved, read_reversed, clear | ring_new, ring_capacity, ring_len, ring_push, ring_read, ring_clear | Ring owns stereo slots, head and retained length. Reads publish complete frames |
| Audio::new, bus, sound, filter, distance, buses, sounds, sound_name | bank_room, register operations 0 through 3, row prefixes, lookup | Bank owns ordered names, clips and heard prefixes. Reject before insertion |
| Audio::encode, decode, decode_plain, decode_seeded | bank_encode, bank_decode with plain and seed arguments | Decode into detached bank, release on first error |
| Source::Samples, Oscillator, Noise, refusal, Wave::Sine, Square, Saw, Triangle | GaSource, source_refusal, source tags 0 through 5 | Bank retains PCM payload and waveform parameters |
| Samples::mono, stereo, frames, Envelope, Oscillator, Noise | source_defaults, frames, GaSource fields | Sample words belong to clip, length is in frames |
| Filter::low_pass, high_pass, refusal | source_defaults, filter_refusal | Bank owns cutoffs, mixer prepares coefficients |
| Distance::Inverse, Linear, Exponential, refusal, gain | model tags 0 through 2, distance_refusal, distance_gain | Bank owns model, slot caches spatial gains |
| MaterialProfile::Terracotta, Wood, Stone, Glass, Metal, modes, ModalMode | tags 0 through 4, mode, GaMode | Immutable coefficient table |
| ModalImpact::new, synthesize_modal_impact, estimate_zero_crossing_hz | impact_defaults, impact, synthesize, crossings | Synthesizer releases scratch after publishing mono PCM |
| SoundKey::Voice, OneShot, Span, Late, Level | key words, span, close, levels, report rows | Mixer appends timeline, dropped keys, lateness and per-tick levels |
| Rendered::bus, master, digest | bus_match, digest | Published render owns samples and reports, digest reads in order |
| Mixer::new, plain, seeded, make_room, queued, frames_mixed, filter_reads | mixer with plain and seed, room, queue_room, count | Mixer owns queue, slots, active order, filter memory, bus ramps, work counters and spare storage |
| Mixer::push, shift, render, render_unclamped | push, shift, render with clamp flag | Validate before clock commit, reserve before rendering, exchange output on success |
| AudioFacts::from_rendered, check, AudioExpect::clean_audible | facts, check, finding, clean_audible | Snapshot owns aggregates, check publishes ordered failures |
| batch_refused, Refused::code, data, Display, Error, Receipt::write, RECEIPT | offset, arity, argument, display, receipt, RECEIPT | Refusal owns outer and inner leaves. Receipt reuses 256 bytes and replaces overflow with E0002 |
| audio_digest main, audio_digest_wasm audio_digest and audio_heard_digest | audio_digest, audio_heard_digest, replay | Example host prints or exports two u64 results |

## Ownership and limits

K chooses growth requests, sets logical lengths, maintains the live prefix
of the queue, sorts slots, advances the clock and publishes counts. A push
checks the batch before committing it. A render requests capacity before
changing the timeline. A failed reservation is reported to K. Expected
refusals preserve committed state except under explicit seeded faults.
A trap discards unpublished work with unknown charge.

The Cargo facade still allocates and drops Vec storage, owns Rust borrows,
projects public structures, holds Arc sample data and mirrors CueKey and
Entity views. Core owns world iteration, admitted poses and cue delivery.
Rust uses its compile-time IDs, static mode slices and component derives.
The runtime mixer, admission logic, codecs, filters, synthesis and refusal
formatting all execute in K. The standalone digest examples use K fixed
arrays throughout. The shared Wasm target cannot link a growable Arena.
Those differences are recorded as partial ownership in coverage.csv.

The fixed order in modules joins the audio and shared sources. The header
in oracle/prepare.sh selects the shared UTF-8 helpers, math definitions and
sampling expansion. Types shared by the audio modules live in types.lsrk.
Core's frozen file is retained verbatim in vendor/core. An incompatible
native ABI for borrowed views and record-valued calls still requires
a single compilation unit.

## Size and evidence

There are 2,793 lines of audio K including the generated sampling module.
The example and replay files add 47 K lines including fixture literals.
The differential harness has 932 Rust lines, 204 Python lines, 43 shell
lines and 21 JavaScript lines. The adapter has 1,961 Rust lines, 84 Python
lines and an 18-line shell driver. This includes explicit conversions for
each refusal and command. The top-level check and Clang wrapper are
separate. Generated ABI files, vendor copies and all harness and adapter
code are excluded from ported source totals.

The complete unmodified Cargo tests run on native builds. The three-arm
check uses bounded vectors. The 96,000-frame streams run on native and
Wasm. The Pilot step budget prevents replaying those streams in one test.
The manifest gives a rung for the tested behavior of each row. A partial
row at rung 3 still requires the host support documented above.
