"""Independent signed integer oracle. No SIMD, sign emulation or truncation."""
from itertools import product
import json
import random

def pack(left, right):
    return (left % 65536) + (right % 65536) * 65536

def expected(left, right, mode):
    center = left + right
    side = left - right
    if mode:
        side *= 2
    else:
        center *= 2
    return pack((center + side) // 4, (center - side) // 4)

def cases():
    rng = random.Random(970612)
    edge = (-32768, -32767, -32766, -16384, -5, -4, -3, -2, -1, 0, 1, 2, 3, 4, 5,
            16383, 32765, 32766, 32767)
    for mode in (0, 1):
        for n in (*range(34), 63, 64, 65, 127, 128, 129, 257, 480, 1024):
            frames = [(rng.randrange(-32768, 32768), rng.randrange(-32768, 32768))
                      for _ in range(n)]
            yield frames, n, mode
        matrix = list(product(edge, repeat=2))
        yield matrix, len(matrix), mode
        for pair in product((-32768, 32767), repeat=2):
            yield [pair]*15, 15, mode
        for k in range(9):
            yield [(0, 0)]*k + [(32767, -3)] + [(0, 0)]*(8-k), 9, mode
        for count, output_count in [(8, 7), (7, 8), (1, 0), (0, 1)]:
            yield [(100, -300)] * count, output_count, mode
    for mode in (2, 4294967295):
        for n in (0, 1, 8):
            yield [(-32768, 0)]*n, n, mode

def array(words):
    return json.dumps(words, separators=(',', ':'))

if __name__ == '__main__':
    for frames, n, mode in cases():
        source = [pack(l,r) for l,r in frames]
        dest = [0x517eaf00+i for i in range(n)]
        valid = len(source)==n and mode in (0, 1)
        want = [expected(l,r,mode) for l,r in frames] if valid else dest
        print(array(source), array(dest), mode, '=>', int(valid), array(want))
