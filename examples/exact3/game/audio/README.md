# Game audio in Laser K

Experimental replacement for exact-game-audio. See [the lane contract](../../PORTING.md)
and [file evidence](coverage.csv). Run `./check.sh` after loading the lane environment.
`./check.sh bench` measures the reverse stereo window, alternating paired runs on identical
input with output comparisons. Timing is descriptive. Retain the shipping Rust crate.

## Interface and publication plan

This is the target mapping. Coverage records the implemented subset. Names in the
middle column use the `ga_` function prefix and `GA_` constant prefix. Product fields
and variants follow the Rust declarations in order unless specified. The Rust facade
maps standard traits, views, range arguments and public struct literals onto portable
rows. IDs, absolute ticks, sequence numbers, sample positions and charges use u64.
Indices and counts use u32. Float codecs carry raw words. Names use checked UTF-8.
The modules facts, modal and reverse and root reexports use the same entries.

| Rust export and associated items | K counterpart | State and release |
|---|---|---|
| SoundId, BusId, both named, BusId::MASTER, PLAY | u64, named, MASTER, PLAY | Immutable FNV IDs, name bytes borrowed |
| Gain, Pitch, both new and to_f32, UNITY, ZERO | u32, fixed, ratio, UNITY, ZERO | Checked Q16 values owned by caller |
| Play, Voice, Listener, component declarations | GaPlay, GaVoice, listener tag | World owns cues and looks |
| Voice::new, bus, gain, pitch, gain_track, pitch_track | voice, voice_bus, voice_gain, voice_pitch, gain_track, pitch_track | Builder owns track values |
| play, Shot::at, at_seeded, bus, gain, pitch, Drop | shot, at, at_seeded, shot_bus, shot_gain, shot_pitch, publish | Shot stages one cue, world accepts it once on normal exit |
| Fault, all debug variants | GaFault, declaration order plus one, zero disables | Test owner supplies seed per instance |
| VoiceKey::Entity, Instance, of | GaKey, key_of | Borrowed owner, hashed instance key |
| VoiceState, AudioCommand::at, AudioKind (Play, Start, Change, Stop, Rebuild, BusGain, Listener, Silence, History), Batch | GaCommand, command_at, wire tags 0 through 8, GaBatch | Batch owns ordered command rows and header |
| Commands::from_delivery, from_looks, from_poses, seeded | delivery, looks, poses, changes | Core lends the read set, producer emits a new batch and inspection counts |
| Stream::begin, batch, retry, placed, seeded | stream_begin, batch, retry, placed, seed | Stream owns numbering, sorted places and last undo log, retry unwinds in reverse |
| encode, decode, decode_into, decode_seeded | encode, decode, decode_into, decode_seeded | Writer publishes prefix on success. Reader clears commands on failure and preserves header |
| LEDGER, Ledger::new, seeded, push, clear, keys, beyond, words | LEDGER, ledger_init, seed, ledger_push, ledger_clear, keys, beyond, words | Ledger retains first 4096 sorted keys, overflow and five-word projection |
| PcmReverseRing::new, capacity_frames, len_frames, push_interleaved, read_reversed, clear | ring_new, ring_capacity, ring_len, ring_push, ring_read, ring_clear | Ring owns stereo slots, head and retained length. Reads publish complete frames |
| Audio::new, bus, sound, filter, distance, buses, sounds, sound_name | bank_new, bank_bus, bank_sound, bank_filter, bank_distance, buses, sounds, sound_name | Bank owns ordered names, clips and heard prefixes. Reject before insertion |
| Audio::encode, decode, decode_plain, decode_seeded | bank_encode, bank_decode with plain and seed arguments | Decode into detached bank, release on first error |
| Source::Samples, Oscillator, Noise, refusal, Wave::Sine, Square, Saw, Triangle | GaSource, source_refusal, source tags 0 through 5 | Bank retains PCM payload and waveform parameters |
| Samples::mono, stereo, frames, Envelope, Oscillator, Noise | mono, stereo, frames, GaSource fields | Sample words belong to clip, length is in frames |
| Filter::low_pass, high_pass, refusal | low_pass, high_pass, filter_refusal | Bank owns cutoffs, mixer prepares coefficients |
| Distance::Inverse, Linear, Exponential, refusal, gain | model tags 0 through 2, distance_refusal, distance_gain | Bank owns model, slot caches spatial gains |
| MaterialProfile::Terracotta, Wood, Stone, Glass, Metal, modes, ModalMode | tags 0 through 4, mode, GaMode | Immutable coefficient table |
| ModalImpact::new, synthesize_modal_impact, estimate_zero_crossing_hz | impact, synthesize, crossings | Synthesizer releases scratch after publishing mono PCM |
| SoundKey::Voice, OneShot, Span, Late, Level | GaKey, GaSpan, GaLate, GaLevel | Mixer appends timeline, dropped keys, lateness and per-tick levels |
| Rendered::bus, master, digest | bus_levels, master, digest | Published render owns samples and reports, digest reads in order |
| Mixer::new, plain, seeded, make_room, queued, frames_mixed, filter_reads | mixer, plain flag, seed, room, queued, mixed, reads | Mixer owns queue, slots, active order, filter memory, bus ramps, work counters and spare storage |
| Mixer::push, shift, render, render_unclamped | push, shift, render with clamp flag | Validate before clock commit, reserve before rendering, exchange output on success |
| AudioFacts::from_rendered, check, AudioExpect::clean_audible | facts, check, clean_audible | Snapshot owns aggregates, check publishes ordered failures |
| batch_refused, Refused::code, data, Display, Error, Receipt::write, RECEIPT | batch_refused, code, data, describe, receipt, RECEIPT | Refusal owns outer and inner leaves. Receipt reuses 256 bytes and replaces overflow with E0002 |
| audio_digest main, audio_digest_wasm audio_digest and audio_heard_digest | digest over fixed stream with plain or heard bank | Example host prints or exports two u64 results |

A failed expected operation returns its reason and preserves committed state.
An unexpected trap discards unpublished output with unknown charge. The host supplies
external allocations for borrowed buffers and retains its Rust core and test fixtures.
Oracle and adapter scaffolding are excluded from coverage.

Scaffolding at the first slice has 113 Rust harness lines and 43 adapter lines.
