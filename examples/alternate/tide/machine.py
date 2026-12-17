"""Tide's machine contract. clang assembles. We parse instruction words separately."""
import re


class Error(Exception):
    pass


def need(condition, message):
    if not condition:
        raise Error(message)


def show(inst):
    return " ".join(map(str, inst))


conds = {0:"eq", 1:"ne", 2:"hs", 3:"lo", 8:"hi", 9:"ls"}
branch = {"b."+x for x in conds.values()} | {"b", "cbz", "cbnz"}
ends = branch | {"ret"}
# low d field, n field, m field
triples = {
    0x8b000000:"add", 0xcb000000:"sub", 0x8a000000:"and",
    0x8a200000:"bic", 0xaa000000:"orr", 0xca000000:"eor",
    0x9b007c00:"mul", 0x9ac00800:"udiv", 0x9ac02000:"lsl",
    0x9ac02400:"lsr", 0x9ac02c00:"ror",
    0x4e201c00:"vand", 0x4ea01c00:"vorr", 0x4e601c00:"vbic",
    0x6e201c00:"veor", 0x4ee08400:"vadd", 0x6ee08400:"vsub",
}
memory = {
    0x38606800:"ld1", 0x78607800:"ld2", 0xb8607800:"ld4", 0xf8607800:"ld8",
    0x38206800:"st1", 0x78207800:"st2", 0xb8207800:"st4", 0xf8207800:"st8",
    0x3ce06800:"ldq", 0x3ca06800:"stq",
}
# ldq/stq take an *unscaled byte offset*. Scalars index elements.
sizes = {"1":0,"2":1,"4":2,"8":3,"q":0}
doubles = {0x4e080c00:"dup", 0x6e205800:"vnot"}
shapes = {
    "movi":"xii","patch":"xii","mov":"xx","ux":"xx","not":"xx",
    "addi":"xxi","subi":"xxi","cmpi":"xi","cmp":"xx","addr":"xxxi",
    "madd":"xxxx","msub":"xxxx","scale":"xx","ret":"","nop":"","b":"l","cbz":"xl","cbnz":"xl",
    "stack8":"xi","stack4":"xi","dup":"vx","vnot":"vv",
}
shapes.update({k:"l" for k in branch if k.startswith("b.")})
shapes.update({k:"vvv" if k.startswith("v") else "xxx" for k in triples.values()})
shapes.update({k:"vxx" if k.endswith("q") else "xxx" for k in memory.values()})
registers = {"x": ["x%d"%i for i in range(18)],
             "v": ["v%d"%i for i in (*range(8), *range(16,32))]}


def valid(inst):
    op,*args = inst
    need(op in shapes and len(shapes[op]) == len(args), f"unsupported instruction {show(inst)}")
    for x,kind in zip(args, shapes[op]):
        if kind == "l":
            need(isinstance(x,str) and re.fullmatch("@[A-Za-z0-9_]+",x), f"invalid target {x}")
        elif kind == "i":
            need(type(x) is int and 0 <= x < 1 << 20, f"invalid immediate {x}")
        else:
            need(x in registers[kind], f"unavailable register {x} in {show(inst)}")


def decode(word, offset, labels):
    """Little-endian A64 subset, excluding SP, XZR, X18 and saved registers."""
    d = str(word & 31)
    n = str(word >> 5 & 31)
    m = str(word >> 16 & 31)
    key = word & ~0x1f03ff

    def target(bits, shift):
        sign = 1 << (bits - 1)
        dest = offset + 4 * (((word >> shift & (2*sign-1)) ^ sign)-sign)
        need(dest in labels, f"target +{dest} is not a block boundary")
        return labels[dest]

    if word == 0xd65f03c0:
        return ("ret",)
    if word == 0xd503201f:
        return ("nop",)
    if word >> 26 == 5:
        return ("b", target(26,0))
    if word & 0xff000010 == 0x54000000 and word & 15 in conds:
        return ("b."+conds[word&15], target(19,5))
    if word & 0xfe000000 == 0xb4000000:
        return ("cbnz" if word>>24 & 1 else "cbz","x"+d,target(19,5))
    if key in memory:
        op = memory[key]
        return (op, ("v" if op.endswith("q") else "x")+d,"x"+n,"x"+m)
    if key in triples and not (key==0xaa000000 and n=="31"):
        op = triples[key]
        r = "v" if op.startswith("v") else "x"
        return (op, r+d, r+n, r+m)
    if word & 0xffe08000 in (0x9b000000,0x9b008000):
        return ("msub" if word & 0x8000 else "madd","x"+d,"x"+n,"x"+m,"x"+str(word>>10 & 31))
    if word & ~1023 == 0xd37df000:
        return ("scale","x"+d,"x"+n)
    if word & ~1023 in doubles:
        op = doubles[word & ~1023]
        return (op,"v"+d, ("v" if op=="vnot" else "x")+n)
    if word & ~0x1f001f in (0xaa0003e0,0x2a0003e0,0xaa2003e0):
        return ("not" if word & (1<<21) else "mov" if word>>31 else "ux", "x"+d, "x"+m)
    if word & ~0x1f03e0 == 0xeb00001f:
        return ("cmp","x"+n,"x"+m)
    if word & 0xffc0001f == 0xf100001f:
        return ("cmpi","x"+n,word >> 10 & 4095)
    if word >> 22 in (0xf9400000>>22,0xb9400000>>22) and n == "31":
        width = 8 if word >> 30 == 3 else 4
        return ("stack"+str(width),"x"+d,width * (word>>10 & 4095))
    if word & 0xffc00000 in (0x91000000,0xd1000000):
        return ("subi" if word>>30 & 1 else "addi","x"+d,"x"+n,word>>10 & 4095)
    if word & 0xff800000 in (0xd2800000,0xf2800000):
        return ("patch" if word >> 29 & 1 else "movi","x"+d,word>>5 & 65535,16*(word>>21 & 3))
    if word & 0xffe00000 == 0x8b000000:
        return ("addr","x"+d,"x"+n,"x"+m, word>>10 & 63)
    raise Error(f"unknown instruction 0x{word:08x}")


def asm(inst, prefix):
    """No source strings reach the assembler except validated identifiers."""
    valid(inst)
    op,*a = inst
    if op in ends or op == "nop":
        return op+" "+", ".join(v.replace("@",prefix) for v in a)
    d = a[0]
    if op in ("movi","patch"):
        return ("movz" if op=="movi" else "movk")+f" {d}, #{a[1]}, lsl #{a[2]}"
    if op in ("addi","subi","cmpi"):
        return op[:-1]+" "+", ".join(a[:-1])+f", #{a[-1]}"
    if op in ("stack4","stack8"):
        return "ldr "+(d.replace("x","w") if op=="stack4" else d)+f", [sp, #{a[1]}]"
    if op == "scale":
        return f"lsl {d}, {a[1]}, #3"
    if op == "addr":
        return f"add {d}, {a[1]}, {a[2]}, lsl #{a[3]}"
    if op in memory.values():
        width = op[-1]
        what = ("ldr" if op[:2]=="ld" else "str")+{"1":"b","2":"h"}.get(width,"")
        dst = d.replace("v","q") if width=="q" else d if width=="8" else d.replace("x","w")
        scale = sizes[width]
        suffix = f", lsl #{scale}" if scale else ""
        return f"{what} {dst}, [{a[1]}, {a[2]}{suffix}]"
    if op == "dup":
        return f"dup {d}.2d, {a[1]}"
    if op.startswith("v"):
        view = ".2d" if op in ("vadd","vsub") else ".16b"
        return op[1:]+" "+", ".join(x+view for x in a)
    if op == "ux":
        return "mov "+", ".join(x.replace("x","w") for x in a)
    if op == "not":
        return f"mvn {d}, {a[1]}"
    return op+" "+", ".join(a)


class Terms:
    """Hash-consed terms. No solver, sampled inputs or exponential expansion."""
    def __init__(self):
        self.table = {}

    def make(self, op, *args):
        if op in ("hi","hs"):
            return self.make("lo" if op=="hi" else "ls",args[1],args[0])
        if op in ("madd","msub"):
            return self.make("add" if op=="madd" else "sub",args[2],self.make("mul",*args[:2]))
        if op in ("and","orr","eor","mul","vadd","vorr","veor","vand","add","eq","ne"):
            args = tuple(sorted(args))
        if op in ("vorr","vand","orr","and") and args[0]==args[1]:
            return args[0]
        if op in ("bic","vbic"):
            return self.make("and" if op=="bic" else "vand", args[0],
                             self.make("not" if op=="bic" else "vnot",args[1]))
        return self.table.setdefault((op,*args),len(self.table))

    def effects(self, code):
        m = self.make
        env = {r:m("initial",r) for regs in registers.values() for r in regs}
        writes,reads,flags,exit_point = [],[],None,None
        for inst in code:
            valid(inst)
            need(exit_point is None, "operation after block exit")
            op,*args = inst
            v = [env.get(x,x) for x in args]
            if op in ("cmp","cmpi"):
                flags = (v[0], v[1] if op=="cmp" else m("constant",v[1]))
            elif op.startswith("b."):
                need(flags is not None,"branch reads missing flags")
                exit_point = (m(op[2:],*flags),v[0])
            elif op in ("cbnz","cbz"):
                exit_point = (m("ne" if op=="cbnz" else "eq",v[0],m("constant",0)),v[1])
            elif op in ("ret","b"):
                exit_point = inst
            elif op == "nop":
                continue
            elif op.startswith("st") and not op.startswith("stack"):
                writes.append((op,*v))
            else:
                if op.startswith("ld") or op.startswith("stack"):
                    t = m(op,len(writes),*v[1:])
                    reads.append(t)
                elif op == "mov":
                    t = v[1]
                elif op == "movi":
                    t = m("constant",v[1]<<v[2])
                elif op == "patch":
                    t = m("patch", *v)
                elif op in ("addi","subi"):
                    t = m(op[:-1],v[1],m("constant",v[2]))
                elif op == "addr" and not v[3]:
                    t = m("add",v[1],v[2])
                else:
                    t = m(op,*v[1:])
                env[args[0]] = t
        # Branch flags never flow into another block. All registers do.
        return {"exit":exit_point, "ordered edits":writes, "reads":sorted(reads), **env}

    def prove(self, original, candidate):
        expected = self.effects(original)
        got = self.effects(candidate)
        for key in expected:
            need(expected[key]==got[key], f"different {key} at block boundary")
