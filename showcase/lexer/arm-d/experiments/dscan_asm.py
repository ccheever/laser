"""[inferred] Cursor-local scan substitutions for the pinned shape words.

All addresses are byte offsets in 19a107f4...3480. No source/compiler rewrite.
The caller's n+64 LF bytes terminate scans; limits exclude that padding.
"""


def ident(cursor, limit, source, resume, tag):
    # [inferred] Two loads cover p..p+16. LF padding fails the identifier
    # predicate, including the hyphen-followed-by-letter predicate.
    return f"""
    cmp {cursor}, {limit}
    b.hs {tag}_done
    ldr x1, [x6, #{source}]
    movi v16.16b, #32
    movi v17.16b, #96
    movi v18.16b, #123
    movi v19.16b, #47
    movi v20.16b, #58
    movi v21.16b, #95
    movi v22.16b, #45
{tag}_loop:
    add x8, x1, {cursor}
    ldr q0, [x8]
    add x17, x8, #1
    ldr q1, [x17]
    orr v2.16b, v0.16b, v16.16b
    cmhi v3.16b, v2.16b, v17.16b
    cmhi v2.16b, v18.16b, v2.16b
    and v2.16b, v2.16b, v3.16b
    cmhi v3.16b, v0.16b, v19.16b
    cmhi v4.16b, v20.16b, v0.16b
    and v3.16b, v3.16b, v4.16b
    orr v2.16b, v2.16b, v3.16b
    cmeq v3.16b, v0.16b, v21.16b
    orr v2.16b, v2.16b, v3.16b
    orr v1.16b, v1.16b, v16.16b
    cmhi v3.16b, v1.16b, v17.16b
    cmhi v1.16b, v18.16b, v1.16b
    and v1.16b, v1.16b, v3.16b
    cmeq v0.16b, v0.16b, v22.16b
    and v0.16b, v0.16b, v1.16b
    orr v0.16b, v0.16b, v2.16b
    shrn v0.8b, v0.8h, #4
    umov x0, v0.d[0]
    mvn x0, x0
    cbnz x0, {tag}_hit
    add {cursor}, {cursor}, #16
    b {tag}_loop
{tag}_hit:
    rbit x0, x0
    clz x0, x0
    add {cursor}, {cursor}, x0, lsr #2
    cmp {cursor}, {limit}
    csel {cursor}, {cursor}, {limit}, lo
{tag}_done:
    b L{resume:x}
"""


def line():
    # [inferred] First LF is at or before n; at most 15 padding bytes read.
    return """
    ldr x1, [x6, #0x4ca0]
    movi v1.16b, #10
D_line_loop:
    add x8, x1, x13
    ldr q0, [x8]
    cmeq v0.16b, v0.16b, v1.16b
    shrn v0.8b, v0.8h, #4
    umov x0, v0.d[0]
    cbnz x0, D_line_hit
    add x13, x13, #16
    b D_line_loop
D_line_hit:
    rbit x0, x0
    clz x0, x0
    add x13, x13, x0, lsr #2
    cmp x13, x9
    csel x13, x13, x9, lo
    b L150
"""


def quote():
    # [inferred] Scan ordinary contents only; keep shape's quote/escape/error
    # dispatch. A load may cross the trimmed end but is within n+64.
    return """
    cmp x11, x9
    b.hs L3a1c
    ldr x1, [x6, #0x47c8]
    movi v1.16b, #34
    movi v2.16b, #92
    movi v3.16b, #10
D_quote_loop:
    add x8, x1, x11
    ldr q0, [x8]
    cmeq v4.16b, v0.16b, v1.16b
    cmeq v5.16b, v0.16b, v2.16b
    cmeq v0.16b, v0.16b, v3.16b
    orr v0.16b, v0.16b, v4.16b
    orr v0.16b, v0.16b, v5.16b
    shrn v0.8b, v0.8h, #4
    umov x0, v0.d[0]
    cbnz x0, D_quote_hit
    add x11, x11, #16
    cmp x11, x9
    b.lo D_quote_loop
    b L3a1c
D_quote_hit:
    rbit x0, x0
    clz x0, x0
    add x11, x11, x0, lsr #2
    cmp x11, x9
    b.hs L3a1c
    ldrb w4, [x1, x11]
    mov x22, x4
    add x0, x11, #1
    mov x11, x0
    cmp x4, #34
    b L3974
"""


def patches(scans):
    out = []
    if 'i' in scans:
        out += [(0x1ca0, 0x1d84, ident('x11', 'x10', '0x20e8', 0x1d84, 'D_helper')),
                (0x3480, 0x35d8, ident('x5', 'x7', '0x47c8', 0x35d8, 'D_inline'))]
    if 'l' in scans:
        out += [(0x130, 0x134, 'b L4420'), (0x4420, 0x44a0, line())]
    if 'q' in scans:
        out += [(0x3954, 0x3958, 'b L44a0'), (0x44a0, 0x4540, quote())]
    return sorted(out)
