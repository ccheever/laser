"""Does the processor do what `blocks/Blocks/Arm.lean` says?

    python3 -B tests/arm.py [WORDS [STATES [SEED]]]      so many words for each line of the table, and states for each kind of instruction

Lean invents the words, the model and the processor work out the same states, and each says one number for everything that is there after it: all
registers, the flags and the memory. `model` checks that this test notices anything: it plants mistakes in the model."""
import collections
import os
import platform
import re
import subprocess as sp
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
BLOCKS = HERE.parent / "blocks"
TOOL = BLOCKS / ".lake/build/bin/blocks"

# One function for each word. Everything is saved and loaded, and `sp`, x18, x29 and x30 stay out of it.
STUB = """
	.macro T name, word:vararg
	.p2align 4
\\name:
	stp x29, x30, [sp, #-176]!
	stp x19, x20, [sp, #16]
	stp x21, x22, [sp, #32]
	stp x23, x24, [sp, #48]
	stp x25, x26, [sp, #64]
	stp x27, x28, [sp, #80]
	stp d8, d9, [sp, #96]
	stp d10, d11, [sp, #112]
	stp d12, d13, [sp, #128]
	stp d14, d15, [sp, #144]
	str x0, [sp, #160]
	bl load
	\\word
	bl save
	ldp x19, x20, [sp, #16]
	ldp x21, x22, [sp, #32]
	ldp x23, x24, [sp, #48]
	ldp x25, x26, [sp, #64]
	ldp x27, x28, [sp, #80]
	ldp d8, d9, [sp, #96]
	ldp d10, d11, [sp, #112]
	ldp d12, d13, [sp, #128]
	ldp d14, d15, [sp, #144]
	ldp x29, x30, [sp], #176
	ret
	.endm
	.text
	.p2align 4
"""


def both(op, pairs):
    return "".join(f"\t{op} {a}, {b}, [{where}]\n" for a, b, where in pairs)


def plumbing():
    x = [(f"x{r}", f"x{r + 1}", f"x0, #{8 * r}") for r in range(2, 28, 2) if r != 18]
    v = lambda base: [(f"q{r}", f"q{r + 1}", f"{base}, #{16 * r}") for r in range(0, 32, 2)]
    load = "load:\n\tldr x1, [x0, #248]\n\tlsl x1, x1, #28\n\tmsr nzcv, x1\n\tadd x1, x0, #256\n" + both("ldp", v("x1")) + both("ldp", x)
    load += "\tldr x19, [x0, #152]\n\tldr x28, [x0, #224]\n\tldp x0, x1, [x0]\n\tret\n"
    save = "save:\n\tstr x1, [sp, #168]\n\tmov x1, x0\n\tldr x0, [sp, #160]\n\tstr x1, [x0]\n\tldr x1, [sp, #168]\n\tstr x1, [x0, #8]\n" + both("stp", x)
    save += "\tstr x19, [x0, #152]\n\tstr x28, [x0, #224]\n\tmrs x1, nzcv\n\tlsr x1, x1, #28\n\tstr x1, [x0, #248]\n\tadd x1, x0, #256\n" + both("stp", v("x1")) + "\tret\n"
    return load + save


def source(tests):
    jump = lambda w: w >> 24 == 0x54 or w >> 25 & 0x3F in (0x1A, 0x1B)
    out = [STUB, plumbing()]
    for n, (w, *_) in enumerate(tests):
        out.append(f"\tT _t{n}, .inst {w:#010x}" + (", 0x91000400" if jump(w) else "") + "\n")  # add x0, x0, #1
    out.append("\t.const_data\n\t.globl _tests, _count\n\t.p2align 3\n_tests:\n")
    out += [f"\t.quad _t{n}\n\t.long {', '.join(map(str, t[1:]))}, 0\n" for n, t in enumerate(tests)]
    return "".join(out) + f"_count:\n\t.long {len(tests)}\n"


def names(tests, d):
    """What an independent disassembler calls them, with the kind of the lanes."""
    (d / "words.s").write_text("\t.text\n" + "".join(f"\t.inst {t[0]:#010x}\n" for t in tests))
    sp.run(["clang", "-c", d / "words.s", "-o", d / "words.o"], check=True)
    said = sp.run(["xcrun", "llvm-objdump", "-d", "--no-show-raw-insn", "--mattr=+all", d / "words.o"], capture_output=True, text=True, check=True).stdout
    out = []
    for line in said.splitlines():
        if m := re.match(r"\s*[0-9a-f]+:\s+(\S+)\s*(.*)", line):
            kind = re.search(r"\.(\d*[bhsdq])\b", m[2])
            out.append(m[1] + ("." + kind[1] if kind else ""))
    return out


def compare(tool, words, states, seed, d):
    """The tests, what they are called, and those where the processor and the model of this `tool` differ, each with the first such state."""
    lines = sp.run([TOOL, "invent", str(words), str(seed)], capture_output=True, text=True, check=True).stdout.splitlines()
    tests = [tuple(map(int, l.split(" ")[:5])) for l in lines]
    said = names(tests, d)
    kinds = collections.Counter(said)
    tests = [(*t, max(1, -(-states // kinds[n]))) for t, n in zip(tests, said)]
    (d / "tests.s").write_text(source(tests))
    (d / "tests").write_text("".join(" ".join(map(str, t)) + "\n" for t in tests))
    sp.run(["clang", "-O1", HERE / "arm_try.c", d / "tests.s", "-o", d / "try"], check=True)
    with open(d / "real", "w") as f:
        real = sp.Popen([d / "try"], stdout=f)
        model = sp.run([tool, "try", d / "tests"], capture_output=True, text=True, check=True).stdout.splitlines()
        if real.wait():
            raise SystemExit(f"the processor didn't like one of them: {real.returncode}")
    real = (d / "real").read_text().splitlines()
    assert len(real) == len(model) == len(tests), (len(real), len(model), len(tests))
    bad = []
    for n, (a, b) in enumerate(zip(real, model)):
        if a != b:
            bad.append((n, next((j for j, (x, y) in enumerate(zip(a.split(), b.split())) if x != y), 0)))
    return tests, said, bad


def places():
    return [f"x{r}" for r in range(31)] + ["flags"] + [f"v{r}.{h}" for r in range(32) for h in ("low", "high")] + [f"memory {8 * k}" for k in range(64)] + ["stopped"]


def main(words=60, states=100, seed=1):
    if platform.machine() != "arm64":
        return print("no arm64 here, so nothing to compare") or 0
    with tempfile.TemporaryDirectory(prefix="laser-") as d:
        d = Path(d)
        tests, said, bad = compare(TOOL, words, states, seed, d)
        for n, j in bad[:12]:
            s = 1000003 * n + j
            real = sp.run([d / "try", str(n), str(s)], capture_output=True, text=True).stdout.split()
            model = sp.run([TOOL, "tell", *map(str, tests[n][:5]), str(s)], capture_output=True, text=True).stdout.split()
            print(f"WRONG {said[n]} {tests[n][0]:#010x} {tests[n][1:]} state {s}: " + (
                ", ".join(f"{p}: {int(a):#x} here, {int(b):#x} in the model" for p, a, b in zip(places(), real, model) if a != b)[:300] if len(real) == len(model) else " ".join(model)))
        kinds = collections.Counter(said)
        print(f"{len(tests)} words of {len(kinds)} kinds, {len({k.split('.')[0] for k in kinds if not k.startswith('b.')})} names, in {sum(t[5] for t in tests)} states, "
              f"{states} or more for each kind: {len(bad)} words differ from this processor")
        lost = NAMES - {k.split(".")[0] for k in kinds} if words >= 400 else set()
        if lost:
            print(f"WRONG nothing was tried for {' '.join(sorted(lost))}")
        if os.environ.get("KINDS"):
            print(" ".join(f"{k}:{c}" for k, c in sorted(kinds.items())))
        return len(bad) + len(lost)


# What a full run has to have met, so that nothing goes missing unseen: `smulh` once did. Other names for the same thing aren't here.
NAMES = set("""
    abs adc adcs add addhn addhn2 addp adds addv and ands asr b bfi bfxil bic bics bif bit bsl cbnz cbz ccmn ccmp cls clz cmeq cmge cmgt cmhi cmhs cmle cmlt cmn
    cmp cmtst cnt csel csinc csinv csneg dup eon eor ext extr fmov ld1 ld1r ld2 ld3 ld4 ldnp ldp ldr ldrb ldrh ldrsb ldrsh ldrsw ldur ldurb ldurh ldursb ldursh ldursw
    lsl lsr madd mla mls mov movi movk msub mul mvn mvni neg nop orn orr prfm prfum raddhn raddhn2 rbit rev rev16 rev32 rev64 ror rshrn rshrn2 rsubhn
    rsubhn2 saba sabal sabal2 sabd sabdl sabdl2 sadalp saddl saddl2 saddlp saddlv saddw saddw2 sbc sbcs sbfiz sbfx sdot shadd shl shll shll2 shrn shrn2 shsub sli smaddl
    smax smaxp smaxv smin sminp sminv smlal smlal2 smlsl smlsl2 smov smsubl smulh smull smull2 sqadd sqshrn sqshrn2 sqshrun sqshrun2 sqsub sqxtn sqxtn2 sqxtun
    sqxtun2 srhadd sri srshr srsra sshll sshll2 sshr ssra ssubl ssubl2 ssubw ssubw2 st1 st2 st3 st4 stnp stp str strb strh stur sturh sub subhn subhn2 subs tbl tbnz tbx
    tbz trn1 trn2 tst uaba uabal uabal2 uabd uabdl uabdl2 uadalp uaddl uaddl2 uaddlp uaddlv uaddw uaddw2 ubfiz ubfx udot uhadd uhsub umaddl umax umaxp umaxv umin uminp
    uminv umlal umlal2 umlsl umlsl2 umov umsubl umulh umull umull2 uqadd uqshrn uqshrn2 uqsub uqxtn uqxtn2 urhadd urshr ursra ushll ushll2 ushr usra usubl usubl2
    usubw usubw2 uzp1 uzp2 xtn xtn2 zip1 zip2
""".split())

MISTAKES = [
    ("carry of an addition", "addFlags a b r (.lt r a)", "addFlags a b r (.lt a r)"),
    ("the second borrow of sbc", "subFlags a b r (inv (or' (.lt a b) (.lt t no)))", "subFlags a b r (inv (.lt a b))"),
    ("overflow of a subtraction", "carry (top (and' (xor' a b) (xor' a r)))", "carry (top (and' (xor' a r) (xor' b r)))"),
    ("`hi` without the Z flag", "flip c (and' (← getFlag 2) (inv (← getFlag 1)))", "flip c (← getFlag 2)"),
    ("greater for greater or equal", "| 6 => .ok (mask (least u b a))", "| 6 => .ok (mask (inv (least u a b)))"),
    ("signed for unsigned", "let far (u : Nat) : Ex Γ w := if u = 1 then", "let far (u : Nat) : Ex Γ w := if u = 0 then"),
    ("the upper half of a signed product", "(.cut 64 64 (mul (ext (f 'u') 128 (← getX 64 (f 'n'))) (ext (f 'u') 128 (← getX 64 (f 'm')))))", "(.cut 64 64 (mul (ux 128 (← getX 64 (f 'n'))) (ux 128 (← getX 64 (f 'm')))))"),
    ("RARE: a table look-up behind the end", "(if f 'x' = 1 then d else lit 8 0)", "d"),
    ("zip2 begins one too early", "table fun j => k * (n / 2) + j / 2 + n * (j % 2)", "table fun j => k * (n / 2 - 1) + j / 2 + n * (j % 2)"),
    ("xtn keeps the upper half", "if q = 0 then setV r (lanes 0 s) e else setUpper r s e", "if q = 0 then setV r (lanes 1 s) (.mix (lanes 0 s) (List.range (lanes 1 s)) e e) else setUpper r s e"),
    ("ldp reads the same twice", "transfer (f 'v') s (f 'l') (f 'T') (f 'n') (off + (1 <<< s : Nat))", "transfer (f 'v') s (f 'l') (f 'T') (f 'n') off"),
    ("movk forgets the rest", "(or' (and' (← getX w (f 'd')) (inv (lit w (65535 <<< s)))) (lit w (f 'i' <<< s)))", "(lit w (f 'i' <<< s))"),
    ("ccmp has its flags the other way round", "(lit 1 (f 'f' >>> (3 - j)))", "(lit 1 (f 'f' >>> j))"),
    ("ldrsb without the sign", "setX t (sx 64 (unbytes (8 * n) (← loads r off n)))", "setX t (ux 64 (unbytes (8 * n) (← loads r off n)))"),
    ("post-increment before the load", "| 1 => go 0; move r r off", "| 1 => go off; move r r off"),
    ("post-increment forgotten", "| 1 => go 0; move r r off", "| 1 => go 0"),
    ("usra doesn't add", "| _, 2 => .ok (add d (far u))", "| _, 2 => .ok (far u)"),
    ("RARE: clz of 0", "(lit w (w - 1 - j)) e) (lit w w)", "(lit w (w - 1 - j)) e) (lit w (w - 1))"),
    ("dup of a register fills one lane (this one was real)", "setV (f 'd') n (lane 0 (← getX w (f 'n')))", "setV (f 'd') n (← getX w (f 'n'))"),
    ("RARE: sqadd stops at the wrong end", "| 1 => let r := add a b\n    .ok (if u = 1 then .pick (.lt r a) (ones w) r else .pick (top (and' (xor' a r) (xor' b r))) (.pick (top a)", "| 1 => let r := add a b\n    .ok (if u = 1 then .pick (.lt r a) (ones w) r else .pick (top (and' (xor' a r) (xor' b r))) (.pick (top r)"),
    ("the upper half of a 64-bit vector stays", "setV (f 'd') n (← lift' (same", "setV (f 'd') 16 (← lift' (same"),
]


def model(states=100):
    """Plants each mistake in a copy of the model, and says which of them this test doesn't see."""
    import shutil
    missed = 0
    with tempfile.TemporaryDirectory(prefix="laser-") as d:
        d = Path(d)
        shutil.copytree(BLOCKS, d / "blocks", symlinks=True, ignore=shutil.ignore_patterns("kept"))
        path = d / "blocks/Blocks/Arm.lean"
        text = path.read_text()
        for name, old, new in MISTAKES:
            assert text.count(old) == 1, (name, text.count(old))
            path.write_text(text.replace(old, new))
            built = sp.run(["lake", "build", "blocks"], cwd=d / "blocks", capture_output=True, text=True)
            if built.returncode:
                raise SystemExit(f"{name}: {built.stdout[-2000:]}")
            _, said, bad = compare(d / "blocks/.lake/build/bin/blocks", 60, states, 1, d)
            missed += not bad
            print(f"{'seen' if bad else 'MISSED'}: {name}" + (f", with {' '.join(sorted({said[n] for n, _ in bad})[:6])}" if bad else ""), flush=True)
    print(f"{len(MISTAKES) - missed} of {len(MISTAKES)} planted mistakes seen")
    return missed


if __name__ == "__main__":
    sys.exit(bool(model() if sys.argv[1:] == ["model"] else main(*map(int, sys.argv[1:]))))
