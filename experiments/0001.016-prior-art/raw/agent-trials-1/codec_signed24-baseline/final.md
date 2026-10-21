REPAIR_COMPLETE

Fixed inclusive minimum encoding, sign decoding at `0x800000`, and invalid offset validation. Encoding remains exactly three big-endian bytes; decoding preserves absolute next offsets and allows trailing data.

Public tests and additional boundary, round-trip, range, truncation, and offset checks passed.