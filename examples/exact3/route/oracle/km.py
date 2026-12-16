"""Only derive replay data from the vectors in the mutation copy."""
import gzip, hashlib, json, os, struct, subprocess
from pathlib import Path
from replay import encode

s = Path(os.environ["S"])
data = Path("oracle/vectors.jsonl.gz").read_bytes()
cache = s.parent / ("route-" + hashlib.sha256(data+Path("oracle/replay.py").read_bytes()+Path(__file__).read_bytes()).hexdigest() + ".bin")
if not cache.exists():
    with (s/"temporary.bin").open("wb") as out:
        for line in gzip.decompress(data).splitlines():
            req, ref = json.loads(line)
            src, expected = req.encode(), encode(ref)
            out.write(struct.pack("<II",len(src),len(expected))+src+expected)
    (s/"temporary.bin").replace(cache)
with cache.open("rb") as f:
    subprocess.run([s/"check"], stdin=f, check=True, timeout=60)
