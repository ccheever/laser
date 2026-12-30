"""Executable Dye Shuttle rules. Coverage counts calls witnessing each rule."""
import struct
from collections import Counter

RULES = """
set.empty set.size set.size_first set.tag set.pot set.hops
set.tag_first set.pot_first set.record_first set.rollback
set.shuttle set.pot_row set.replace set.max
pull.count pull.short pull.short_first pull.none pull.unused
pull.shuttle pull.range pull.shuttle_first pull.record_first pull.before_cap
pull.rollback pull.cap pull.exact pull.tail pull.wide_end pull.signed_sum pull.wide_sum
pull.empty pull.empty_end pull.empty_move pull.pool_end pull.reuse pull.reverse
pull.repeat pull.shared pull.wrap pull.feedback pull.max_count pull.high_offset
move.zero move.one move.seven move.cycle move.self
dip.none dip.all dip.high dip.self dip.wrap dip.collide dip.snapshot
""".split()


class Printer:
    def __init__(self, coverage=None):
        self.state = bytearray(96)
        self.coverage = coverage

    def call(self, op, data, out):
        self.seen = set()
        result = getattr(self, op)(data, out)
        if self.coverage is not None:
            self.coverage.update(self.seen)
        return result

    def hit(self, name, when=True):
        if when:
            self.seen.add(name)

    def set(self, data, out):
        self.hit("set.empty", not data)
        if len(data) % 3:
            self.hit("set.size")
            self.hit("set.size_first", len(data) >= 3 and data[0] > 47)
            return -1
        proposed = self.state.copy()
        tags = set()
        for i in range(0, len(data), 3):
            tag, pot, value = data[i:i+3]
            if tag > 47 or pot > 31 or (tag < 16 and value > 7):
                self.hit("set.rollback", proposed != self.state)
                self.hit("set.record_first", tag <= 47 and i+3 < len(data)
                         and data[i+3] > 47)
                if tag > 47:
                    self.hit("set.tag")
                    self.hit("set.tag_first", pot > 31)
                    return -2
                if pot > 31:
                    self.hit("set.pot")
                    self.hit("set.pot_first", tag < 16 and value > 7)
                    return -3
                self.hit("set.hops")
                return -4
            self.hit("set.replace", tag in tags)
            tags.add(tag)
            proposed[2*tag:2*tag+2] = bytes([pot, value])
        self.hit("set.shuttle", any(t < 16 for t in tags))
        self.hit("set.pot_row", any(t >= 16 for t in tags))
        self.hit("set.max", 47 in tags and proposed[94:] == b'\x1f\xff')
        self.state = proposed
        return 0

    def destination(self, i):
        pot, hops = self.state[2*i:2*i+2]
        self.hit("move.zero", hops == 0)
        self.hit("move.one", hops == 1)
        self.hit("move.seven", hops == 7)
        visited = {pot}
        for _ in range(hops):
            nxt = self.state[32+2*pot]
            self.hit("move.cycle", nxt != pot and nxt in visited)
            self.hit("move.self", nxt == pot)
            visited.add(nxt)
            pot = nxt
        return pot

    def pull(self, data, out):
        if len(data) < 2:
            self.hit("pull.count")
            return -5
        count = int.from_bytes(data[:2], 'little')
        header = 2 + count*9
        if len(data) < header:
            self.hit("pull.short")
            self.hit("pull.short_first", len(data) >= 11 and data[2] > 15)
            return -5
        self.hit("pull.max_count", count == 65535)
        pool = data[header:]
        strips = list(struct.iter_unpack('<BII', data[2:header]))
        total = 0
        for index, (i, start, length) in enumerate(strips):
            end = start + length
            if i > 15 or end > len(pool):
                self.hit("pull.before_cap", total > len(out))
                self.hit("pull.rollback", 0 < total <= len(out))
                if i > 15:
                    self.hit("pull.shuttle")
                    self.hit("pull.shuttle_first", end > len(pool))
                    return -6
                self.hit("pull.range")
                self.hit("pull.record_first", index+1 < count and strips[index+1][0] > 15)
                self.hit("pull.wide_end", end >= 2**32)
                return -7
            total += length
        if total > len(out):
            self.hit("pull.cap")
            self.hit("pull.signed_sum", 2**31 <= total < 2**32)
            self.hit("pull.wide_sum", total >= 2**32)
            return -8

        self.hit("pull.none", not count)
        self.hit("pull.unused", not count and pool)
        self.hit("pull.exact", total == len(out) and total > 0)
        self.hit("pull.tail", 0 < total < len(out))
        w = 0
        previous = None
        for i, start, length in strips:
            pot = self.state[2*i]
            self.hit("pull.empty", not length)
            self.hit("pull.empty_end", not length and start == len(pool))
            self.hit("pull.pool_end", length and start+length == len(pool))
            self.hit("pull.high_offset", start >= 65536)
            if previous is not None:
                last, a, b, old_pot = previous
                self.hit("pull.reuse", max(a, start) < min(b, start+length))
                self.hit("pull.reverse", start < a)
                self.hit("pull.repeat", last == i)
                self.hit("pull.shared", last != i and old_pot == pot and length and b > a)
            previous = (i, start, start+length, pot)
            tint = 33+2*pot
            self.hit("pull.feedback", length > 1)
            for x in pool[start:start+length]:
                out[w] = x ^ self.state[tint]
                new = self.state[tint] + out[w] + 1
                self.hit("pull.wrap", new >= 256)
                self.state[tint] = new % 256
                w += 1
            self.state[2*i] = self.destination(i)
            self.hit("pull.empty_move", length == 0 and pot != self.state[2*i])
        return total

    def dip(self, mask, out):
        self.hit("dip.none", mask == 0)
        self.hit("dip.all", mask == 65535)
        self.hit("dip.high", mask == 32768)
        after = self.state.copy()
        destinations = Counter()
        for i in range(16):
            if mask & (1 << i):
                src = self.state[2*i]
                dst = self.destination(i)
                after[2*i] = dst
                self.hit("dip.self", src == dst)
                self.hit("dip.snapshot", after[33+2*src] != self.state[33+2*src])
                destinations[dst] += 1
                new = after[33+2*dst] + self.state[33+2*src]
                self.hit("dip.wrap", new > 255)
                after[33+2*dst] = new % 256
        self.hit("dip.collide", any(n > 1 for n in destinations.values()))
        self.state = after
        return 0
