"""`raw NAME arm64:`, the instructions that ship in the place of a function, on their author's word. LLP 0068.004.000.

The function itself says what we believe that they do, for instance what a device does with a word that is written to it. That is what `ask`, `check`, `stops` and `run` see, so
they need to know nothing of this file, but that each answer names whom it takes at their word. Only `build` for a machine that the instructions are for takes them. They are the
whole function and are called as C calls. Nobody looks at what they do."""
import re

from joins import NO_SLP
from syntax import Wrong


def settle(g):
    """After all files are there: each has a function to stand for, and one that instructions can be."""
    for n, (_, at, _, _, text, line) in g.raw.items():
        d = g.decls.get(n, " ")
        steps = [x for x in (re.sub(r"//.*", "", x).strip() for x in text.split("\n")) if x]
        if d[0] != "fn" or d[6:]:
            g.errors.append(Wrong(at, f"there is no function {n} that says what these instructions do. Write it beside them, as `fn {n}(…)`" if d[0] == " " else f"{n} can't have instructions of its own: that takes a plain `fn`"))
        elif n in g.fast or n in g.turned or n in g.asm:
            g.errors.append(Wrong(at, f"{n} has a fast body as well, and only one of the two can ship"))
        elif not steps or not re.match(r"(ret|eret|b|br)\b(?!\.)", steps[-1]):
            g.errors.append(Wrong(line, "the last instruction is `ret`, `eret`, `b` or `br`, because nobody knows what comes after it"))


def symbol(g, d, head):
    """C that knows the function by its name, and the instructions themselves. For Clang it is somebody else's, so it takes nothing for granted."""
    from program import loan
    _, _, n, begins, text, line = g.raw[d[2]]
    for mode, p, t in g.params(d):
        if mode == "read" and not loan(t) and isinstance(t, tuple):
            raise Wrong(d[1], f"{p} would come in registers or not, as C likes. What has instructions takes words, slices, and what is `edit` or `shared`")
    if isinstance(d[4] and g.type(d[4], d[1]), tuple):
        raise Wrong(d[1], "what has instructions gives a word or nothing")
    steps = [x for x in (re.sub(r"//.*", "", x).strip() for x in text.split("\n")) if x]
    code = "".join('    "' + x.replace("\\", "\\\\").replace('"', '\\"') + '\\n"\n' for x in steps)
    return f'extern {head} NAMED("{n}");\n__asm__(".text\\n.globl " NAME_1(__USER_LABEL_PREFIX__) "{n}\\n.balign {begins}\\n" NAME_1(__USER_LABEL_PREFIX__) "{n}:\\n"\n{code});'


BARE = ["--target=aarch64-none-elf", "-ffreestanding", "-mgeneral-regs-only", "-mstrict-align", "-fno-pic", "-ffunction-sections", "-fdata-sections", *NO_SLP]


def bare(tool, g, text, out, flags, at):
    """A program with nothing under it, for `--target arm64-bare`: it begins at `raw start`, and lies in memory from `at` on."""
    import subprocess as sp
    import tempfile
    from pathlib import Path
    from targets import tool_for
    if "start" not in g.raw or g.decls.get("stopped", " ")[0] != "pub":
        raise tool.Mistakes("a program with nothing under it needs `raw start arm64:`, which sets the stack and goes on, and `pub fn stopped(why: u8[])`, which is called when a check fails")
    here = Path(__file__).resolve().parent
    text = "#define STOPPED(code) bare_stop_(WHY_OF(code), PLACE_OF(code))\n_Noreturn void bare_stop_(const char *, const char *, unsigned);\n" + text + '\n#include "bare/bare.h"\n'
    with tempfile.TemporaryDirectory() as d:
        c, o = Path(d, f"{out.stem}.c"), Path(d, "o.o")
        c.write_text(text)
        done = sp.run(["clang", *BARE, "-nostdlibinc", "-isystem", str(here / "wasm"), "-I", str(here), *(flags or tool.SHIPPED), "-w", "-c", "-o", str(o), str(c)], capture_output=True, text=True)
        if not done.returncode:
            done = sp.run([tool_for(tool, "ld.lld"), "-e", "start", f"-Ttext={at:#x}", "-z", "max-page-size=4096", "--gc-sections", "-o", str(out), str(o)], capture_output=True, text=True)
    if done.returncode:
        raise tool.Mistakes("a list takes memory from a system, and there is none" if re.search("undefined symbol: (malloc|realloc|free)", done.stderr) else tool.disliked(done.stderr))
    tool.promised(g, text, out, how=[*BARE, "-nostdlibinc", "-isystem", str(here / "wasm"), "-I", str(here)])
    return 0


def on_word(g, names):
    """Whom an answer about these functions takes at their word."""
    return sorted({n for f in names for n in g.under(f) | {f} if n in g.raw})


def begun(g, names):
    """Who says how a device is, by making its record. That is a belief as well."""
    from names import nodes
    return sorted({n for f in names for n in g.under(f) | {f} if g.devices & {*re.findall(r"\w+", repr(g.copies.get(n, ()))), *(x for e in nodes(g.decls[n][5]) for x in e if isinstance(x, str))}})
