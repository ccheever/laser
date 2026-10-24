#!/usr/bin/env python3
"""Reference implementation of ladder/05-btree/SPEC.md (the oracle for the goldens)."""
import sys, re

T = 4
MAXK = 2 * T - 1
NAME = re.compile(r'\A[A-Za-z0-9_]{1,64}\Z')
NOTE = re.compile(r'\A[\x21-\x7e]{1,200}\Z')
CUR = re.compile(r'\A[a-z][a-z0-9]{0,7}\Z')
U64 = (1 << 64) - 1
I64LO, I64HI = -(1 << 63), (1 << 63) - 1


class Node:
    __slots__ = ('keys', 'vals', 'kids')

    def __init__(self):
        self.keys, self.vals, self.kids = [], [], []

    @property
    def leaf(self):
        return not self.kids


class Tree:
    def __init__(self):
        self.root = Node()
        self.n = 0

    # search
    def find(self, k):
        x = self.root
        while True:
            i = 0
            while i < len(x.keys) and k > x.keys[i]:
                i += 1
            if i < len(x.keys) and x.keys[i] == k:
                return x, i
            if x.leaf:
                return None
            x = x.kids[i]

    # insert (CLRS)
    def split_child(self, x, i):
        y = x.kids[i]
        z = Node()
        z.keys, z.vals = y.keys[T:], y.vals[T:]
        mk, mv = y.keys[T - 1], y.vals[T - 1]
        if not y.leaf:
            z.kids = y.kids[T:]
            y.kids = y.kids[:T]
        y.keys, y.vals = y.keys[:T - 1], y.vals[:T - 1]
        x.keys.insert(i, mk)
        x.vals.insert(i, mv)
        x.kids.insert(i + 1, z)

    def insert(self, k, v):
        r = self.root
        if len(r.keys) == MAXK:
            s = Node()
            s.kids = [r]
            self.root = s
            self.split_child(s, 0)
        x = self.root
        while not x.leaf:
            i = 0
            while i < len(x.keys) and k > x.keys[i]:
                i += 1
            if len(x.kids[i].keys) == MAXK:
                self.split_child(x, i)
                if k > x.keys[i]:
                    i += 1
            x = x.kids[i]
        i = 0
        while i < len(x.keys) and k > x.keys[i]:
            i += 1
        x.keys.insert(i, k)
        x.vals.insert(i, v)
        self.n += 1

    def put(self, k, v):
        f = self.find(k)
        if f:
            f[0].vals[f[1]] = v
            return 'updated'
        self.insert(k, v)
        return 'inserted'

    # delete (CLRS with the spec's choices)
    def merge(self, x, i):
        # merge x.kids[i], x.keys[i], x.kids[i+1] into x.kids[i]
        y, z = x.kids[i], x.kids[i + 1]
        y.keys += [x.keys[i]] + z.keys
        y.vals += [x.vals[i]] + z.vals
        y.kids += z.kids
        del x.keys[i], x.vals[i], x.kids[i + 1]

    def delete(self, x, k):
        i = 0
        while i < len(x.keys) and k > x.keys[i]:
            i += 1
        if i < len(x.keys) and x.keys[i] == k:
            if x.leaf:
                del x.keys[i], x.vals[i]
                return
            y, z = x.kids[i], x.kids[i + 1]
            if len(y.keys) >= T:
                p = y
                while not p.leaf:
                    p = p.kids[-1]
                pk, pv = p.keys[-1], p.vals[-1]
                x.keys[i], x.vals[i] = pk, pv
                self.delete(y, pk)
            elif len(z.keys) >= T:
                s = z
                while not s.leaf:
                    s = s.kids[0]
                sk, sv = s.keys[0], s.vals[0]
                x.keys[i], x.vals[i] = sk, sv
                self.delete(z, sk)
            else:
                self.merge(x, i)
                self.delete(y, k)
            return
        if x.leaf:
            return  # absent (callers check presence first)
        c = x.kids[i]
        if len(c.keys) == T - 1:
            left = x.kids[i - 1] if i > 0 else None
            right = x.kids[i + 1] if i + 1 < len(x.kids) else None
            if left is not None and len(left.keys) >= T:
                c.keys.insert(0, x.keys[i - 1])
                c.vals.insert(0, x.vals[i - 1])
                x.keys[i - 1], x.vals[i - 1] = left.keys.pop(), left.vals.pop()
                if not left.leaf:
                    c.kids.insert(0, left.kids.pop())
            elif right is not None and len(right.keys) >= T:
                c.keys.append(x.keys[i])
                c.vals.append(x.vals[i])
                x.keys[i], x.vals[i] = right.keys.pop(0), right.vals.pop(0)
                if not right.leaf:
                    c.kids.append(right.kids.pop(0))
            elif left is not None:
                self.merge(x, i - 1)
                c = left
            else:
                self.merge(x, i)
        self.delete(c, k)

    def remove(self, k):
        if not self.find(k):
            return 'missing'
        self.delete(self.root, k)
        if not self.root.keys and self.root.kids:
            self.root = self.root.kids[0]
        self.n -= 1
        return 'deleted'

    def items(self, lo=0, hi=None):
        out = []
        def walk(x):
            for j in range(len(x.keys) + 1):
                if not x.leaf:
                    walk(x.kids[j])
                if j < len(x.keys):
                    k = x.keys[j]
                    if k >= lo and (hi is None or k < hi):
                        out.append((k, x.vals[j]))
        walk(self.root)
        return out

    def stats(self):
        h, x = 1, self.root
        while not x.leaf:
            h += 1
            x = x.kids[0]
        nodes = 0
        st = [self.root]
        while st:
            y = st.pop()
            nodes += 1
            st.extend(y.kids)
        return h, nodes

    def check(self):
        depths = set()
        count = [0]
        def walk(x, lo, hi, d, root):
            ks = x.keys
            assert all(ks[j] < ks[j + 1] for j in range(len(ks) - 1))
            assert all((lo is None or k > lo) and (hi is None or k < hi) for k in ks)
            if root:
                assert len(ks) <= MAXK and (len(ks) >= 1 or x.leaf)
            else:
                assert T - 1 <= len(ks) <= MAXK
            count[0] += len(ks)
            if x.leaf:
                depths.add(d)
            else:
                assert len(x.kids) == len(ks) + 1
                for j, c in enumerate(x.kids):
                    walk(c, ks[j - 1] if j > 0 else lo, ks[j] if j < len(ks) else hi, d + 1, False)
        walk(self.root, None, None, 1, True)
        assert len(depths) == 1 and count[0] == self.n


def rec(k, v):
    name, qty, tags = v[:3]
    note = v[3] if len(v) > 3 else None
    base = f"{k} {name} {qty} {','.join(tags) if tags else '-'}"
    return base + (f" note={note}" if note is not None else '')


def u64(s):
    if not re.fullmatch(r'0|[1-9][0-9]*', s):
        return None
    n = int(s)
    return n if n <= U64 else None


def i64(s):
    if not re.fullmatch(r'-?(0|[1-9][0-9]*)', s) or s == '-0':
        return None
    n = int(s)
    return n if I64LO <= n <= I64HI else None


def tagsof(s):
    if s == '-':
        return []
    parts = s.split(',')
    if len(parts) > 16 or any(not NAME.match(p) for p in parts):
        return None
    return parts


def image(t, v2=False):
    b = bytearray(b'LKV1\x02' if v2 else b'LKV1\x01')
    items = t.items()
    b += len(items).to_bytes(4, 'little')
    for k, v in items:
        name, qty, tags = v[:3]
        b += k.to_bytes(8, 'little')
        nb = name.encode()
        b += len(nb).to_bytes(2, 'little') + nb
        b += (qty & ((1 << 64) - 1)).to_bytes(8, 'little')
        b += len(tags).to_bytes(2, 'little')
        for tg in tags:
            tb = tg.encode()
            b += len(tb).to_bytes(2, 'little') + tb
        if v2:
            note = v[3] if len(v) > 3 else None
            if note is None:
                b += b'\x00'
            else:
                nb = note.encode()
                b += b'\x01' + len(nb).to_bytes(2, 'little') + nb
    return b.hex()


def parse_image(h, v2ok=False):
    if len(h) % 2 or not re.fullmatch(r'[0-9a-f]*', h):
        return None
    b = bytes.fromhex(h)
    p = [0]
    def take(n):
        if p[0] + n > len(b):
            raise ValueError
        r = b[p[0]:p[0] + n]
        p[0] += n
        return r
    try:
        head = take(5)
        version = 2 if (v2ok and head == b'LKV1\x02') else 1 if head == b'LKV1\x01' else 0
        if not version:
            return None
        n = int.from_bytes(take(4), 'little')
        out, prev = [], None
        for _ in range(n):
            k = int.from_bytes(take(8), 'little')
            if prev is not None and k <= prev:
                return None
            prev = k
            name = take(int.from_bytes(take(2), 'little')).decode('ascii')
            if not NAME.match(name):
                return None
            q = int.from_bytes(take(8), 'little')
            if q >= 1 << 63:
                q -= 1 << 64
            tc = int.from_bytes(take(2), 'little')
            if tc > 16:
                return None
            tags = []
            for _ in range(tc):
                tg = take(int.from_bytes(take(2), 'little')).decode('ascii')
                if not NAME.match(tg):
                    return None
                tags.append(tg)
            note = None
            if version == 2:
                flag = take(1)[0]
                if flag == 1:
                    note = take(int.from_bytes(take(2), 'little')).decode('ascii')
                    if not NOTE.match(note):
                        return None
                elif flag != 0:
                    return None
            out.append((k, (name, q, tags, note) if v2ok else (name, q, tags)))
        if p[0] != len(b):
            return None
        return out
    except (ValueError, UnicodeDecodeError):
        return None


def run(lines, write, features=()):
    t = Tree()
    T1, T3 = 'T1' in features, 'T3' in features
    cursors = {}  # name -> [generation, list-of-remaining or None]
    gen = [0]
    def mutate():
        gen[0] += 1
    for no, line in enumerate(lines, 1):
        if line == '' or line.startswith('#'):
            continue
        f = line.split(' ')
        op, a = f[0], f[1:]
        bad = lambda: write(f'error line {no}')
        if '' in f:
            bad(); continue
        if op == 'put' and (len(a) == 4 or (T3 and len(a) == 5)):
            k, q, tg = u64(a[0]), i64(a[2]), tagsof(a[3])
            note = None
            if len(a) == 5:
                if not a[4].startswith('note=') or not NOTE.match(a[4][5:]):
                    bad(); continue
                note = a[4][5:]
            if k is None or q is None or tg is None or not NAME.match(a[1]):
                bad(); continue
            v = (a[1], q, tg, note) if T3 else (a[1], q, tg)
            write(t.put(k, v)); mutate()
        elif op == 'get' and len(a) == 1:
            k = u64(a[0])
            if k is None:
                bad(); continue
            f2 = t.find(k)
            write(rec(k, f2[0].vals[f2[1]]) if f2 else 'missing')
        elif op == 'del' and len(a) == 1:
            k = u64(a[0])
            if k is None:
                bad(); continue
            r = t.remove(k)
            write(r)
            if r == 'deleted':
                mutate()
        elif op == 'scan' and len(a) == 2:
            lo, hi = u64(a[0]), u64(a[1])
            if lo is None or hi is None:
                bad(); continue
            items = t.items(lo, hi) if lo < hi else []
            for k, v in items:
                write(rec(k, v))
            write(f'scan {len(items)}')
        elif op == 'count' and not a:
            write(f'count {t.n}')
        elif op == 'stats' and not a:
            h, nodes = t.stats()
            write(f'stats height {h} nodes {nodes} keys {t.n}')
        elif op == 'check' and not a:
            t.check()
            write('check ok')
        elif op == 'open' and len(a) == 2:
            lo = u64(a[1])
            if lo is None or not CUR.match(a[0]):
                bad(); continue
            cursors[a[0]] = [gen[0], t.items(lo)]
            write(f'opened {a[0]}')
        elif T1 and op == 'ropen' and len(a) == 2:
            hi = u64(a[1])
            if hi is None or not CUR.match(a[0]):
                bad(); continue
            cursors[a[0]] = [gen[0], list(reversed(t.items(0, hi)))]
            write(f'opened {a[0]}')
        elif op == 'next' and len(a) == 1:
            if not CUR.match(a[0]):
                bad(); continue
            c = cursors.get(a[0])
            if c is None:
                write(f'no cursor {a[0]}')
            elif c[0] != gen[0]:
                write('invalidated')
            elif not c[1]:
                write('end')
            else:
                k, v = c[1].pop(0)
                write(rec(k, v))
        elif op == 'close' and len(a) == 1:
            if not CUR.match(a[0]):
                bad(); continue
            write(f'closed {a[0]}' if cursors.pop(a[0], None) is not None else f'no cursor {a[0]}')
        elif op == 'save' and not a:
            write('image ' + image(t, T3))
        elif op == 'load' and len(a) == 1:
            recs = parse_image(a[0], T3)
            if recs is None:
                write('bad image'); continue
            t = Tree()
            for k, v in recs:
                t.insert(k, v)
            mutate()
            write(f'loaded {len(recs)}')
        else:
            bad()


if __name__ == '__main__':
    import os
    path = sys.argv[1] if len(sys.argv) > 1 else os.environ['KV_INPUT']
    src = open(path, encoding='ascii', newline='').read()
    lines = src.split('\n')
    if lines and lines[-1] == '':
        lines.pop()
    out = []
    run(lines, out.append, tuple(os.environ.get('KV_FEATURES', '').split(',')))
    sys.stdout.write(''.join(l + '\n' for l in out))
