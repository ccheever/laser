# game/native/sound in Laser K

Interface plan. See coverage.csv for what runs today. Outstanding operations and their storage remain with Rust. Run ./check.sh with RUST_TREE pointing at Exact3 and the port tool environment loaded.

| Rust interface | K counterpart | Ownership |
|---|---|---|
| DELAY, SLOTS, ROOM, RETRY, HELD, BLOCK, Seed | ns constants and fault tag | per-open configuration |
| ring, Sender.send, send_during, Receiver.recv, spins | ns_capacity, ns_send, ns_recv, ns_spin | K chooses slot and publication, host performs atomic operations and owns opaque T |
| Format, Make, Told, Output.open, told, pause, close, wake_by | ns command and completion tags | host retains callback and wake handles |
| Tape, Recorder.new, tape, lose, complete, call, player, Output impl | ns_record, ns_call | recording owns pending generations, callback and sample buffer |
| Callback.fill, player | ns_commands, ns_mix, ns_done | audio thread owns player and borrowed frames |
| Event, Counts.player, callbacks, latency, format, event, largest | ns_count | host provides shared atomic cells |
| Count, Player, Sound | player and sound imports | dependency state |
| consumer, Heard.new, held, counts, seed, Consume.take, volume, suspend, wake_by, finish | ns_open, ns_told, ns_hand, ns_suspend, ns_finish | world thread owns generation, queue credit, retry and reporting |
| Platform.start, pause, Stream, Lost, Cpal | ns_platform | host owns CPAL stream and callbacks |
| System.new, waits, seed, Output impl, Drop | ns_system | worker owns stream and pending commands |
| sounding main | ns_example | launcher owns window |
