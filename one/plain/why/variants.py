# The same generated C with one thing changed, to see what the time goes to.
#   variants.py ALL.c RT_FOLDER OUT_FOLDER      then race them: race time CSV NAMES base=OUT/base.dylib sub=OUT/sub.dylib ...
import os, re, shutil, subprocess, sys
c, rt, out = open(sys.argv[1]).read(), sys.argv[2], sys.argv[3]
c = re.sub(r'#include "[^"]*/(\w+\.h)"', r'#include "\1"', c)
h = open(rt + "/rt.h").read()
def swap(s, a, b):
    assert a in s, a
    return s.replace(a, b, 1)
sub = lambda h: swap(h, "OP(sub, t, return !__builtin_sub_overflow(a, b, r);)", "OP(sub, t, if (S) return !__builtin_sub_overflow(a, b, r); if (a < b) return 0; *r = (t)(a - b); return 1;)")
ix = lambda h: swap(h, next(l for l in h.split("\n") if l.startswith("static inline u64 ix(")), "#define ix(i, n, at) ({ __auto_type i_ = (i); if (__builtin_expect(i_ >= (n), 0)) stops(at); i_; })")
i = c.index("    l4__ = ((u32)0ull); l5_end = p_n;"); j = c.index("goto go3; end4:;", i) + 16
fill = c[:i] + "    memset(l0_slots.p, 0, p_n * sizeof *l0_slots.p); l0_slots.len = p_n;" + c[j:]
half = re.sub(r"^static [^;\n]*\bf_\w+\([^;\n]*\) \{", lambda m: m[0] + "".join(f" __builtin_assume({p}.len <= 0x7fffffffu);" for p in re.findall(r"S_\w+ (p_\w+)", m[0])), c, flags=re.M)
flags = "-w -fno-strict-aliasing -O3 -fno-stack-protector -shared -fPIC".split()
def make(name, c, h, *more):
    top = f"{out}/{name}"
    os.makedirs(top, exist_ok=True)
    open(top + "/all.c", "w").write(c); open(top + "/rt.h", "w").write(h); shutil.copy(rt + "/lists.h", top)
    subprocess.check_call(["clang", *flags, *more, "-I", top, "-o", f"{out}/{name}.dylib", top + "/all.c"])
make("base", c, h)
make("sub", c, sub(h))                                  # a - b: `if (a < b)` and not __builtin_sub_overflow
make("ix", c, ix(h))                                    # an index is compared in its own width and not in 64 bits
make("both", c, ix(sub(h)))
make("halfboth", half, ix(sub(h)))                      # and C is told that no array has more than 2^31 elements
make("fill", fill, h)                                   # the slots of the table are cleared at once and not added
make("fillix", fill, ix(h))
make("al64", c, h, "-falign-functions=64")              # nothing but another place in memory
make("noout", c, h, "-mno-outline")
