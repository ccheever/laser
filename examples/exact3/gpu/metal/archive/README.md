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
directory still own their lifetimes. The wire adapter uses contiguous
u32 loans. It cannot represent the full Rust usize range.

The first sweep found that corrupting magic without resealing also
failed the checksum. Two additional records have valid checksums with
bad magic or a one-byte overlap between key and seal.

Scaffolding includes 241 Rust oracle lines and 102 Rust adapter lines.
The [parent inventory](../README.md#scaffolding) also counts overlay edits.
