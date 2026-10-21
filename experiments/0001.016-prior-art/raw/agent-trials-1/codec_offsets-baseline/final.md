REPAIR_COMPLETE

Updated `target.py` to validate the absolute payload end and return the absolute next offset.

Public tests passed, along with checks for prefixes, trailing bytes, invalid offsets, truncated frames, empty and maximum-length payloads, and sequential frames.