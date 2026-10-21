REPAIR_COMPLETE

Updated `target.py` to encode full payload lengths in big-endian order, preserving binary data and trailing zeros. Invalid containers and malformed frames now raise `ValueError`.

Public tests passed, plus checks for empty input, ordering, boundary lengths through 65535, binary payloads, and invalid inputs.