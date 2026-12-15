"""Record both runs relative to exact binary64 rounding. No floating square roots."""
from math import isqrt
from pathlib import Path
from collections import Counter
import struct
import sys
import zlib


def rounded(x, y):
    # Express both operands as integers in units of 2^-1074. Adjacent
    # representable answers have spacing 2^shift in these units.
    def units(b):
        b &= (1 << 63)-1
        e = b >> 52
        return b if not e else ((1 << 52) | (b & ((1 << 52)-1))) << (e-1)
    n = units(x)**2 + units(y)**2
    shift = max(0, (n.bit_length()-1)//2 - 52)
    q = isqrt(n >> (2*shift))
    mid = ((2*q+1) << shift)**2
    q += 4*n > mid or (4*n == mid and q % 2)
    return min((shift << 52) + q, 0x7ff0000000000000)


if __name__ == "__main__":
    folder = Path(sys.argv[1])
    records = bytearray()
    examples = 0
    def words(name):
        return struct.iter_unpack("<Q", (folder / (name+".bin")).read_bytes())
    for i, ((x,), (mac,), (linux,)) in enumerate(zip(words("slopes"), words("mac"), words("linux"))):
        ref = rounded(x, 0x3ff0000000000000)
        assert abs(mac-ref) <= 1 and abs(linux-ref) <= 1
        records.append(3*(mac-ref+1)+(linux-ref+1))
        if (i<42 and i%2==0) or (mac==linux!=ref and examples<4):
            examples += int(mac==linux!=ref)
            print(i, hex(x), hex(mac), hex(linux), hex(ref),flush=True)
    assert len(records) == 3000042
    print(Counter(records))
    (folder / "platforms.z").write_bytes(zlib.compress(records, 9))
