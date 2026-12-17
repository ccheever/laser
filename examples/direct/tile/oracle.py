"""Replay full 4 by 4 tiles with a row-iterator transpose and independent guards."""
from random import Random

PRIMARY = (1, 8, 63, 256, 4096)
EDGE = (0, 1, 0x7fffffff, 0x80000000, 0xffffffff, 0x55555555, 0xaaaaaaaa, 0x01020304)


def transposed(src):
    out = []
    for start in range(0, len(src), 16):
        rows = [src[p:p + 4] for p in range(start, start + 16, 4)]
        for column in zip(*rows):
            out.extend(column)
    return out


def cases():
    yield [], []
    yield list(range(16)), [0xffffffff] * 16
    yield list(EDGE + EDGE[::-1]), [0] * 16
    for i in range(16):
        marker = [0] * 16
        marker[i] = 0xffffffff
        yield marker, [1] * 16

    rng = Random(480098)

    def words(n):
        return [rng.getrandbits(32) for _ in range(n)]

    for n in (*PRIMARY, 2, 3, 4, 7, 9, 15, 16, 17, 64, 65, 255, 257):
        yield words(n * 16), words(n * 16)
    # Every partial tile, including partial input after a whole tile.
    for n in range(1, 32):
        if n != 16:
            yield words(n), words(n)
    for a, b in ((0, 16), (16, 0), (16, 15), (16, 17), (16, 32), (32, 16), (17, 16)):
        yield words(a), words(b)


def expected(src, dst):
    if len(src) != len(dst) or len(src) % 16:
        return 0, dst
    result = transposed(src)
    assert transposed(result) == src
    return 1, result


def field(words):
    return "[" + ",".join(map(str, words)) + "]"


if __name__ == "__main__":
    for src, dst in cases():
        status, result = expected(src, dst)
        print(field(src), field(dst), "=>", status, field(result))
