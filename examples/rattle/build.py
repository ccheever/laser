"""Build private trials in a fresh directory. No changes to the compiler or to Ibex3."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import textwrap

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
BC = HERE.parent / "ibex3/bytecode"
LASER = ROOT / "target/release/laser"
CARRY = (BC / "carry.lsrk").read_text()
DECODE = (BC / "decode.lsrk").read_text()
sys.path.insert(0, str(BC))


def run(*cmd, **kw):
    subprocess.run(cmd, check=True, **kw)


def once(src, old, new):
    if src.count(old) != 1:
        raise ValueError(old)
    return src.replace(old, new)


def build(w, name, source, module="carry", flags=("--lean",), prefix=True):
    src = w / name
    src.mkdir()
    out = src / "out"
    (src / f"{module}.lsrk").write_text(source)
    cmd = [LASER, "build", module + ".lsrk", "--release", *flags]
    if prefix:
        cmd.extend(["--symbol-prefix", name + "_"])
    cmd.extend(["--emit-abi", "out", "--static-lib", "out/lib.a", "--json"])
    with (src / "build.json").open("w") as log:
        run(*cmd, cwd=src, stdout=log, env=dict(os.environ, LASER_CACHE_DIR=str(src/"cache")))
    j = json.loads((src / "build.json").read_text())
    print(name, "emitted", j.get("checks_emitted"), "elided", j.get("checks_elided"),
          "prefix", j.get("prefix_guards"), flush=True)
    shutil.copy(out / f"{module}.rs", w / f"{name}.rs")
    shutil.copy(out / "lib.a", w / f"lib{name}.a")
    return out


def digest(data):
    return hashlib.sha256(data).hexdigest()


# @ref LLP 0050.001.001#two-implications — diagnostic only. Both calls use
# the same j and the original, equal-length roots. Require the reviewed C
# byte for byte, including both gates, the decrements and the helper body.
def without_prefix_checks(code):
    if digest(code.encode()) != "aa3868fe4bb0f64c8cce75d895a4f1b58536cef74f63a9b55ddd0a17eeb65522":
        raise ValueError("unreviewed lowering")
    for arg in (4, 5):
        code = once(code, f"    if (l_{arg}.len < 4u) return LASER_TRAP_BOUNDS;\n", "")
    return code


def diagnostic(w, out):
    code = (out / "carry.c").read_text()
    for bad in [code.replace("l_1.len) !=", "l_0.len) !=", 1),
                code.replace("l_1.ptr +", "l_1.ptr + 1 +", 1),
                code.replace("l_9) - (4u)", "l_9) - (3u)", 1)]:
        try:
            without_prefix_checks(bad)
        except ValueError:
            continue
        raise ValueError("unreviewed edit")
    c = without_prefix_checks(code)
    (w/"guard.c").write_text(c)
    (w/"guard.rs").write_text((w/"exact.rs").read_text().replace("laser_run", "guard_run")
                                .replace("laser_solve", "guard_solve"))
    run("clang", "-O3", "-I", out, "-Dlaser_run=guard_run", "-Dlaser_solve=guard_solve",
        "-c", "guard.c", "-o", "guard.o", cwd=w)
    run("ar", "rcs", "libguard.a", "guard.o", cwd=w)


def segment():
    part = CARRY.split("const NONE")[0]
    part = once(part, "run(defs,uses:", "segment(seed:Slice[u64], defs,uses:")
    part = once(part, "if (n&3)", "if seed.len!=4 or (n&3)")
    for j, x in enumerate("pqrs"):
        part = once(part, f"var {x}:u64=0", f"var {x}:u64=seed[{j}]")
    return part


def bounded():
    # Classify one extra start, including at capacity zero. Never advance
    # past the first full or malformed start, even if later bytes are bad.
    head, tail = DECODE.split("pub fn decode_pcs(")
    tail = once(tail, "  for i in 0..<code.len:\n    if pc==code.len: break",
                "  while pc<code.len:\n    invariant pc<=code.len\n    invariant count<=pcs.len")
    return head + "pub fn decode_pcs(" + tail


def skip_high():
    part = CARRY.split("const NONE")[0]
    a = part.index("    let row=step")
    b = part.index("  return 1")
    fast = "    if i==n-4:\n"
    for j, x in enumerate("pqrs"):
        fast += f"      {x}=uses[i+{j}]\n      after[i+{j}]=0\n      incoming[i+{j}]={x}\n"
    return part[:a] + fast + "    else:\n" + textwrap.indent(part[a:b], "  ") + part[b:]


def split_pass(source):
    # Unroll only the first iteration. The same initializer and transfer
    # run on both paths. Keep the dynamic pass limit and count.
    head, body = source.split("  while passes<limit:\n")
    loop, end = body.rsplit("  return 0", 1)
    first = once(loop, "let first=passes==0", "let first=true")
    later = once(loop, "let first=passes==0", "let first=false")
    return (head + "  if passes<limit:\n" + first + "  while passes<limit:\n" +
            later + "  return 0" + end)


def propagation(source):
    # @ref LLP 0050.001.002#skipping-a-row-can-invalidate-the-next-carry
    # Keep every changed after. Only incoming differences reach a predecessor.
    lanes = [f"((v{i}^old[{i}])&(uses[i+{i}]^ALL))" for i in range(4)]
    source = once(source, "          old[0]=v0", "          dirty=first or (" +
                  "|".join(lanes) + ")!=0\n          old[0]=v0")
    a = source.index("          let current=incoming")
    b = source.index("    if changed==0")
    return source[:a] + "          if dirty:\n" + textwrap.indent(source[a:b],"  ") + source[b:]


def combined(source):
    # On an adjacent edge step computes both values, with the same
    # checked prefix as carry.lsrk. All joins reload from incoming.
    a = source.index("        if adjacent:")
    b = source.index("          if a!=NONE:", a)
    c = source.index("        v0=v0&(defs", b)
    d = source.index("        let old=", c)
    block = """        if adjacent:
          let row=step(p:,q:,r:,s:,kill:defs.tail(i),usebits:uses.tail(i))
          v0=row.a
          v1=row.b
          v2=row.c
          v3=row.d
          p=row.w
          q=row.x
          r=row.y
          s=row.z
        else:
"""
    body = source[:a]+block+source[b:c]+textwrap.indent(source[c:d],"  ")+source[d:]
    a = body.index("          p=v0|uses")
    b = body.index("          if first: delta=",a)
    body = body[:a]+"          if not adjacent:\n"+textwrap.indent(body[a:b],"  ")+body[b:]
    return CARRY.split("@export_abi")[0]+body


def candidate(w,mode):
    source = (HERE/"scheduled.lsrk").read_text()
    if mode in ("combined","reduce"):
        source = once(source, """  for i in 0..<n:
    if (incoming[i]|after[i])!=0: return ALL""", """  var occupied:u64=0
  for i in 0..<n:
    occupied=occupied|incoming[i]|after[i]
  if occupied!=0: return ALL""")
    if mode=="followup":
        build(w,"unrolled",split_pass(source))
        build(w,"delta",propagation(source))
        build(w,"delta_forced",propagation(source),flags=["--force-all-checks"])
    if mode=="split":
        source = split_pass(source)
    if mode=="combined":
        build(w,"scheduled",combined(source),flags=["--prove-asm"])
        # Force checks on the portable computation of the same helper.
        portable = "".join(line for line in combined(source).splitlines(True)
                           if not line.startswith("  unsafe asm "))
        build(w,"forced",portable,flags=["--force-all-checks"])
    else:
        build(w,"scheduled",source)
        build(w,"forced",source,flags=["--force-all-checks"])


def variants(w, mode):
    exact = build(w, "exact", CARRY, flags=["--prove-asm"], prefix=False)
    diagnostic(w, exact)
    build(w, "portable", CARRY, flags=["--portable-blocks"])
    candidate(w,mode)
    build(w, "cut", segment(), flags=["--portable-blocks"])
    build(w, "skip", skip_high(), flags=["--prove-asm"])
    build(w, "original", DECODE, "decode")
    build(w, "bounded", bounded(), "decode")
    build(w, "full", bounded(), "decode", ["--force-all-checks"])
    for name, old, new in [
        ("swap", "kill:defs.tail(i),usebits:uses.tail(i)", "kill:uses.tail(i),usebits:defs.tail(i)"),
        ("omit", " or uses.len!=n", ""),
        ("store", "afterRow[0]=row.a", "afterRow[0]=row.w"),
    ]:
        build(w, name, once(CARRY.split("const NONE")[0], old, new), flags=["--portable-blocks"])
    owner = build(w, "turns", (HERE.parent/"scroll_owner.lsrk").read_text(), "scroll_owner",
                  ["--owner", "Store", "--lean"], prefix=False)
    shutil.copy(HERE.parent/"host_turns/lib.rs", w/"host.rs")
    shutil.copy(HERE.parent/"host_turns/tests.rs", w/"tests.rs")
    with (w/"tests.rs").open("a") as f:
        f.write((HERE/"interrupt.rs").read_text())
    run("rustc", "+1.99.1", "--edition=2024", "-O", "--test", "host.rs", "-L", ".",
        "-l", "static=turns", "-o", "host", cwd=w,
        env=dict(os.environ, LASER_OWNER_RS=str(owner/"scroll_owner.rs")))
    run(w/"host", cwd=w)


if __name__ == "__main__":
    if not __debug__:
        sys.exit("Run with assertions enabled")
    work = Path(sys.argv[1]).resolve()
    work.mkdir()
    mode = sys.argv[2].removeprefix("--") if len(sys.argv)==3 else "base"
    if mode not in ("base","split","followup","reduce","combined") or len(sys.argv)>3:
        sys.exit("expected build.py WORK [--split|--followup|--reduce|--combined]")
    variants(work,mode)
