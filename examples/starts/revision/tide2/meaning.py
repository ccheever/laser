"""Local scalar bitwise correspondence; no backend opcode table is imported."""
import struct
from build import Compiler, parse, Error

# Truth tables indexed by (left_bit * 2 + right_bit).
TRUTH = {'and': (0,0,0,1), 'or': (0,1,1,1), 'xor': (0,1,1,0),
         'not': (1,0,1,0)}

class Located(Compiler):
    def __init__(self, forms, schedule):
        super().__init__(forms, schedule)
        self.obligations = []

    def expr(self, expression):
        super().expr(expression)
        if isinstance(expression, list) and expression:
            op = expression[1] if expression[0]=='encoded' else expression[0]
            if op in TRUTH:
                self.obligations.append((4*(len(self.c.words)-1), op))


def prepare(source, schedule):
    # Source expressions supply meaning; the compiler supplies only locations.
    compiler = Located(parse(source), schedule)
    code, meta = compiler.compile()
    return code, meta, compiler.obligations


def logical(word, op):
    # A64 logical shifted register: sf opc 01010 shift N Rm imm6 Rn Rd.
    if word >> 31 != 1 or (word >> 24) & 31 != 10:
        raise Error('bitwise meaning: expected 64-bit logical instruction for '+op)
    rd, rn, rm = word & 31, (word >> 5) & 31, (word >> 16) & 31
    if (word >> 22) & 3 or (word >> 10) & 63:
        raise Error('bitwise meaning: unexpected shifted operand')
    if (rd, rn, rm) != ((10,31,10) if op == 'not' else (10,11,10)):
        raise Error('bitwise meaning: unexpected operand registers')
    opc, invert = (word >> 29) & 3, (word >> 21) & 1
    if opc == 3: raise Error('bitwise meaning: unexpected flag-setting operation')
    observed = []
    for a,b in ((0,0),(0,1),(1,0),(1,1)):
        if rn == 31: a = 0
        b ^= invert
        observed.append((a & b, a | b, a ^ b)[opc])
    if tuple(observed) != TRUTH[op]:
        raise Error('bitwise meaning: linked instruction does not implement '+op)


def verify_word(data, offset, op):
    logical(struct.unpack_from('<I', data, offset)[0], op)
