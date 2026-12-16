# Store refusal v1

| Needed by | Rust type | Public K form | File to vendor |
|---|---|---|---|
| store/web | `exact_store_api::Refusal` and its reasons | `SapiRefusal`, `sapi_refusal`, `sapi_refusal_valid`, `sapi_refusal_has_reason` | [shared/refusal.lsrk](shared/refusal.lsrk) |

Copy that one file unchanged beside the importing K source. It has no
imports. Its v1 names, field order and widths are fixed. The record
contains `kind: u32` followed by `reason: u32`.

```text
from "refusal.lsrk" import SapiRefusal, sapi_refusal, sapi_refusal_valid

fn recovery(code: u32) -> SapiRefusal:
	return sapi_refusal(kind: 13, reason: code)
```

The kind is the API status tag. Use the table after decoding any
operation-specific status. For example, pass the result of web's
`sw_file_error` directly. A journal code with 256 added must first
have that offset removed. File-layer tags have a separate numbering.

| Kind | Rust variant | Payload retained by the caller |
|---:|---|---|
| 1 | KeyOutOfBounds | Byte count in detail |
| 2 | ReservedKey | None |
| 3 | BatchOutOfBounds | None |
| 4 | Superseded | Requested epoch in detail, superseding epoch in recorded |
| 5 | Busy | None |
| 6 | Full | None |
| 7 | HostFailure | Reason code |
| 8 | AccessDenied | Reason code |
| 9 | NotAByteStore | None |
| 10 | UnsupportedFormat | Version in detail |
| 11 | DifferentStoreKind | StoreKind in detail (0 numbered files, 1 native directory, 2 SQLite) |
| 12 | DifferentPartition | None |
| 13 | CannotRecover | Reason code |

`sapi_refusal_has_reason(kind)` selects 7, 8 and 13. For those kinds
the producer assigns a code across the full u32 range, including zero.
It keeps the corresponding UTF-8 text available until the consumer has
finished using the refusal. Compare codes only within the same reason
table. For other kinds pass zero. Keep the existing u64 detail and
recorded words alongside the record. For `sapi_display`, use kind as
`SapiResult.status` and lend the resolved text separately.

An invalid pair yields zero in both fields. Zero is never a refusal kind.
Check `sapi_refusal_valid(r)` before accepting a raw record or a constructor
result. Handle success separately. All 13 tags remain available on Wasm.

[Import tests](shared/refusal_tests.lsrk) cover every kind, unknown
tags and reason codes at both ends of the u32 range.
