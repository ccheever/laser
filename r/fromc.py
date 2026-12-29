"""Constants from C: python3 -B laser.py from-c vm.h -o world.lsrr T_done 'I_*' W_EPOCH='offsetof(struct World, epoch)' -- -Isrc -DWITH_ALL

Clang works out each number, with the flags behind `--`. `I_*` is every enum and macro that begins so and is a whole number. NAME:u32=… gives the constant a type. Beside world.lsrr comes world_check.c:
compile it with the rest of your C, with the same flags as there. It is an error as soon as a number is no longer the same. LLP 0068.027.003."""
import os
import re
import shlex
import subprocess as sp
import sys
import tempfile
from pathlib import Path

ENUM = re.compile(r"\benum\b[^{};()]*\{([^}]*)\}")


def clang(text, flags, *more):
    with tempfile.TemporaryDirectory() as t:
        (Path(t) / "from.c").write_text(text)
        return sp.run(["clang", *flags, "-w", *more, f"{t}/from.c", "-o", "-"], stdin=sp.DEVNULL, stdout=sp.PIPE, stderr=sp.PIPE, text=True)


def numbers(head, wanted, flags):
    """What each expression is, or what Clang has against it: a dict, and one of its messages."""
    out, bad, wanted = {}, {}, dict(wanted)
    while True:
        names = [*wanted]
        lines = [f"_Static_assert(_Generic(({wanted[n]}), float: 0, double: 0, long double: 0, default: 1), \"it is a float\"); enum {{ from_ok{i} = ({wanted[n]}) != 0 }}; long long from_c{i} = (long long)({wanted[n]}); char from_n{i} = ({wanted[n]}) < 0;" for i, n in enumerate(names)]
        d = clang(f"{head}#line 1 \"wanted\"\n" + "\n".join(lines) + "\n", flags, "-S", "-emit-llvm", "-O0", "-g0", "-fno-lto", "-ferror-limit=0")
        wrong = {int(m[1]) - 1: m[2] for m in reversed([*re.finditer(r"^wanted:(\d+):\d+: (?:fatal )?error: (.*)", d.stderr, re.M)])}
        if d.returncode == 0:
            got = {m[1]: int(m[2]) for m in re.finditer(r"^@(from_[cn]\d+) = .*?\bglobal i\d+ (-?\d+)", d.stdout, re.M)}
            return {n: got[f"from_c{i}"] if got[f"from_n{i}"] else got[f"from_c{i}"] % 2**64 for i, n in enumerate(names)}, bad
        if not wrong or not names:
            sys.exit(print(d.stderr[:3000], file=sys.stderr) or 2)
        for i, why in wrong.items():
            bad[names[i]] = why
            del wanted[names[i]]


def main(args):
    given, flags = (args[:args.index("--")], args[args.index("--") + 1:]) if "--" in args else (args, [])
    if "-o" not in given[:-1] or not (out := Path(given.pop(given.index("-o") + 1))).suffix == ".lsrr" or given.remove("-o") or len(given) < 2:
        return print(__doc__, file=sys.stderr) or 2
    header, *asked = given
    check = out.with_name(out.stem + "_check.c")
    if by_hand := [str(p) for p in (out, check) if p.exists() and "laser.py from-c" not in p.read_text().partition("\n")[0]]:
        return print(f"{' and '.join(by_hand)} did not come from this command, so it stays as it is. Say another name", file=sys.stderr) or 2
    near = os.path.relpath(header, out.parent) if Path(header).is_file() else header
    head = f'#include <stddef.h>\n#include "{Path(header).resolve() if Path(header).is_file() else header}"\n'
    wanted, types, loose = {}, {}, set()
    if any("*" in x for x in asked):
        text, macros = clang(head, flags, "-E", "-P"), clang(head, flags, "-E", "-dM")
        if text.returncode or macros.returncode:
            return print((text.stderr or macros.stderr)[:3000], file=sys.stderr) or 2
        there = [m[0] for e in ENUM.finditer(text.stdout) for x in e[1].split(",") if (m := re.match(r"\w+", x.strip()))] + re.findall(r"^#define (\w+) \S", macros.stdout, re.M)
    for x in asked:
        if not (m := re.fullmatch(r"(\w+)(\*)?(?::(\w+))?(?:=(.+))?", x, re.S)) or m[2] and m[4]:
            return print(f"{x} is neither a name nor NAME* nor NAME='what it is in C'", file=sys.stderr) or 2
        found = sorted({n for n in there if n.startswith(m[1])} - {*wanted}) if m[2] else [m[1]]
        if not found:
            return print(f"nothing in {header} begins with {m[1]}", file=sys.stderr) or 2
        loose |= {*found} if m[2] else set()
        wanted.update((n, m[4] or n) for n in found)
        types.update((n, f": {m[3]}" if m[3] else "") for n in found)
    values, bad = numbers(head, wanted, flags)
    if odd := [n for n in bad if n not in loose]:
        return print("\n".join(f"{n} is no whole number that C knows beforehand: {bad[n]}" for n in odd), file=sys.stderr) or 2
    how = f"laser.py from-c {shlex.join(args)}"
    say = lambda v: str(v) if abs(v) < 1 << 16 else hex(v)
    out.write_text(f"// {how}\n" + "".join(f"const {n}{types[n]} = {say(v)}\n" for n, v in values.items()))
    big = lambda v: f"{say(v)}ULL" if v >= 1 << 63 else say(v)
    check.write_text(f"/* {how.replace('*/', '* /').replace('/*', '/ *')}\n   Compile this with the rest of your C, with the same flags. */\n#include <stddef.h>\n#include \"{near}\"\n"
                     + "".join(f'_Static_assert(({wanted[n]}) == {big(v)}, "{n} is not what {out.name} says. Make it anew: its first line says how");\n' for n, v in values.items()))
    left = f", without {', '.join(sorted(bad))}, which are no whole numbers" if bad else ""
    return print(f"{len(values)} constants in {out}{left}. {check} goes with the rest of your C") or 0
