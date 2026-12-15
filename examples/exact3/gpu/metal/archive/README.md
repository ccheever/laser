# Metal binary archives

| Rust | K | Ownership |
|---|---|---|
| key_for | gm_archive_key | K hashes the OS build, GPU name, family mask and ordered artifact digests. |
| envelope and payload | gm_archive_seal and gm_archive_payload | K lays out the record, checks both identity and seal and publishes the admitted span. |
| Archive, Collection, Origin, Saved, install_archive and save_archive | gm_archive_install, gm_archive_save and gm_archive_discard | K chooses when to reuse, stage, publish, reject or discard. The host holds Metal and file handles, locks and native descriptors. |

Coverage records the implemented subset. Use `./check.sh` for differential
evidence and the parent check for the real Metal and painter suites.
