"""No answer in time is no answer. A prover that is too slow for some of the questions must never make `stops` say that something is wrong: every way in which it can be late is tried."""
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))

import stops  # noqa: E402

FLOATS = '#undef stops\nbool f(f64 x) { return times_f64(x, x) >= 0; }\nvoid question(void) { AT(5); f(1); COMES_BACK }'
WORDS = "#undef stops\nvoid question(void) { AT(5); COMES_BACK }"


def prover(late, returns, open_):
    """One that is late for the questions that `late` finds. The others it answers as they are asked."""
    asked = []

    def ask(text, seconds):
        asked.append(text)
        if re.search(late, text):
            return seconds
        return {"on": [], "guess": [], "open": [["5"]] if open_ and "ASKED(x) 0" not in text else [], "back": stops.BACK in text and returns, "looked": 1, "calls": [], "again": []}
    return ask, asked


bad = 0
for text in FLOATS, WORDS:
    for late in "$^", "define ROUGH\n", "COMES_BACK __CPROVER", "SAYS\\(k\\) 1", ".":
        for returns in True, False:
            for open_ in False, True:
                ask, asked = prover(late, returns, open_)
                got = stops.answered(ask, text, 9)
                told = isinstance(got, dict) and not got["back"]                # "nothing ever comes back from it"
                surely = not returns and any(stops.BACK in x and not re.search(late, x) for x in asked)
                if told and not surely:
                    bad += 1
                    print(f"late for {late!r}, and it {'comes' if returns else 'never comes'} back: `stops` says that nothing ever does")
                if late == "$^" and (not isinstance(got, dict) or got["back"] != returns):
                    bad += 1
                    print(f"with all answers it doesn't know that it {'comes' if returns else 'never comes'} back")
sys.exit(bad > 0)
