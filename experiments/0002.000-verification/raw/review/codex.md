CHANGES — frozen packet SHA256 verified: `b3aa0bbf72b93d1b64f529b9d6ba4326403a88abef07999e5505c0057d2a80b6`.

1. **High: cursor normalization admits false source proofs.** In frozen `codec_terms.py:67–72,89`, indexing uses a payload-relative cursor, while `bridge/src/main.rs:344` accepts other indexing expressions. Replacing the high-byte read with `input[0]` is accepted; both arms prove G01–G04, but actual `decode(encode(0))` returns `-9079256848778919936`. Direct cursor use also breaks correspondence: `let high = if offset == 0 { (input[offset] ^ 128) as i64 } else { 0 as i64 }` passes both arms, while actual `decode(encode(-1))` returns `72057594037927935`. Reject noncanonical indices and cursor references outside canonical `input[offset]`, or model their actual coordinates. Add both negative controls.

2. **High: G03 drops the successful-input length guard.** Frozen `load_ir` does not validate `required_remaining`; `decode_terms` ignores `decode.check`. Changing `< 8` to `< 9` is accepted, and both arms still prove G01–G04. An encoded integer has eight remaining payload bytes, so actual decoding immediately returns `None`. Require the frozen `<8` guard or prove its nonfailure for composition inputs; add `<9` as a negative control.

Read-only reproductions used the actual bridge with stdin and frozen proof modules in memory, seed 17 and 5,000 ms timeout. No files were changed.

The lifecycle results reproduced: documented finite graph counts, 89/89 strengthened obligations unsatisfiable, and all four defect controls detected. No additional material finding arose there.

Remaining limits: source/type/primitive translation and Z3 remain trusted; lifecycle induction covers the abstract protocol only. These results establish neither runtime correspondence nor total engineering-cost savings.
