# Metal binary archives

| Rust | K | Ownership |
|---|---|---|
| key_for | gm_archive_key | K hashes the OS build, GPU name, family mask and ordered artifact digests. |
| envelope and payload | gm_archive_seal and gm_archive_payload | K lays out the record, checks both identity and seal and publishes the admitted span. |
| load and save | gm_open_cached and gm_serialized | K chooses a hit or miss and a successful save, refusal or failed write. The host keeps the retained object and error text. |
| Archive, Collection, Origin, Saved, install_archive and save_archive | gm_archive_io | K selects the next lock, identity check, rename or removal request. The host holds Metal and file handles, locks and native descriptors. |

Coverage records the implemented subset. Use `./check.sh` for differential
evidence and the parent check for the real Metal and painter suites.

The gm_archive_io continuation selects lock, inspection, checked removal,
rename and metadata acquisition. Rust issues those requests, retains the
file lock to the terminal reply and formats host errors. The reference
replays all three outcomes at each request and changes each identity word
independently. The Rust collection, native load and save and staging
directory still own their lifetimes. The wire adapter switches to a sequence of
64 KiB loans when an input exceeds a single window.

The first sweep found that corrupting magic without resealing also
failed the checksum. Two additional records have valid checksums with
bad magic or a one-byte overlap between key and seal.

Scaffolding includes 584 Rust oracle lines and 227 Rust adapter lines.
The [parent inventory](../README.md#scaffolding) also counts overlay edits.

## Saved files and adapter checks

Saved::matches now calls gm_revision before a metadata request and after
the response. The host supplies Path equality and eight metadata words
including the sign, seconds and nanoseconds of modification time. A missing
time has its own tag. The reference extracts the original Saved method,
varies each field separately and observes whether it asked for metadata.

The group check changes K replies in a scratch library and tests each
production adapter against those replies. For each entry it then compiles
a second adapter that calls the changed K and returns the original Rust
body's answer. All twelve must fail their named assertions. The parent check
runs each archive and registration case alone and observes completed
bindings across threads. See oracle/cases.json for required calls. A
registration case covers its command stream through the queue scan.
Sixteen archive cases and four registration cases also require
gm_library_key and gm_variant_find from [validation](../validation/README.md).
Rust still verifies and publishes the whole shader registration batch.

## Cache and serializer completions

The [adapter](oracle/adapter/callbacks.rs) uses the shared callback
module through the joined library. An SDK error and a caught exception
both yield a cache miss. The single native candidate moves to the
loaded archive only if K returns token 1.

On a serializer error, the host gets the diagnostic and tries writing
the probe file. Only a successful probe permits the SDK error-chain
inspection. K allows the refusal path only for a recognized consumed
payload in a writable stage. Rust still tests for the missing backing
file. gm_archive_io controls removal under the original path lock and
checks both identity words. A failed save retains the original file.

The [case manifest](oracle/cases.json) requires successful calls in
the isolated archive and registration tests. The parent check forces
a cache miss, a failed save in place of a refusal and a refusal in
place of a failed save. Each must fail its corresponding upstream test.
The group check also substitutes a stock answer after the changed K
operation in each of the two new adapters.

## Wide archive records

The build joins the full byte-identical base digest and gm_stream.lsrk
in scratch. This keeps the compression function file-private and the
vendored file unchanged. K holds eight chaining words, a partial block
and a u64 byte count. It decides the header, padding, digest, admitted
span and checksum match. Rust lends the input windows and concatenates
the requested prefix, original payload and seal into the returned Vec.

The generated run compares both paths against a million Rust keys,
envelopes and admissions. Seven additional sizes cross one or more loan
boundaries. The large hash consumes 65,536 repeated 64 KiB windows plus
129 bytes and compares the result with the pinned Rust compression and
finalization code. This exercises the 4 GiB carry without allocating a
4 GiB Vec. The Metal check separately verifies the actual dispatch at
the loan cutoff and checks all three wide-path bypasses.

## Timing and memory

From the Metal directory run `archive/check.sh` and then
`python3 archive/oracle/measure.py` with the same CARGO_TARGET_DIR.
The [paired samples](oracle/stream-baseline.csv) exclude one warm-up
pair and alternate which implementation starts first. Each process
hashes eight 4 MiB messages and prints the final digest. The runner
compares the results and records elapsed nanoseconds and peak process
RSS, including the input. The median was 99.92 ms for K and 102.21 ms
for Rust. Peak RSS was 6,193,152 bytes for both on this shared machine.

From the Metal directory set RUST_TREE to the pinned Rust workspace,
run `./check.sh build` and run `python3 archive/oracle/measure.py callbacks`
with the same CARGO_TARGET_DIR. The [callback samples](oracle/callback-baseline.csv)
use the actual stock and joined completion paths with synthetic SDK and
filesystem responses. Each sample processes 240,000 opens and 240,000
saves. Seven measured pairs followed one warm-up pair. Median time was
14.871 ms for Rust and 14.896 ms for K. K took longer in six pairs.
Median process peak RSS was 2,146,304 bytes for Rust and 2,162,688 for K.
These measurements exclude device setup, native serialization and disk I/O.

Run `python3 archive/oracle/measure.py callback-noise` to compare the
same Rust path in both processes. The [seven control pairs](oracle/callback-noise.csv)
had a median absolute difference of 9.527 ms. That exceeds the median
paired K minus Rust difference of 4.441 ms. These runs cannot establish
a performance advantage for either implementation.
