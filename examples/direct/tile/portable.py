"""Check the exported portable K ABI on the replay cases at both placements."""
import ctypes as c
import json
import sys

from oracle import cases, expected

Word = c.c_uint32
Pointer = c.POINTER(Word)


class Slice(c.Structure):
    _fields_ = (("ptr", Pointer), ("len", Word))


def guarded(words, skip):
    storage = (Word * (len(words) + 48))()
    offset = 16 - (c.addressof(storage) // 4) % 16 + skip
    storage[:offset] = [0x12345678] * offset
    end = offset + len(words)
    storage[offset:end] = words
    storage[end:] = [0x98765432] * (len(storage) - end)
    address = c.addressof(storage) + offset * c.sizeof(Word)
    assert address % 64 == 4 * skip
    return storage, offset, Slice(c.cast(address, Pointer), len(words))


def main(path):
    transpose = c.CDLL(path).laser_transpose
    transpose.argtypes = (Slice, Slice, Pointer)
    transpose.restype = Word
    total = 0
    for i, (src, dst) in enumerate(cases(), start=1):
        want, words = expected(src, dst)
        for skip in (0, 1):
            a, _, x = guarded(src, skip)
            b, at, y = guarded(dst, skip)
            before, after = a[:], b[:]
            after[at:at + len(words)] = words
            result = Word(0xdeadbeef)
            status = transpose(x, y, c.byref(result))
            if status or result.value != want or a[:] != before or b[:] != after:
                raise ValueError(f"case {i}, offset {skip}, status {status}, result {result.value}")
            total += 1
    print(json.dumps({"abi": "laser_transpose", "cases": total, "offset_bytes": [0, 4]}))


if __name__ == "__main__":
    main(sys.argv[1])
