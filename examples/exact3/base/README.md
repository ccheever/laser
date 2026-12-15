# Shared Exact3 foundations

Experimental portable K. Import public functions from sibling files, e.g.
`from "text.lsrk" import base_compare`. All names below have the
`base_` prefix. Lengths and indices are u32, byte totals u64. A call borrows
its inputs synchronously. Callers own, publish and release result storage.
Discard unfinished work on a trap. Rust under oracle/ supplies only tests
and measurements. There are no assigned Exact3 source files.

| File | Rust counterpart | K interface and owner | Evidence |
|---|---|---|---|
| text | slice cmp, windows, split, ASCII case, str::from_utf8, chars, Unicode case | compare, find, split, ascii, validate, scalar, case. Caller owns offsets, buffers and cursor | compare only, oracle/thin.txt |
| number | u64/i64/f32/f64 FromStr, Display | integer, digits, float, display. K owns scratch, caller keeps bits | planned |
| order | sort_by_key, partition_point | sort32, sort64, sort_signed, lower32, lower64, lower_signed. K writes stable permutation, keys stay put | planned |
| table | HashMap get, insert, remove | map64, map_bytes. K owns probing and mutation in zeroed caller slots, byte keys reference an immutable blob | planned |
| vector | Vec push, extend, pop, truncate | bytes, records. K owns Arena growth and drop during a command batch, caller keeps snapshot | planned |
| codec | LowerHex, from_str_radix, base64 STANDARD | hex, unhex, encode64, decode64. K checks capacity and syntax | planned |
| json | serde_json::from_slice and to_vec | json, quote. K owns nesting, validation, string decoding and serialization | planned |
| digest | sha2 Digest | sha256, sha512. K owns padding, compression and state | planned |

Each module will have a three-arm test, seeded differential and source mutation.
See [research](research.md) for timing and verification scope. No adoption decision.
