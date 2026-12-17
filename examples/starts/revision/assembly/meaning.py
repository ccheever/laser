"""Small independent obligation: ordered bitwise operators, not full equivalence.
No emitter tables, assembly text, compiler annotations or workload identities.
"""
import struct
from compiler import Parser, need


def source_ops(body):
    out = []
    def expr(e):
        k = e[0]
        if k == 'bin':
            expr(e[2]); expr(e[3])
            if e[1] in ('&', '|', '^'): out.append(e[1])
        elif k == 'un':
            expr(e[2])
            if e[1] == '~': out.append('~')
        elif k == 'load': expr(e[2])
        elif k == 'call':
            for a in e[2]: expr(a)
    def block(stmts):
        for s in stmts:
            k = s[0]
            if k in ('return', 'do'): expr(s[1])
            elif k == 'let': expr(s[3])
            elif k == 'set':
                expr(s[2])
                if s[1][0] == 'load': expr(s[1][2])
            elif k == 'view': expr(s[3]); expr(s[4])
            elif k in ('guard', 'flags'):
                for e in s[1 if k == 'guard' else 2:]: expr(e)
            elif k in ('if', 'while'):
                expr(s[1]); block(s[2]); block(s[3])
            elif k == 'or4':
                for i in (1, 3, 5): expr(s[1][i])
                out.extend(('vector |', 'vector |'))
    block(body)
    return out


def machine_ops(code):
    out = []
    need(len(code) % 4 == 0, 'unaligned instruction range')
    for (w,) in struct.iter_unpack('<I', code):
        # A64 logical (shifted register): sf/opc/01010/shift/N/Rm/imm6/Rn/Rd.
        if w & 0x1f000000 == 0x0a000000:
            sf, opc, inv = w >> 31, (w >> 29) & 3, (w >> 21) & 1
            rd, rn, rm = w & 31, (w >> 5) & 31, (w >> 16) & 31
            shift, amount = (w >> 22) & 3, (w >> 10) & 63
            # Register moves are ORR Xd, XZR, Xm; they are not source ORs.
            if opc == 1 and not inv and rn == 31 and not shift and not amount:
                continue
            need(sf == 1 and not shift and not amount, 'semantic check: unsupported logical encoding')
            if inv:
                need(opc == 1 and rd == 10 and rn == 31 and rm == 10,
                     'semantic check: unsupported inverted logical operation')
                out.append('~')
            else:
                need(opc < 3 and rd == rn == 10 and rm == 11,
                     'semantic check: unsupported logical operands')
                out.append(('&', '|', '^')[opc])
        # Advanced SIMD three-same logical class; only the exposed ORR is admitted.
        elif w & 0x9f200c00 == 0x0e200c00:
            need(w in (0x4ea21c00, 0x4ea31c21),
                 'semantic check: unsupported vector logical operation')
            out.append('vector |')
    return out


def check_meaning(text, actual):
    sites = 0
    for name, args, body in Parser(text).parse():
        start, end = '_' + name, '_loom_end_' + name
        need(start in actual.symbols and end in actual.symbols, 'missing semantic range ' + name)
        wanted = source_ops(body)
        got = machine_ops(actual.bytes(actual.symbols[start], actual.symbols[end]))
        need(wanted == got, f'{name}: semantic bitwise mismatch: source {wanted}, machine {got}')
        sites += len(wanted)
    return sites
