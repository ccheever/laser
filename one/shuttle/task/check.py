"""Judge only. Run scripts independently, indexed from zero."""
import argparse
import ctypes as C
import json
import os
import random
import selectors
import shlex
import struct
import subprocess
import sys
from collections import Counter

import model


def packet(strips, pool=b''):
    return (struct.pack('<H', len(strips))
            + b''.join(struct.pack('<BII', *d) for d in strips) + pool)


def valid_probes():
    for _ in range(2):
        yield 0, 'set', b'', 0
        yield 0, 'pull', packet([]), 0
    yield 0, 'set', bytes.fromhex('00 01 01 11 02 FE 12 01 05'), 0
    yield 0, 'pull', packet([(0, 0, 2)], b'\1\3'), 3
    yield 0, 'dip', 1, 0
    yield 1, 'pull', packet([], b'free'), 0
    yield 1, 'set', bytes.fromhex('00 01 00 00 00 00 10 00 81 2f 1f ff'), 0
    yield 1, 'dip', 0xffff, 0
    yield 1, 'dip', 0, 0
    yield 1, 'set', bytes.fromhex('0f 1f 07'), 0
    yield 1, 'dip', 0x8000, 0
    yield 0, 'set', bytes.fromhex('01 01 07'), 0
    yield 0, 'pull', packet([(0, 0, 2), (1, 1, 2), (1, 0, 1)], b'abc'), 5
    yield 0, 'pull', packet([(0, 0, 0)]), 0
    yield 0, 'pull', packet([(0, 65536, 1)], bytes(65537)), 1
    yield 1, 'pull', packet([(15, 0, 65537)], b'a'*65537), 65537
    yield 1, 'pull', packet([(15, 0, 0)]*65534 + [(15, 0, 1)], b'Z'), 1
    yield 1, 'set', bytes.fromhex('2f 1f ff') * 21846, 0


def bad_probes():
    for h in ['ff ff ff 00', '30 20 ff', '00 20 08',
              '00 01 01 0f 1f 08 ff 00 00', '2f ff 00']:
        yield 0, 'set', bytes.fromhex(h), 0
    for p in [b'', b'\1', b'\x02\0' + b'\xff'*17, b'\xff\xff']:
        yield 0, 'pull', p, 0
    for strips, cap in [
        ([(16, 4, 1)], 0), ([(0, 4, 0)], 0),
        ([(1, 0xffffffff, 3)], 3), ([(0, 1, 0xffffffff)], 1),
        ([(1, 0, 3), (1, 2, 2), (16, 0, 0)], 1),
        ([(0, 0, 3), (16, 1, 1)], 4), ([(1, 0, 3)], 2),
    ]:
        yield 0, 'pull', packet(strips, b'abc'), cap
    yield 0, 'pull', packet([(1, 0, 65536)]*32768, bytes(65536)), 1
    # Exactly 2^32, yet the packet is only about 360 KiB.
    yield 1, 'pull', packet([(0, 0, 131072)]*32768, bytes(131072)), 0


def settings(r, count):
    buf = bytearray()
    for _ in range(count):
        tag = r.randrange(48)
        buf.extend((tag, r.randrange(32), r.randrange(8 if tag < 16 else 256)))
    return bytes(buf)


def draw(r, hostile):
    op = r.choices(['set', 'pull', 'dip'], [3, 6, 0 if hostile else 2])[0]
    if op == 'dip':
        return op, r.randrange(65536), 0
    if op == 'set':
        p = settings(r, r.randrange(13))
        if hostile:
            p += r.choice([r.randbytes(1), r.randbytes(2),
                           bytes([r.randrange(48, 256)]) + r.randbytes(2),
                           bytes([r.randrange(48), r.randrange(32, 256), 9]),
                           bytes([r.randrange(16), 31, r.randrange(8, 256)])])
        return op, p, 0
    size = r.randrange(1, 129)
    pool = r.randbytes(size)
    ds = []
    for _ in range(r.randrange(1, 10)):
        a = r.randrange(size+1)
        ds.append((r.randrange(16), a, r.randrange(size-a+1)))
    total = sum(d[2] for d in ds)
    cap = total + r.choice([0, 0, 1, 13])
    if hostile:
        j = r.randrange(len(ds))
        i, a, b = ds[j]
        kind = r.randrange(7)
        if kind == 0:
            return op, packet(ds)[:r.randrange(2+9*len(ds))], cap
        if kind == 1 and total:
            cap = r.randrange(total)
        elif kind == 2:
            ds[j] = r.randrange(16, 256), a, b
        elif kind == 3:
            ds[j] = i, size+1, 0
        elif kind == 4:
            ds[j] = i, a, size-a+1
        elif kind == 5:
            ds[j] = i, 0xffffffff, r.randrange(1, size+1)
        else:
            ds[j] = i, a, r.randrange(2**31, 2**32)
    return op, packet(ds, pool), cap


def script(seed, index):
    r = random.Random('%d/%d' % (seed, index))
    if index == 0:
        yield from valid_probes()
    if index == 1:
        yield from bad_probes()
    for slot in range(2):
        yield slot, 'set', settings(r, 48), 0
    steps = 1200 if index % 200 < 2 else r.randrange(12, 37)
    for step in range(steps):
        yield r.randrange(2), *draw(r, index % 2 and (step == 0 or r.random() < .55))


V, U, I = C.c_void_p, C.c_uint32, C.c_int32


def load(path):
    lib = C.CDLL(os.path.abspath(path))
    lib.ds_set.argtypes = [V, V, U]
    lib.ds_pull.argtypes = [V, V, U, V, U]
    lib.ds_dip.argtypes = [V, C.c_uint16]
    for f in (lib.ds_set, lib.ds_pull, lib.ds_dip):
        f.restype = I
    return lib


class Guarded:
    def __init__(self, data, r, nullable=False):
        self.left = r.randbytes(r.randrange(32, 48))
        self.right = r.randbytes(40)
        self.raw = C.create_string_buffer(self.left + data + self.right,
                                          len(self.left)+len(data)+len(self.right))
        self.addr = C.addressof(self.raw) + len(self.left)
        if nullable and not data and r.getrandbits(1):
            self.addr = None

    def check(self, name, wanted):
        expected = self.left + bytes(wanted) + self.right
        actual = self.raw.raw
        if actual != expected:
            for j, (a, b) in enumerate(zip(actual, expected)):
                if a != b:
                    k = j - len(self.left)
                    which = ' guard' if not 0 <= k < len(wanted) else ''
                    return '%s%s[%d] got %02x expected %02x' % (name, which, k, a, b)


def run_one(lib, seed, idx, counts, trace):
    r = random.Random('buffers/%d/%d' % (seed, idx))
    states = [Guarded(bytes(96), r) for _ in range(2)]
    printers = [model.Printer(counts) for _ in states]
    # For a subset, keep s at a fixed address between input and output.
    # Their full expected contents serve as inner guards for their neighbors.
    adjacent = idx % 10 in (0, 1)
    if adjacent:
        room = 600000
        arena = C.create_string_buffer(2*room + 96 + 128)
        center = C.addressof(arena) + room + r.randrange(32, 64)
        if idx == 0:
            center |= 1
        states[0].addr = center
        counts['adjacent'] += 1
    previous_slot = None
    damaged = False
    for num, (slot, op, data, cap) in enumerate(script(seed, idx)):
        if adjacent:
            # Use at least 32 canaries even when there are no adjacent bytes.
            left = data if slot == 0 and op != 'dip' else b''
            right_len = cap if slot == 0 else 0
            assert len(left) <= room and right_len <= room
            base = center - len(left) - 32
            prefix, suffix = r.randbytes(32), r.randbytes(32)
            C.memmove(base, prefix + left, 32 + len(left))
            C.memmove(center+96+right_len, suffix, 32)
        s = states[slot].addr
        initial = r.randbytes(cap)
        if adjacent and right_len:
            C.memmove(center+96, initial, right_len)
        out = bytearray(initial)
        expected = printers[slot].call(op, data, out)
        if previous_slot is not None and previous_slot != slot:
            counts['interleave'] += 1
        previous_slot = slot
        if expected < 0:
            damaged = True
            counts['errors'] += 1
        checks = []
        desc = 'call %d printer %d %s ' % (num, slot, op)
        if op == 'dip':
            desc += hex(data)
            fn, args = lib.ds_dip, (s, data)
        else:
            p = Guarded(data, r, True)
            if adjacent and slot == 0 and data:
                p.addr = center - len(data)
            if idx == 0 and num in (0, 2):
                p.addr = None if num == 0 else C.addressof(p.raw)+len(p.left)
            desc += 'n=%d %s%s' % (len(data), data[:36].hex() if p.addr else 'NULL',
                                    '...' if len(data) > 36 else '')
            fn, args = lib.ds_set, (s, p.addr, len(data))
            if not (adjacent and slot == 0 and data):
                checks.append((p, 'input', data))
            if op == 'pull':
                q = Guarded(initial, r, True)
                if adjacent and slot == 0 and cap:
                    q.addr = center+96
                if idx == 0 and num in (1, 3):
                    q.addr = None if num == 1 else C.addressof(q.raw)+len(q.left)
                desc += ' cap=%d%s' % (cap, '' if q.addr else ' NULL')
                fn, args = lib.ds_pull, args + (q.addr, cap)
                if not (adjacent and slot == 0 and cap):
                    checks.append((q, 'output', out))
        if trace:
            print(desc, file=sys.stderr, flush=True)
        if s % 2:
            counts['s.odd'] += 1
        if op != 'dip' and data and p.addr % 2:
            counts['p.odd'] += 1
        if op == 'pull' and cap and q.addr % 2:
            counts['q.odd'] += 1
        result = fn(*args)
        errors = []
        if result != expected:
            errors.append('returned %d expected %d' % (result, expected))
        checks.extend((state, 'state%d' % i, printers[i].state)
                      for i, state in enumerate(states))
        if adjacent:
            wanted = prefix + left + printers[0].state + (out if right_len else b'') + suffix
            actual = C.string_at(base, len(wanted))
            if actual != wanted:
                j = next(j for j in range(len(wanted)) if actual[j] != wanted[j])
                k = base+j-center
                if k < -len(left) or k >= 96+right_len:
                    name = 'guard'
                elif k < 0:
                    name = 'input'
                elif k < 96:
                    name = 'state0'
                else:
                    name = 'output'
                errors.append('adjacent %s at s%+d got %02x expected %02x' %
                              (name, k, actual[j], wanted[j]))
            checks = [item for item in checks if item[0] != states[0]]
        for buf, name, wanted in checks:
            diff = buf.check(name, wanted)
            if diff:
                errors.append(diff)
        if errors:
            return desc + ' | ' + ', '.join(errors)
        counts['calls'] += 1
        if op != 'dip' and not data:
            counts['p.null' if not p.addr else 'p.live_empty'] += 1
        if op == 'pull' and cap == 0:
            counts['q.null' if not q.addr else 'q.live_empty'] += 1

    if damaged != bool(idx % 2):
        raise ValueError('generator lost the clean/hostile split')
    counts['hostile' if damaged else 'clean'] += 1


def worker(opts):
    counts = Counter()
    with os.fdopen(opts.worker, 'w', buffering=1) as stream:
        lib = load(opts.library)
        for idx in range(opts.start, opts.scripts):
            print(json.dumps(['start', idx]), file=stream)
            failure = run_one(lib, opts.seed, idx, counts, opts.case is not None)
            if failure:
                print(json.dumps(['diff', failure]), file=stream)
                return
        print(json.dumps(['done', counts]), file=stream)


def supervise(opts, start):
    read, write = os.pipe()
    cmd = [sys.executable, os.path.abspath(__file__), *sys.argv[1:],
           '--worker', str(write), '--start', str(start)]
    proc = subprocess.Popen(cmd, pass_fds=(write,))
    os.close(write)
    current = None
    try:
        with selectors.DefaultSelector() as selector:
            selector.register(read, selectors.EVENT_READ)
            pending = b''
            while True:
                if not selector.select(timeout=15):
                    return current, 'timeout', None
                chunk = os.read(read, 65536)
                if not chunk:
                    return current, 'worker stopped (status %d)' % proc.wait(timeout=5), None
                pending += chunk
                while b'\n' in pending:
                    line, pending = pending.split(b'\n', 1)
                    kind, value = json.loads(line)
                    if kind == 'start':
                        current = value
                    elif kind == 'diff':
                        return current, value, None
                    elif kind == 'done':
                        status = proc.wait(timeout=5)
                        if status:
                            return current, 'worker exit %d' % status, None
                        return current, None, value
    finally:
        os.close(read)
        if proc.poll() is None:
            proc.kill()
            proc.wait()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('library')
    parser.add_argument('scripts', type=int)
    parser.add_argument('seed', type=int)
    parser.add_argument('--cover', action='store_true')
    parser.add_argument('--case', type=int, help='replay this zero-based script with trace')
    parser.add_argument('--worker', type=int, help=argparse.SUPPRESS)
    parser.add_argument('--start', type=int, help=argparse.SUPPRESS)
    opts = parser.parse_args()
    if opts.scripts <= 0 or (opts.case is not None and not 0 <= opts.case < opts.scripts):
        parser.error('need positive script count and in-range case')
    if opts.worker is not None:
        worker(opts)
        return 0
    first = 0
    if opts.case is not None:
        first = opts.case
        opts.scripts = first+1
    failures = 0
    while first < opts.scripts:
        idx, diff, counts = supervise(opts, first)
        if not diff:
            break
        if idx is None:
            print('could not start checker:', diff, file=sys.stderr)
            return 2
        print('script', idx, diff)
        print('replay:', shlex.join([sys.executable, sys.argv[0], opts.library,
                                    str(opts.scripts), str(opts.seed), '--case', str(idx)]),
              flush=True)
        failures += 1
        if failures == 3:
            break
        first = idx+1
    if failures:
        return 1
    rules = model.RULES + [
        'p.null', 'p.live_empty', 'q.null', 'q.live_empty', 'adjacent',
        's.odd', 'p.odd', 'q.odd', 'interleave', 'clean', 'hostile'
    ]
    if opts.cover:
        for key in rules + ['calls', 'errors']:
            print('%-24s %8d' % (key, counts.get(key, 0)))
    missing = [k for k in rules if not counts.get(k)]
    if opts.case is None and opts.scripts >= 2 and missing:
        print('missing coverage:', ', '.join(missing))
        return 2
    print('OK: %d scripts, %d calls, %d/%d rules, seed %d' %
          (opts.scripts-first, counts['calls'], len(rules)-len(missing), len(rules), opts.seed))
    return 0


if __name__ == '__main__':
    sys.exit(main())
