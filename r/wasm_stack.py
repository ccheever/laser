"""A module of WebAssembly in which no function goes below its stack.

The stack is in memory there, and where it ends is a number that each function makes smaller by what it keeps. Clang asks nobody if that much is left. The stack lies at the beginning, so below it is nothing, and
whoever goes there is stopped. But nobody has to go there: below 0 the numbers go on at 4 GB, so an array may begin at the end of memory and end at the beginning. Then a question whether it overlaps another one gets
a wrong answer, and a function that calls itself with an array that it never touches comes out in memory that belongs to others.

So here each place that makes the number smaller gets a question behind it. That is done with the finished module, since only there it is certain which places those are. And Clang refuses a function that keeps
more than the whole stack (ROOM in js_wasm.py), so what is taken away in one place can't go round either. LLP 0068.012."""

LEAST = 1024                                                # so much has to be left. A function that calls nobody may take up to 128 bytes without saying so
ONE = {*range(0x02, 0x05), 0x0c, 0x0d, 0x10, 0x12, *range(0x20, 0x27), 0x3f, 0x40, 0x41, 0x42, 0xd0, 0xd2}      # what has one number behind it
SOME = {0x0e: "t", 0x11: "nn", 0x13: "nn", 0x1c: "t", 0x43: "4", 0x44: "8"}
MORE = {8: "nn", 9: "n", 10: "nn", 11: "n", 12: "nn", 13: "n", 14: "nn", 15: "n", 16: "n", 17: "n"}      # behind 0xfc


def number(b, p):
    """A number without a sign, and where it ends."""
    n = at = 0
    while b[p] > 127:
        n, at, p = n | (b[p] & 127) << at, at + 7, p + 1
    return n | b[p] << at, p + 1


def written(n, signed=False):
    out = []
    while True:
        low, n = n & 127, n >> 7
        if n == 0 and not (signed and low > 63) or signed and n == -1 and low > 63:
            return bytes([*out, low])
        out.append(low | 128)


def after(b, p):
    """Where the next instruction begins."""
    op, p = b[p], p + 1
    if op in ONE:
        parts = "n"
    elif 0x28 <= op <= 0x3e:
        parts = "m"
    elif op == 0xfc:
        op, p = number(b, p)
        parts = MORE[op] if op > 7 else ""
    elif op == 0xfd:
        op, p = number(b, p)
        parts = "m" if op < 12 or op in (92, 93) else "88" if op < 14 else "1" if 21 <= op <= 34 else "m1" if 84 <= op <= 91 else ""
    elif op == 0xfe:                                        # threads
        op, p = number(b, p)
        parts = "1" if op == 3 else "m"
    elif op in SOME or op <= 0x0f or op in (0x1a, 0x1b, 0xd1) or 0x45 <= op <= 0xc4:
        parts = SOME.get(op, "")
    else:
        raise ValueError(f"nobody here knows the instruction {op:#x}")
    for x in parts:
        if x.isdigit():
            p += int(x)
        elif x == "t":                                      # so many numbers, and one more for a table of places
            many, p = number(b, p)
            for _ in range(many + (op == 0x0e)):
                p = number(b, p)[1]
        else:
            n, p = number(b, p)
            if x == "m":
                if n > 63:
                    raise ValueError("nobody here knows a second memory")
                p = number(b, p)[1]
    return p


def parts(b, p, end):
    while p < end:
        size, at = number(b, p + 1)
        yield b[p], p, at, at + size
        p = at + size


def guarded(b, stack):
    """The same module with the questions in it."""
    if b[:8] != b"\0asm\1\0\0\0":
        raise ValueError("this is no module of WebAssembly")
    pointer, out = None, [b[:8]]
    for kind, _, at, end in parts(b, 8, len(b)):
        if kind == 7:                                       # what is seen from outside has names
            many, p = number(b, at)
            for _ in range(many):
                n, p = number(b, p)
                name, what = b[p:p + n], b[p + n]
                which, p = number(b, p + n + 1)
                pointer = which if (name, what) == (b"__stack_pointer", 3) else pointer
    if pointer is None:
        raise ValueError("the module doesn't say where its stack is")
    ask = b"\x23" + written(pointer) + b"\x41" + written(-LEAST, True) + b"\x6a\x41" + written(stack - LEAST, True) + b"\x4b\x04\x40\x00\x0b"      # if (pointer - LEAST > stack - LEAST) unreachable
    for kind, begin, at, end in parts(b, 8, len(b)):
        if kind != 10:
            out.append(b[begin:end])
            continue
        many, p = number(b, at)
        code = [written(many)]
        for _ in range(many):
            size, p = number(b, p)
            body = b[p:p + size]
            p += size
            body = asked(body, pointer, ask) if b"\x24" in body else body
            code += [written(len(body)), body]
        code = b"".join(code)
        out += [b"\x0a", written(len(code)), code]
    return b"".join(out)


def asked(body, pointer, ask):
    kinds, p = number(body, 0)
    for _ in range(kinds):                                  # so many variables of a type
        p = number(body, p)[1] + 1
    out, begin, before, open_ = [], 0, [0, 0], 1            # the two instructions before this one, and how many blocks haven't ended
    while p < len(body) and open_:
        op, end = body[p], after(body, p)
        open_ += (op in (2, 3, 4)) - (op == 0x0b)
        if op == 0x24 and number(body, p + 1)[0] == pointer:
            plus, much = before
            up = body[plus] == 0x6a and body[much] == 0x41 and not body[plus - 1] & 0x40      # what a function gives back in the end is a number above 0 that is added
            if not up:
                out += [body[begin:end], ask]
                begin = end
        before, p = [p, before[0]], end
    if open_ or p != len(body):                             # then an instruction was read wrongly, and one that counts may have gone by
        raise ValueError("a function doesn't end where its last block does")
    return b"".join([*out, body[begin:]])
