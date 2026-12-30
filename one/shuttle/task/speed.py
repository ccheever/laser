"""Public benchmark. python3 speed.py LIBRARY (Arm64 macOS)."""
import ctypes as C
from pathlib import Path
import random
import struct
import subprocess
import sys
import tempfile
import time

ROOT = Path(__file__).resolve().parent
SEED = 278504
ROUNDS = 11
GOAL = 0.80

# Pass the same function pointers through the same indirect call sites.
# Python draws the cases and times whole batches, never an individual call.
DRIVER = r"""
#include <stdint.h>
typedef int32_t (*Set)(uint8_t *, const uint8_t *, uint32_t);
typedef int32_t (*Pull)(uint8_t *, const uint8_t *, uint32_t, uint8_t *, uint32_t);
typedef int32_t (*Dip)(uint8_t *, uint16_t);
typedef struct {
    const uint8_t *p;
    uint8_t *q;
    uint32_t n, cap, op, mask;
} Call;

int race(Set set, Pull pull, Dip dip, const Call *calls, unsigned count,
         unsigned reps, uint8_t *s) {
    for (unsigned r = 0; r < reps; ++r) {
        for (unsigned i = 0; i < count; ++i) {
            const Call *c = calls + i;
            if (c->op == 1) {
                if (pull(s, c->p, c->n, c->q, c->cap) != (int32_t)c->cap) return 1;
            } else if (c->op == 0) {
                if (set(s, c->p, c->n)) return 2;
            } else {
                if (dip(s, c->mask)) return 3;
            }
        }
    }
    return 0;
}
"""


class Call(C.Structure):
    _fields_ = [('p', C.c_void_p), ('q', C.c_void_p), ('n', C.c_uint32),
                ('cap', C.c_uint32), ('op', C.c_uint32), ('mask', C.c_uint32)]


def workload(bulk):
    r = random.Random(SEED + bulk)

    def setting(tags):
        return b''.join(bytes((tag, r.randrange(32),
                               r.randrange(4 if tag < 16 else 256))) for tag in tags)

    # Each batch starts with a full configuration, hence is repeatable.
    yield 0, setting(range(48)), 0, 0
    for j in range(16 if bulk else 2047):
        if not bulk and j % 7 == 3:
            yield 0, setting(r.sample(range(48), r.randint(1, 6))), 0, 0
        elif not bulk and j % 5 == 1:
            yield 2, b'', 0, r.randint(1, 65535)
        else:
            k = r.randint(16, 32) if bulk else r.randint(2, 10)
            pool = r.randbytes(65536 if bulk else 128)
            buf = bytearray(struct.pack('<H', k))
            size = 0
            for _ in range(k):
                length = r.randint(1024, 4096) if bulk else r.randint(1, 13)
                offset = r.randrange(len(pool)-length+1)
                buf.extend(struct.pack('<BII', r.randrange(16), offset, length))
                size += length
            yield 1, bytes(buf)+pool, size, 0


def benchmark(driver, libraries, bulk):
    rows = list(workload(bulk))
    amount = sum(row[2] for row in rows)
    calls = (Call * len(rows))()
    # All buffers stay alive through all timed runs.
    inputs = [C.create_string_buffer(p) for _, p, _, _ in rows]
    outputs = C.create_string_buffer(amount)
    cursor = C.addressof(outputs)
    for i, (op, p, cap, mask) in enumerate(rows):
        calls[i] = Call(C.addressof(inputs[i]), cursor if cap else None, len(p), cap, op, mask)
        cursor += cap
    unit, work = ('MB/s', amount / 1e6) if bulk else ('calls/s', len(rows))
    functions = [(lib.ds_set, lib.ds_pull, lib.ds_dip) for lib in libraries]

    def run(which, reps):
        state = C.create_string_buffer(96)
        C.memset(outputs, 0xa5 if which else 0x5a, amount)
        args = (*functions[which], calls, len(rows), reps, state)
        start = time.perf_counter()
        before = time.thread_time()
        error = driver(*args)
        elapsed = time.thread_time()-before
        wall = time.perf_counter()-start
        if error:
            raise RuntimeError('unexpected return from ' + ('', 'pull', 'set', 'dip')[error])
        return elapsed, wall, state.raw, outputs.raw

    # Calibrate both sides, using identical repetition counts within a pair.
    reps = 1
    while True:
        a, b = run(0, reps), run(1, reps)
        if a[2:] != b[2:]:
            raise RuntimeError('benchmark output or state mismatch')
        slower = max(a[1], b[1])
        if slower >= .012:
            break
        reps *= min(8, max(2, int(.014/slower)))
    reps = max(1, int(reps * .016 / slower))

    pairs = []
    for round_no in range(ROUNDS):
        # Short adjacent runs smooth out core migration and frequency changes.
        # Charge only running time. Descheduling still counts against the
        # wall budget used for calibration and the watchdog.
        seconds = [0., 0.]
        for turn in range(4):
            first = (turn + round_no) % 2
            a, b = run(first, reps), run(1-first, reps)
            if a[2:] != b[2:]:
                raise RuntimeError('benchmark output or state mismatch')
            seconds[first] += a[0]
            seconds[1-first] += b[0]
        ref, lib = [work*reps*4/t for t in seconds]
        pairs.append((lib/ref, lib, ref))
    ratio, lib, ref = sorted(pairs)[len(pairs)//2]
    passed = ratio >= GOAL
    print('%-8s %12.2f %s   goal %.2f   C %.2f   %.2f%%   %s' %
          ('bulk' if bulk else 'mixed', lib, unit, GOAL*ref, ref, 100*ratio,
           'PASS' if passed else 'FAIL'), flush=True)
    return passed


def race(library, folder):
    shared = Path(folder)/'baseline.dylib'
    # Normally build from source. A judge may distribute the compiled object
    # in place of the C source and still link the driver here.
    source = ROOT/'reference.c'
    if not source.exists():
        source = ROOT/'reference.o'
    subprocess.run(['clang', '-O3', '-mcpu=native', '-dynamiclib', str(source),
                    '-x', 'c', '-', '-o', str(shared)], input=DRIVER, text=True, check=True)
    libs = [C.CDLL(str(shared)), C.CDLL(str(Path(library).resolve()))]
    driver = libs[0].race
    driver.argtypes = [C.c_void_p]*4 + [C.c_uint32, C.c_uint32, C.c_void_p]
    driver.restype = C.c_int
    print('Median paired ratio of %d rounds, thread CPU rates from that pair, target 80%%' % ROUNDS)
    results = [benchmark(driver, libs, bulk) for bulk in (True, False)]
    return 0 if all(results) else 1


if __name__ == '__main__':
    if len(sys.argv) == 4 and sys.argv[1] == '--race':
        sys.exit(race(*sys.argv[2:]))
    if len(sys.argv) != 2:
        sys.exit('usage: python3 speed.py LIBRARY')
    with tempfile.TemporaryDirectory(dir=ROOT) as tmp:
        try:
            child = subprocess.run([sys.executable, __file__, '--race', sys.argv[1], tmp],
                                   timeout=29)
        except subprocess.TimeoutExpired:
            sys.exit('benchmark timed out')
        sys.exit(child.returncode if child.returncode >= 0 else 1)
