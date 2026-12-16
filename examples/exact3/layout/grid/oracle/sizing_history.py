"""Inputs that differ from the 240 historical sizing edits at 42c0827ad8."""
import gzip
import hashlib
import json
from functools import lru_cache
from pathlib import Path


@lru_cache(maxsize=1)
def snapshot():
    raw = gzip.decompress(Path('oracle/sizing-sample-42c0827ad8.json.gz').read_bytes())
    assert hashlib.sha256(raw).hexdigest() == 'ca2ed6b6eeac97cc9b6a34710bc0b01337716e68dc60bd105c03438bdbb3c9b0'
    return json.loads(raw)


def original(path):
    key = str(path)
    if key.startswith('sizing/') and key in snapshot():
        return snapshot()[key]
    return Path(path).read_text()
