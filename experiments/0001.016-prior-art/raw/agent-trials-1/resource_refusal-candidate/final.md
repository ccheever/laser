REPAIR_COMPLETE

Updated `target.py` so refused closes preserve ownership and payload. Accepted closes release payload; subsequent closes return `True`.

Public tests passed, plus lifecycle checks covering repeated refusals, empty payloads, successful release, retained byte counts, and `ValueError` on reads after close.