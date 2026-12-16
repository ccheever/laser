# Native sound audit response

## F-3 · Rust comparison

The auditor lacked Metal. On x86-64 Linux both the original and the adapted sound and guide suites ran with one test thread. The upstream hardware test stays ignored. World turns, loss ordering, queue reuse, ring interleavings, platform completions and the held sample digest compare separately. Bypassing K receive must break the two original ring cases. The review refused N1 through N6 and saw no wrong answer. F-1 and F-2 concern Android.

## Ring size and callback limits

The reviewer identified a narrowing unwrap by inspection. The old conversion panicked at 2³² and the old K entry rejected the new wide input. Capacity, cursor, slot and publication now use u64. The wide test and generated comparison check the arithmetic directly, without allocating billions of mutexes. The new growth request caps each pending row loan at u32::MAX. K requests a new page on saturation. A three-slot page test forces multiple pages, interleaved reuse and draining in order. Rust still holds move-only payloads and closures, typed device handles and synchronized cells.

The callback now counts samples and frames in u64. A command count needs only the first 32 bytes and the full length. The million generated packets exercise both forms. Long renders lend corresponding windows of the two channels, with K performing the sample selection and interleave. The generated comparison forces windows as short as four elements across 8,192 mixes, including non-unit strides. The large-stride test refused an initially surviving guard deletion with an overflow at 2³². Actual multi-gigabyte device buffers were not allocated.

The numeric comparison checks gd_decimal and gd_hex16 on 8,192 values including integer limits. gd_match participates in the platform and notice text probes. The ring, publish, growth, block and handoff implementations received new sweeps.

## Reproduction and controls

Run `./check.sh` in the pinned environment with RUST_TREE pointing to Exact3. The check passed 66 tests on each K arm and wasm32. `./check.sh k-only` uses the committed inputs without a Rust tree.

The installed source check refused 28 of 28 separately compiled bypasses. 13 used the original body. For 10 incompatible bodies and 5 new adapter methods the compiled bypass stops at the entry. This check compares the installed method list and body digests. It cannot alone establish that an output reaches its caller.

The lane recorded 472 refusals in 479 sampled changes. See mutation-survivors.tsv for equivalences. The check verifies the compiler, source lines and the SHA-256 manifest covering K, vendored inputs, the sweep script, vectors, tests and result tables. Observations on unchanged implementations were retained under the same compiler pin. The manifest records the current checkout and cannot retroactively attest to the earlier runs.

The game/data copies match the revision in vendor/data/SNAPSHOT. The two base files match snapshot 007 at this checkout. The check discovers the newest numbered snapshot and compares bytes.
