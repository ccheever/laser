"""Generate the finite sRGB domain with round-to-nearest binary32 operations."""
from decimal import Decimal
from struct import pack, unpack


def f(x):
    return unpack('<f', pack('<f', float(x)))[0]


def linear(i):
    value = f(i / 255)
    if value <= f(.04045):
        return f(value / f(12.92))
    base = f(f(value + f(.055)) / f(1.055))
    return f(Decimal(base) ** Decimal(f(2.4)))


def table():
    raw = b''.join(pack('<f', linear(i)) for i in range(256))
    rom = ''.join('\\x%02x' % byte for byte in raw)
    return ('// 256 binary32 sRGB samples. Reproduce with oracle/linear.py.\n'
            'const CE_LINEAR: Slice[u8]=b"' + rom + '"\n')


if __name__ == '__main__':
    print(table(), end='')
