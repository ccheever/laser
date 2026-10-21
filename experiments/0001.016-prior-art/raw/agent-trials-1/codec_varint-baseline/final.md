REPAIR_COMPLETE

Updated `target.py` to validate offsets, enforce the 10-byte/u64 limit, and reject truncated and non-minimal encodings while preserving absolute next offsets and trailing bytes.

Public tests passed, plus checks covering 16,534 values, truncations, invalid offsets, non-minimal encodings, and all 256 tenth-byte values.