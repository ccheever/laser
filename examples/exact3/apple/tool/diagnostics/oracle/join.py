from pathlib import Path
import re

def joined():
    raw = "\n".join(Path(p).read_text() for p in Path("order").read_text().splitlines())
    # The order above already includes each imported base declaration once.
    raw = re.sub(r'^from "[^"]+" import .*$', '', raw, flags=re.M)
    return re.sub(r"^(?:  )+", lambda m: "\t"*(len(m[0])//2), raw, flags=re.M)
