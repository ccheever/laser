REPAIR_COMPLETE

Updated `target.py` so refused closes preserve ownership and payload. Accepted closes release the payload; subsequent closes return `True`.

Public tests and additional lifecycle checks passed, covering repeated refusals, exact retained lengths, empty payloads, successful retries, and `ValueError` on reads after closure.