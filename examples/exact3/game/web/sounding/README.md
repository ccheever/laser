# web/sounding

Interface plan. See coverage.csv for verified subsets. The host owns the lifetime of borrowed storage and commits successful requests.

| Rust | K | State and publication |
|---|---|---|
| Args (bodies, rest, panic_at, paused), Default | sounding_setup | immutable arguments |
| Ears, Hum.pitch, Orbit, list | sounding_setup, sounding_tick | World stores transforms and pitch |
| FLASH, PERIOD, IDENTITY | sounding_identity, sounding_tick | immutable IDs and period |
| sounds | sounding_source, sounding_sample | bank receives oscillator, noise and PCM specifications |
| Sounding, Game.registration, setup, tick, present, view | sounding_setup, sounding_tick, sounding_voice | Drift and World host requests, K owns script and orbit |
| WebGame.producers, identity | sounding_identity, sounding_producer | host keeps renderer |
| web and sound exports, kept, rollback | sounding_exports | host ABI and store |
| schema, sounds examples | sounding_schema, sounding_names | host supplies page schema and stdout |
| Data derives | host type bridge | core owns codecs |

Run ./check.sh with the pinned environment and RUST_TREE pointing to the Exact3 checkout. Use ./check.sh bench for paired samples.
