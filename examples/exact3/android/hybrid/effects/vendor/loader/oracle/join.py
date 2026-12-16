"""Join the pinned K sources in dependency order without changing their logic."""
from pathlib import Path
import collections
import re

def join(paths):
    source = "\n".join(Path(p).read_text() for p in paths)
    names = collections.Counter(re.findall(r"^(?:pub )?(?:fn|record|sum|const) (\w+)", source, re.M))
    assert not (dupes := [n for n, count in names.items() if count > 1]), dupes
    return source
