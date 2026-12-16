# Apple development audit response

Run `./check.sh` with the pinned environment and Rust checkout. `./check.sh k` builds the committed K independently.

## Round three

**Finding 3.** The Linux reviewer stopped during the app-call build. On macOS the full check finished and wrote evidence. Both builds passed 13 default tests, 3 with exact_app_calls and 14 with exact_native. The sets overlap. The native alert also passed in isolation. One million wire envelopes matched serde_json. The two owner traces each matched a million reference operations. Payloads and nested typed codecs still depend on Rust. The selections row stays complete at rung 2.

The reviewer observed a K/Rust ratio near 20 for bind under load. See research.md for the new local pairs and memory measurements. No adoption claim follows from either run.

**Finding 2.** The new sweeps on 3214567e cover `calls.lsrk`, `calls_wire.lsrk`, `ledger.lsrk`, `listener.lsrk`, `selections.lsrk`, `wide.lsrk`. I kept the existing 3214567e samples for `history.lsrk`, `index.lsrk`, `tickets.lsrk` after checking their original input hashes. The expanded manifest distinguishes the two groups. Across this crate 298 of 303 mutations failed the replay, with no timeouts. See mutation-survivors.tsv for equivalent changes.

Each check compares the compiler pin to K_PIN and verifies the digest of the compiler and replay inputs. These include all local and vendored K, tests, vectors, check.sh, check.py, sweep.py, wasm.js and the individual TSV. In scratch copies I changed the compiler and each input category independently. The evidence writer refused each change. All base files still match snapshot 007.

## Round two

**Finding 2, publication ownership.** K chooses the path and window length in `dev_window`. `dev_write` copies each chunk into the private publication and writes both digests. The adapter resizes the result and lends disjoint windows. `test_dev_windows` covers each input length at the boundary and one byte over it, exact capacity, short destination preservation and a longer destination. The probe omits each new binding in turn. The previous compiler's Linux audit ran a 4 GiB + 1 byte table successfully. This run repeats the reduced-limit comparison and logical size checks.

**Finding 4, DM7.** The final work counter accepts scalar lengths. `test_dev_charge_wrap` calls that step at the last non-overflowing product and one past it, then crosses each addition boundary. The checked variant now traps and fails the Wasm replay in `oracle/faults`. This isolates the arithmetic without allocating an impossible publication.

**Listener storage.** `TicketHistory` retains the ended and undelivered cancellation lists in two K arenas per listener. The mixed build uses the generated native owner API. `test_dev_history` checks delayed lookup, consumption, zero, maximum ticket and short output. The original sample accepted two ignored allocation failures and a shift by 31. A private K function now accepts a named operation for write completions. The replay uses separate operations to fail the first or second write. It also tests the high visit bit and the first found bit. The repeat refused all 36 history mutations. The original Rust tests also inspect listener.ended. Its test-only projection now asks K to size and fill an independent snapshot. No duplicate Rust list is retained. The final sweep with this method refused all 40 changes. All three mutations are in oracle/faults. The Rust history probe compares two independent owner slots with Vecs over one million operations. The unmodified listener suite must call the owner and a deliberate omission must fail. Engine capabilities and wire codecs still keep lib.rs partial.

**Intermediate SHA output.** The first wide sample accepted an unconditional digest write. The replay now fills the digest with a sentinel and checks every byte after a non-final block. The repeat refused all 40 mutations. The three decimal output mutations are the only survivors across seven development files.

## Round one

1. **Variable needles.** `dev_matches` checks a digest at an offset byte by byte. The replay uses a separate `dev_same` loop. The only remaining selection calls to `eq_at` have literal magic bytes. See `test_dev_different_bytes`, the binding vectors and the single-byte edits in the wide probe.
2. **Native stage.** The complete run on macOS compared the names of all 14 native cases and repeated the resident alert case in isolation, requiring a successful `dev_disposition` call. See `native_stock`, `native_integrated` and `integration_entries.native_alert` in evidence.json. This does not establish that the cold Linux build fits the auditor's time budget.
4. **Oversized selections.** A scratch binding with its loan ceiling reduced to 65,536 bytes reproduced the old `OverflowTrap`. For larger inputs `dev_wide` sequences verification, copy, binding, checksum and publication. `dev_stream` carries SHA-256 state across aligned windows. Rust lends the requested slices and retains the destination. The reduced ceiling stays in the control binary. Its 127 comparisons include 16 MiB inputs, corrupt binding and trailer bytes, invalid magic and the excess pass. `test_dev_long_blocks` checks final padding. `test_dev_long_work` checks logical lengths around 2^32. No multi-GiB allocation was required or measured.
7. **Listener controls.** The mixed test binaries must record completed K calls. Omitting `dev_submit`, `dev_candidate` or `dev_settle` must fail the corresponding plan, legacy retry or app-call test. The binding controls also omit the wide entry points independently.

The auditor's D7 has no distinguishing input. The direct path's charge fits in u64 even for three full u32 loans. See mutation-survivors.tsv for the bound and the three equivalent decimal writer mutations in the original six-file sample. All 80 mutations of selections and wide were refused. The vendored base files match 006. The listener, typed codecs and retained engine values still need Rust. Only selections reaches rung 2.
