REPAIR_COMPLETE

Updated `target.py` to encode full payload lengths in big-endian order, preserving binary bytes and trailing zeros. Invalid containers and malformed frames now raise `ValueError`.

Public tests and additional checks passed for empty input, ordering, binary payloads, length boundaries, and invalid input.