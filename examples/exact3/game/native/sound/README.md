# game/native/sound in Laser K

This experimental port is partial. The table covers the public Rust surface. See [coverage.csv](coverage.csv) for the highest evidence rung of each file.

| Rust interface | K counterpart | Ownership |
|---|---|---|
| DELAY, SLOTS, ROOM, RETRY, HELD, BLOCK, Seed | Rust configuration and fault tags, K credit and retry limits | per-open configuration |
| ring, Sender.send, send_during, Receiver.recv, spins | ns_capacity, ns_send, ns_recv, ns_spin | K chooses slot and publication, host performs atomic operations and owns opaque T |
| Format, Make, Told, Output.open, told, pause, close, wake_by | ns command and completion tags | host retains callback and wake handles |
| Tape, Recorder.new, tape, lose, complete, call, player, Output impl | ns_record, ns_call | recording owns pending generations, callback and sample buffer |
| Callback.fill, player | ns_commands, ns_stride, ns_mix, ns_done | audio thread owns player and borrowed frames |
| Event, Counts.player, callbacks, latency, format, event, largest | ns_count | host provides shared atomic cells |
| Count, Player, Sound | player and sound imports | dependency state |
| consumer, Heard.new, held, counts, seed, Consume.take, volume, suspend, wake_by, finish | ns_begin, ns_complete, ns_offer, ns_sent, ns_silenced, ns_suspend, ns_finish | world thread owns generation, queue credit, retry and reporting |
| Platform.start, pause, Stream, Lost, Cpal | ns_platform | host owns CPAL stream and callbacks |
| System.new, waits, seed, Output impl, Drop | ns_worker, ns_system, ns_pause_error, ns_started | worker owns stream and pending commands |
| sounding main | ns_launch | launcher owns window |

A zeroed seven-word array lives in Heard. K advances generation, retry ticks, first-refusal state, queue phase, rate, outstanding sends and the queue's refusal flag. The callback lends its interleaved output exclusively. The generated mixing function is checked for no allocation. A declined send leaves credit unchanged. Rust supplies the mutex and atomic operations and retains the command buffers, counters, reader, deferred Make closure, stream, Tape and player. The output worker lends a second three-word array to K for the pending request, generation and occupancy. Rust receives the commands and executes the requested host operations. Rust still drives held playback and parts of diagnostic reporting. Rung 3 covers the K decisions called at run time, with exact-game-guide as the dependent.

## Running

Load the pinned port environment and export RUST_TREE pointing at the Exact3 root. Run these commands from this directory. The harness writes build products under CARGO_TARGET_DIR and leaves the reference tree alone.

| Command | Purpose |
|---|---|
| `./check.sh` | Verify Lean, require exact reference vectors, run all three test builds, run wasm32 in Node, seed faults and run the adapter. Record evidence.json. |
| `./check.sh k-only` | Build and replay the committed vectors without a Rust tree. |
| `./check.sh harvest` | Refresh committed vectors from Rust and run the checks. |
| `./check.sh bench` | Print seven paired measurements and refresh baseline.json. |

The harness has 716 lines of Rust, Python and JavaScript, including 356 Rust lines. The adapter has 370 additional lines including its installation scripts. The committed vectors and contract probes occupy 838 lines. All of these counts exclude generated bindings. None count as ported code.

NsQueue and NsMessage in fields.lsrk describe pending opens and notifications. K owns order, allocation from the free list and publication. Rust grows the backing slices and keeps Make closures and owned diagnostic strings in indexed slots.

NsTurn in the same file owns action order and note selection for Consume.take. K requests two notification drains around open, reads the world through Sound, and selects the batch end and publication. Rust still owns the live Sound, Reader, dynamic Output and the audio library's Refused display implementation. K writes both window messages.

NsLoss retains the generation and one-shot flag for the loss callback. ns_builder requests one of the two typed CPAL builders and ns_platform_error writes the window's diagnostic using the foreign library's description. The stream and foreign callbacks remain host objects.

NsBlock holds the callback's frame and command counts and current request. K selects the next action after each receive, render and refusal completion. The adapter borrows input bytes, invokes Player and OutputVolume, passes opaque Vec handles between endpoints and stores into OnceLock and atomics.

NsPublish retains the cursor and slot through send or receive. K orders the write, user callback, publication and seeded retries. The host lends the slots under their original locks, transfers generic T and executes atomic loads, increments and stores.

Generated mix comparisons use the exact f32 bits including signed zero. NaNs compare by class under WORKAROUNDS R4.
