# Android surface audit response

## F-1 · Platform ownership

Both files are partial at rung 2. In lib.rs K writes the property key and parses the SDK number. The bridge advances a sequence that the Rust adapter also encodes. Rust clones the Owner under ManuallyDrop, transfers it to AndroidWindow, calls __system_property_get and registers the generic hosted product. Mock traces exercise those operations on Linux. No Android device or downstream device integration ran.

## F-2 · A discarded SDK answer

I reproduced S1 in a scratch copy. The old check accepted the call followed by Rust parsing. With the new challenge, that copy failed with `as_sdk: changed K result did not reach caller`.

`oracle/challenge.py` enumerates the ten K calls in the installed adapter. It changes one successful return or output at a time in a separate binding. `oracle/challenge.rs` observes public calls and mock effects on both modules. The ordinary result must equal stock, the challenged result must differ, and publishing the Rust answer after calling K must lose that difference. These checks cover SDK, property selection, JNI, stream creation, callbacks, control and error text. S2 still loses the bridge witness. The normal comparison requires five bridge steps per window and registration pair, plus one query and parse per property.

## Other observations

The reviewer found no different answers. The audit refused 13 of 14 K edits. F10 changes a checked multiply to wrapping. Positive i32 frames doubled are at most 4,294,967,294, which fits u32. The separate audit edit is documented in mutation-survivors.tsv and excluded from the lane sample count. The check compares a million properties, 4,096 bridge sequences, 14 fixed streams and 4,096 generated streams.

F-3 affected the other three crates. The Android mock build uses rustc and local symbols.

## Reproduction and controls

Run `./check.sh` in the pinned environment with RUST_TREE pointing to Exact3. The check passed 52 tests on each K arm and wasm32. `./check.sh k-only` uses the committed inputs without a Rust tree.

The installed source check refused 11 of 11 separately compiled bypasses. Nine used the original body. The stream constructor needs fields that have moved to K, and the message helper is new. Their compiled bypasses stop at entry. This check compares the installed method list and body digests. It cannot alone establish that an output reaches its caller.

The lane recorded 187 refusals in 190 sampled changes. See mutation-survivors.tsv for equivalences. The check verifies the compiler, source lines and the SHA-256 manifest covering K, vendored inputs, the sweep script, vectors, tests and result tables. Observations on unchanged implementations were retained under the same compiler pin. The manifest records the current checkout and cannot retroactively attest to the earlier runs.

The game/data copies match the revision in vendor/data/SNAPSHOT. The two base files match snapshot 007 at this checkout. The check discovers the newest numbered snapshot and compares bytes.
