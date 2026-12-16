# Metal binary archives

| Rust | K | Ownership |
|---|---|---|
| key_for | gm_archive_key | K hashes the OS build, GPU name, family mask and ordered artifact digests. |
| envelope and payload | gm_archive_seal and gm_archive_payload | K lays out the record, checks both identity and seal and publishes the admitted span. |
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

Scaffolding includes 504 Rust oracle lines and 200 Rust adapter lines.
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
body's answer. All ten must fail their named assertions. The parent check
runs each archive and registration case alone and observes completed
bindings across threads. See oracle/cases.json for required calls. A
registration case covers its command stream through the queue scan.
This evidence does not transfer shader registration ownership to K.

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
