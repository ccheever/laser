"""Static control graph for forward.lsrk. Never run these Arm64 words.

The fixture assumes raw byte length w5, floor(length/16) in x6, base x0,
limit w7 and zero initial cursor x8 in u32 units. PC 6 forms the current
address before advancing by four words. Absent records skip both checks.
PC 15 marks a successful receipt with the end word index and equal checksum.
It omits scaling to bytes and publishing the record. Loop fuel, runtime
checks, argument setup and return values are also outside this graph.
The two returns distinguish completion from failure by PC alone.
"""
# @ref LLP 0047.010#what-would-settle-the-first-question — exercise forward fallthrough and early exits.

import oracle


# Source control edges come from these labels, independently of the words.
BLOCKS = [
    ("shape", [
        ("tbnz", 0x37000005, "fail"),  # w5 bit 0
        ("tbnz", 0x37080005, "fail"),
        ("tbnz", 0x37100005, "fail"),
        ("tbnz", 0x37180005, "fail"),
        ("cbz", 0xb4000006, "done"),   # empty
        ("mov", 0xd280000a, None),     # x10 = records visited
    ]),
    ("row", [
        ("add", 0x8b080809, None),     # x9 = base + cursor * 4
        ("add", 0x91001108, None),     # debit
        ("ldp", 0x2940312b, None),     # size and presence
        ("cbz", 0x3400000c, "next"),
        ("cmp", 0x6b07017f, None),     # size vs limit
        ("b.hs", 0x54000002, "fail"),
        ("ldp", 0x2941392d, None),     # init expected and observed
        ("cmp", 0x6b0e01bf, None),
        ("b.ne", 0x54000001, "fail"),
        ("lsr", 0x53007d0e, None),     # receipt marker, w14 = w8
    ]),
    ("next", [
        ("add", 0x9100054a, None),     # count this row including skips
        ("eor", 0xca060149, None),     # compare count to x6
        ("cbnz", 0xb5000009, "row"),
    ]),
    ("done", [("ret", 0xd65f03c0, None)]),
    ("fail", [("ret", 0xd65f03c0, None)]),
]


def cases():
    labels, program = {}, []
    for label, block in BLOCKS:
        labels[label] = len(program)
        program.extend(block)
    ops, words, targets = zip(*program)
    debit, init = 7, 12
    assert words[debit] == 0x91001108 and words[init] == 0x2941392d
    edges = {pc: labels[t] for pc, t in enumerate(targets) if t is not None}
    yield "forward", ops, edges, debit, init, words
    for pc, old in edges.items():
        for new in range(len(program)):
            if new != old:
                changed = {**edges, pc: new}
                yield f"forward_{pc}_{new}", ops, changed, debit, init, words


if __name__ == "__main__":
    for key, ops, edges, debit, init, base in cases():
        expected = oracle.verdict(ops, edges, debit, init)
        words = list(base)
        for pc, dest in edges.items():
            words[pc] = oracle.encode(words[pc], ops[pc], dest - pc)
        print(key, expected, debit, init, " ".join("%08x" % w for w in words))
