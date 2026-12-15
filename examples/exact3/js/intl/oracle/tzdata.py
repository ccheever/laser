"""Only the small Rust-generated replay fixtures need subsets of the K table."""
from pathlib import Path
from struct import pack, unpack_from

def database():
    line = Path('vendor/chrono_tz.lsrk').read_text().split('=b"')[1].split('"')[0]
    return bytes.fromhex(line.replace('\\x',''))

def subset(db, names):
    count = unpack_from('<I',db)[0]
    buf = bytearray(pack('<I',len(names)))
    data = bytearray()
    for i in range(count):
        a, n, b, rows = unpack_from('<4I',db,4+16*i)
        name = db[a:a+n]
        if name not in names:
            continue
        p = 4+16*len(names)+len(data)
        buf += pack('<4I',p,n,p+n,rows)
        data += name + db[b:b+16*rows]
    assert len(buf)==4+16*len(names)
    return buf+data
