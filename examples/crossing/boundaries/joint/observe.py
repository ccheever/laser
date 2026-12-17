"""Compare the two named, linked operations and their Rust consumer loops."""
from pathlib import Path
import re
import subprocess
import sys

K = "direct_value_cardinality"
RUST = "hand_value_length"


def body(text, name):
    _, listing = text.split(f"<_{name}>:\n")
    return re.findall(r"^[0-9a-f]+:\s+([0-9a-f]{8})\s", listing.split("\n\n")[0], re.M)


def callers(text, name):
    windows = []
    for section in text.split("\n\n"):
        if "measure" not in section.split("\n")[0]:
            continue
        rows = section.splitlines()
        for i, row in enumerate(rows):
            if not row.endswith(f"<_{name}>") or not re.search(r"\bbl\s+", row):
                continue
            # Compare from the load of a live set through the loop back
            # edge, omitting only BL whose target has a different address.
            surrounding = rows[i-4:i] + rows[i+1:i+5]
            windows.append([line.split()[1] for line in surrounding])
    return sorted(windows)


def observe(path):
    text = subprocess.check_output(["llvm-objdump","-d",path], text=True)
    words = body(text,K)
    windows = callers(text,K)
    print(path.name, "same function", words == body(text,RUST), *words)
    print(path.name, "same consumer", windows == callers(text,RUST), len(windows), *windows[:1])
    assert len(words) == 14 and words == body(text,RUST)
    assert windows and windows == callers(text,RUST) and all(len(w) == 8 for w in windows)


if __name__ == "__main__":
    for i in range(4):
        observe(Path(sys.argv[1])/f"{i}-apps")
