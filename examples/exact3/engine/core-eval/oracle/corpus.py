"""Serialize the reference vectors deterministically for independent fault runs."""
from pathlib import Path
import gzip, os, struct, sys

def pack(directory):
    buf=bytearray()
    for f in sorted(directory.glob('*.bin')):
        data=f.with_suffix('.data')
        table=data.read_bytes() if data.exists() else b''
        rows=f.read_bytes()
        if f.stem=='rem':
            # Match ce_held_bits in replay.lsrk on both CPU architectures.
            rows=bytearray(rows)
            pos=0
            while pos<len(rows):
                pos+=44+sum(struct.unpack_from('<IIII',rows,pos+28))
                bits=struct.unpack_from('<Q',rows,pos-8)[0]
                if bits & 0x7fffffffffffffff > 0x7ff0000000000000:
                    struct.pack_into('<Q',rows,pos-8,0x7ff8000000000000)
        size=8192 if f.stem=='link' else 32768 if f.stem=='record' else 2048
        buf.extend(struct.pack('<III',len(rows),len(table),size))
        buf.extend(rows)
        buf.extend(table)
    return bytes(buf)

if __name__=='__main__':
    corpus=pack(Path(os.environ['S'])/'ref/vectors')
    stored=Path('oracle/vectors.gz')
    if sys.argv[1:]==['--record']:
        stored.write_bytes(gzip.compress(corpus,mtime=0))
    else:
        assert corpus==gzip.decompress(stored.read_bytes()),'pinned oracle corpus differs'
