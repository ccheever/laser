# Types store/web needs from other crates

| Type | Owner crate | K needed | Rows waiting | Lines |
|---|---|---|---|---|
| `exact_store_files::FileLayer` requests and replies (`read`, `read_into`, `write`, `flush`, `advise`) | exact-store-files | Its request and reply as `pub record` (`SflRequest`, `SflReply` in `store/files/types.lsrk` are private), so `shared/io.lsrk`'s `SwIo` can be retired for the owner's form | store/web/src/lib.rs, store/web/src/native/runs/mod.rs, store/web/src/maintenance.rs, store/web/src/native/runs/hold.rs, store/web/src/native/runs/relocate.rs, store/web/src/native/runs/values.rs, store/web/src/native/runs/clean.rs | 6689 |
| `exact_store_files::Refusal` (`NotFound`, `ShortRead`, `NoSpace`, `Host`, `AccessDenied`) | exact-store-files | A `pub record` of status and reason code for a refused request, the `SflReply.reason` the port already decodes | same rows as above | 6689 |
| `exact_store_api::Refusal` and its reasons | exact-store-api | A `pub record` of refusal kind and reason code; store/web maps K codes to it in every adapter today | none held partial by it alone | 0 |

The vendored K copies in `vendor/api` and `vendor/files` are from
snapshot 75f76676 and hold no `pub record`. They are replaced when the
owners publish shared records.
