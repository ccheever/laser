"""Read the typed fixture stream independently and compare it with the original calls."""
from collections import Counter
import hashlib
from pathlib import Path


class Cursor:
    def __init__(self, data):
        self.data = data
        self.pos = 0

    def take(self, n):
        at = self.pos
        self.pos += n
        assert self.pos <= len(self.data)
        return self.data[at:self.pos]

    def word(self):
        return int.from_bytes(self.take(4), 'little')

    def blob(self):
        return self.take(self.word())

    def text(self):
        return self.blob().decode()

    def tag(self, limit):
        n = self.take(1)[0]
        assert n < limit
        return n

    def optional_id(self):
        return self.take(4) if self.tag(2) else b'\xff'*4

    def term(self, counts):
        tag = self.tag(9)
        counts['terms'] += 1
        if tag == 0:
            assert self.blob()
        elif tag == 2:
            assert self.word() <= 65535
        elif tag == 3:
            self.text()
        elif tag == 7:
            self.named(counts)
        else:
            for _ in range({1:0,4:2,5:1,6:3,8:1}[tag]):
                self.term(counts)

    def named(self, counts):
        for _ in range(self.word()):
            self.text()
            self.term(counts)

    def launches(self, original, counts):
        assert self.take(32) == original[:32]
        n = self.word()
        assert n <= 8
        counts['rows'] += n
        for _ in range(n):
            for _ in range(5):
                self.text()
            for _ in range(self.word()):
                self.text()
                self.text()
            if self.tag(3) == 2:
                self.text()
            self.term(counts)
            self.named(counts)
        n = self.word()
        counts['refusals'] += n
        for _ in range(n):
            self.text()
            self.text()
            if self.tag(2):
                self.term(counts)

    def declaration(self, kind, counts):
        # Reconstruct the Rust block without interpreting arbitrary f64 payloads.
        start = self.pos
        self.text()
        self.take(9)
        block = bytearray(b'\x01'+self.data[start:self.pos])
        order = self.blob()
        if kind is not None:
            block.append(len(order))
        block.extend(order)
        block.extend(self.take(24))
        sites = self.word()
        block.extend(sites.to_bytes(4, 'little'))
        counts['sites'] += sites
        for _ in range(sites):
            block.extend(self.take(8))
            block.append(self.tag(4))
            block.extend(self.take(8))
            block.extend(self.optional_id())
            block.extend(self.optional_id())
        start = self.pos
        for _ in range(self.word()):
            self.text()
        block.extend(self.data[start:self.pos])
        served = self.tag(2)
        if kind is not None:
            assert served == (kind >= 2)
        if served:
            block.extend(self.take(4))
            key = self.optional_id()
            start = self.pos
            count = self.word()
            for _ in range(count):
                self.text()
            if kind == 3:
                block.extend(key)
                block.extend(self.data[start:self.pos])
            elif kind == 2:
                assert not count and key == b'\xff'*4
        return block

    def settings(self):
        if self.tag(2):
            self.word()
            self.tag(2)
        self.tag(2)
        if self.tag(2):
            self.word()
            if self.tag(2):
                self.text()
                self.text()


def verify(kinds):
    digest = hashlib.sha256()
    counts = Counter()
    root = Path('format-inputs')
    for path in sorted(root.glob('*/*.bin')):
        original = Cursor(path.read_bytes())
        rows = Cursor(path.with_suffix('.rows').read_bytes())
        digest.update(str(path.relative_to(root)).encode()+b'\0')
        digest.update(len(rows.data).to_bytes(8, 'little'))
        digest.update(rows.data)
        while original.pos < len(original.data):
            mode = original.take(17)[0]
            given, answer, error = (original.blob() for _ in range(3))
            if mode not in (5,7,8,9,10):
                continue
            assert rows.tag(11) == mode
            row = Cursor(rows.blob())
            if mode == 5:
                counts['launch'] += 1
                row.launches(answer, counts)
            elif mode == 10 or not error:
                wire = answer if mode == 10 else given
                kind = None if error else kinds[wire[4:12]]
                n = row.word() if mode == 10 else 1
                counts['encode' if mode == 10 else 'decode'] += 1
                if not error:
                    assert n == 1
                for _ in range(n):
                    block = row.declaration(kind, counts)
                    if not error:
                        assert block == Cursor(wire[12:]).blob(), path
                        counts['matched'] += 1
                if mode != 10:
                    row.settings()
            else:
                counts['decode_refusals'] += 1
            assert row.pos == len(row.data), path
        assert rows.pos == len(rows.data), path
    return dict(counts=dict(counts),sha256=digest.hexdigest())
