"""Freeze a bounded, deterministic subset. Check it against fresh Rust every run."""
import gzip
import hashlib
import struct
import sys
from pathlib import Path
from check import D, pairs
from vectors import packed

def stream():
    yield (D/"edges.bin").read_bytes()
    seen=set()
    for row,alt in pairs():
        current=alt or row
        # Keep all distinct non-document requests and short corpus examples.
        if row[4]==b'documents' and len(current[5])>256:
            continue
        blob=packed(current)
        seen.add(blob)
    yield from sorted(seen,key=lambda blob:(len(blob),blob))

def count_vectors(data):
    i=n=0
    while i<len(data):
        i+=36+sum(struct.unpack_from("<5I",data,i+16))
        n+=1
    if i!=len(data) or n==0:
        raise ValueError("corrupt corpus")
    return n

if __name__=="__main__":
    path=Path("oracle/vectors.bin.gz")
    data=b"".join(stream())
    if sys.argv[1:]==["--write"]:
        path.write_bytes(gzip.compress(data,compresslevel=6,mtime=0))
    if gzip.decompress(path.read_bytes())!=data:
        raise SystemExit("committed mutation corpus differs from the pinned reference")
    print("matched",count_vectors(data),"committed vectors",hashlib.sha256(data).hexdigest())
