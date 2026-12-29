"""The same functions for Node, Bun and browsers: `laser.py build FILE.lsrr --wasm FOLDER` writes one `.mjs`, with the WebAssembly in it, and
its types beside it.

`js_glue.py` writes the JavaScript, and `js_wasm.mjs` is the part of it that is always the same. They do what `one/js/bridge` does for Ibex, by
the same rules. Apple's clang does not write WebAssembly, so this looks for another one: the one in LASER_WASM_CLANG, or what Homebrew has."""
import glob
import os
import re
import shutil
import subprocess as sp
import tempfile
from pathlib import Path

from generic import outward
from js import ready, seen, typed
from js_glue import Glue, module
from js_types import types
from js_units import build_units
from laws import HERE

STACK = 1 << 20                                             # for what C keeps in memory. An engine has a stack of its own for the rest
FLAGS = ["--target=wasm32", "-mbulk-memory", "-mbulk-memory-opt", "-msimd128", "-nostdlib", "-fvisibility=hidden", "-w", "-fno-strict-aliasing", "-ffp-contract=off"]
LINKED = ["--no-entry", "--export-dynamic", "--export=__stack_pointer", "--stack-first", "-z", f"stack-size={STACK}", "--max-memory=4294967296", "--gc-sections"]


def tools(tool):
    """A clang that writes WebAssembly, and the linker beside it."""
    homes, old = sorted(glob.glob("/opt/homebrew/opt/llvm*/bin/clang") + glob.glob("/usr/local/opt/llvm*/bin/clang"), reverse=True), None
    for c in filter(None, [os.environ.get("LASER_WASM_CLANG"), *homes, shutil.which("clang")]):
        if "wasm32" not in sp.run([c, "--print-targets"], capture_output=True, text=True).stdout:
            continue
        said = sp.run([c, "--version"], capture_output=True, text=True).stdout
        if (m := re.search(r"version (\d+)", said)) and int(m[1]) < 22:       # Apple's 21 gives wrong numbers where a product of bytes is moved by a number for each. 22 is right, and nobody has looked at those between
            old = old or said.split("\n")[0]
            continue
        links = [str(Path(c).with_name("wasm-ld")), shutil.which("wasm-ld"), *sorted(glob.glob("/opt/homebrew/opt/lld*/bin/wasm-ld") + glob.glob("/usr/local/opt/lld*/bin/wasm-ld"), reverse=True)]
        for ld in links:
            if ld and Path(ld).exists():
                return c, ld
    raise tool.Mistakes((f"{old} makes wrong WebAssembly of some loops over bytes, so it takes Clang 22 or later. " if old else "") + "WebAssembly needs a clang that can write it, and wasm-ld. `brew install llvm lld` has both, or say where it is with LASER_WASM_CLANG")


def build_wasm(tool, path, folder, flags, whole):
    g, text, about = ready(tool, path, True, whole)
    if any(Path(x).suffix.lower() == ".s" for x in tool.objects(path)):
        raise tool.Mistakes(f"{path.name} has functions in assembly, and WebAssembly has other instructions")
    clang, ld = tools(tool)
    sizes = Glue(about)
    first = f"#define JS_GIVES {max(8, *(sizes.size(f['gives']) for f in about['functions'] if f['gives']), 8)}\n"
    how, linked = ways(ld, flags or tool.SHIPPED, g.looked(), "--import-memory")
    with tempfile.TemporaryDirectory() as d:
        wasm = Path(d, path.stem + ".wasm")
        if not isinstance(text, str):
            if not build_units(tool, text, first, {}, how, tool.objects(path), d, wasm, lambda said: dislikes(tool, said), other=clang, placed=(), linked=linked):
                return build_wasm(tool, path, folder, flags, True)
        else:
            one_file(tool, [clang, *how, *linked], first + text, wasm, tool.objects(path))
            tool.promised(g, text, wasm)
        code = wasm.read_bytes()
    folder.mkdir(parents=True, exist_ok=True)
    Path(folder, path.stem + ".mjs").write_text(module(seen(tool, g, about), code, (HERE / "js_wasm.mjs").read_text(), path.name))
    typed(folder / path.stem, outward(g, types(g, path.name, about, True)))
    return 0


def ways(ld, flags, looked, *more):
    """What the compiler and the linker have to know. If somebody looks for a function in there, it has to keep its name, and be there although nobody calls it."""
    return [*FLAGS, "-I", str(HERE / "wasm"), "-I", str(HERE), *flags], [f"-fuse-ld={ld}", *(f"-Wl,{x}" for x in (*LINKED, *(["--strip-debug", "--no-gc-sections"] if looked else ["--strip-all"]), *more))]


def one_file(tool, command, text, out, objects):
    with tempfile.TemporaryDirectory() as d:
        c = Path(d, out.stem + ".c")
        c.write_text(text)
        done = sp.run([*command, "-o", str(out), str(c), *map(str, objects)], capture_output=True, text=True)
    if done.returncode:
        dislikes(tool, done.stderr)


def compile_wasm(tool, text, out, flags, objects):
    """For targets.py: a module with a memory of its own, and no JavaScript."""
    clang, ld = tools(tool)
    how, linked = ways(ld, flags, "ALONE(" in text)
    one_file(tool, [clang, *how, *linked], text, out, objects)


def dislikes(tool, said):
    said = [x for x in said.splitlines() if "error" in x or "undefined" in x]
    raise tool.Mistakes("WebAssembly has no `fused`: it would round twice" if any("fma" in x for x in said) else "clang does not like this for WebAssembly:\n" + "\n".join(said)[:1500])
