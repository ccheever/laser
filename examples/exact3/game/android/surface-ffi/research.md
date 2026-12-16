The property double supplies the complete Android buffer. The original module and K agreed on a million inputs. JNI and AAudio still need a device.

The AAudio harness compiles the original cfg-gated module with local type doubles and linked NDK symbols. It observes create, setter values, open, delete, rate, control status, disconnect notifications, close and final Arc count. The release step is inferred from that final count. No device timing, callback races or real JNI calls are exercised. Host time and generic callback slots remain outside K. Compare the alternating decimal SDK workload by seven paired wall-clock samples including the generated call boundary. Process peak RSS includes startup.

The separate adapter now replays the same calls with K generating each setup and teardown request. The mock records both executions and requires byte-identical traces. Its no-device symbols are test doubles only. The shim retains raw pointer conversions, Arc lifetimes, atomics and callback invocation. All six error paths also compare the complete refusal text.

The 14 stream traces include negative and null results, an invalid rate, zero rate, cleanup failure and separate start, pause and stop failures. The error formatter uses game/data signed decimal formatting from math/vendor/game-data. The NDK constants and exact error prefixes are local to the port. The first property sweep missed the absence of a NUL in a full buffer. The updated vector covers that case.

## Measurements

One million SDK parses with alternating 28 and 34. The table gives medians of seven alternating optimized pairs with matching checksums. See baseline.json for raw samples. Linux process peak RSS includes startup and can reflect the parent high-water mark. It does not isolate heap allocation.

| Arm | Wall time in ms | Peak RSS in KiB |
|---|---:|---:|
| Rust | 15.471 | 18048 |
| K | 14.241 | 18048 |

## Fault injection

The full check runs the fixed edits in oracle/mutations.json. The separate kmutate runs in oracle/sweeps.tsv sampled each implementation file. No sample timed out. Use `kmutate FILE.lsrk --root . --run "python3 oracle/sweep.py FILE.lsrk"` to replay the relevant tests for one file. The sweep selects tests that reach that file and retains their transitive calls. The original SDK and AAudio sweeps used the entire suite with `./check.sh replay`. See mutation-survivors.tsv for each equivalent edit.

| Source | Seeded | Refused | Equivalent |
|---|---:|---:|---:|
| sdk.lsrk | 40 | 40 | 0 |
| aaudio.lsrk | 40 | 39 | 1 |
| errors.lsrk | 38 | 37 | 1 |
stream.lsrk had 31 refusals in 32 attempts. bridge.lsrk had 40 refusals in 40 attempts. The original mutation observations used Laser 3214567e49a7c269f30b969994aa3e2fde1541a2.

K now retains the original error through cleanup in AsStream and decides when the atomic exchange warrants a wake. The mock NDK produced 4,096 additional generated traces and 14 fixed open traces. The positive adapter matched the original. Returning the correct Rust control answer preserved all generated traces but removed the as_control witness. A separate invalid pending value checks the entry contract during mutation testing.

## Window transfer and registration

The same mock symbols run the unmodified module and the shim. The 4,096 generated window and registration sequences compare pointer identity, clone, pointer access, ownership transfer, both drop orders, generic hosted product, VM and signed return code. The million SDK queries compare results by input position and include every byte at the start, every terminator position, overflow and missing termination. The property double checks the exact key and the initial buffer. Short loans are tested separately.

The witness counted three bridge advances for each window and two per registration. It also checked one query and parse per property. Replacing the complete shim with the original Rust module and returning the Rust control answer produced identical effects but lost all four required witnesses. The 40 sampled edits to bridge.lsrk were refused. There is no physical JNI loader or Android target in these results.
