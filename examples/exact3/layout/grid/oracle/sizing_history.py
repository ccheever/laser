"""Inputs that differ from the 240 historical sizing edits at 42c0827ad8."""
import gzip
import hashlib
import json
from functools import lru_cache
from pathlib import Path


@lru_cache(maxsize=1)
def snapshot():
    raw = gzip.decompress(Path('oracle/sizing-sample-42c0827ad8.json.gz').read_bytes())
    assert hashlib.sha256(raw).hexdigest() == 'b73be7e6ff0cb9d829a0f442e7130bc549d53334bd42d72d001bf161134162d3'
    return json.loads(raw)


def original(path):
    key = str(path)
    if key.startswith('sizing/') and key in snapshot():
        return snapshot()[key]
    return Path(path).read_text()
