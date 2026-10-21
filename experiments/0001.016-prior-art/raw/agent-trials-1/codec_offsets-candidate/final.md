REPAIR_COMPLETE

Updated `target.py` to validate the absolute payload end and return the absolute next offset, preventing silent truncation.

Public tests and boundary checks passed, covering prefixes, trailing bytes, consecutive frames, empty and maximum-length payloads, incomplete frames, and invalid offsets.