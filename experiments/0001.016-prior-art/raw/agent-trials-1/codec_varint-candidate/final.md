REPAIR_COMPLETE

Updated `target.py` to validate offsets, enforce the ten-byte and uint64 limits, and reject truncated or non-minimal encodings while preserving trailing bytes and absolute next offsets.

Public tests and additional boundary, canonicality, overflow, truncation, and offset checks passed.