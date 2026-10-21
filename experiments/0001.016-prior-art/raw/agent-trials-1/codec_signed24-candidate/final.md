REPAIR_COMPLETE

Updated `target.py` to include the minimum signed value, decode the sign bit correctly, and reject invalid offsets with `ValueError`.

Public tests passed, along with boundary, big-endian encoding, round-trip, trailing-data, absolute-offset, and invalid-input checks.