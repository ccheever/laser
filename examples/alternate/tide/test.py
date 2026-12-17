"""Run from this directory with python3 -B test.py. No mutated binary is run."""
import subprocess
import tempfile
from pathlib import Path

from tide import Bundle, Image, Error
from machine import Terms


def refused(action, fragment=""):
    try:
        action()
    except Error as e:
        if fragment not in str(e):
            raise AssertionError(f"expected '{fragment}' in '{e}'") from e
        return
    raise AssertionError(f"expected refusal with '{fragment}'")


def sources(tmp):
    src = tmp/"reject.tide"
    for line,fragment in [
            ("a[0] = 2","permission"),
            ("x = mystery(a)","unknown operation"),
            ("x = missing","unresolved"),
            ("x = b","unresolved"),
            ("x = 1.5","literal"),
            ("x = splat(2)+3","scalar"),
            ("x = pair(a, 0)","64-bit"),
            ("while True: pass","While"),
            ("x = -1 / 2","unsupported binary"),
            ("for i in range(5): i=0","immutable"),
            ("for i in rows(0, a): x=1","width"),
            ("if len(a) < 2: return 3\n    else: return 5","unreachable")]:
        src.write_text("@entry(7)\ndef reject(a: read8):\n    "+line+"\n    return 0\n")
        refused(lambda: Bundle(src),fragment)
    src.write_text("@entry(0)\ndef reject(a: read8):\n    x = a[0]\n")
    refused(lambda: Bundle(src),"path with no return")
    src.write_text("@entry(0)\ndef reject(a: u64):\n"+"".join(f"    t{n}=a\n" for n in range(20))+"    return a\n")
    refused(lambda: Bundle(src),"out of x registers")


def locks(tmp):
    src = tmp/"trial.tide"
    src.write_bytes(Path("alternate.tide").read_bytes())
    text = Path("carry.lock").read_text()
    lock = tmp/"carry.lock"
    a,b = [line for line in text.splitlines() if "stq" in line][:2]
    for original,replacement,reason in [
            ("movi x8 0","movi x8 1","x8"),
            ("vbic v3 v0","vbic v4 v0","edits"),
            ("stq v3 x6 x9","stq v3 x4 x9","edits"),
            ("b.ne @reject","b.ne @3","exit"),
            ("cbnz x8 @1","cbnz x9 @1","exit"),
            ("vorr v1 v0 v0","vorr v1 v0 v0\n- - mov x12 x0","x12"),
            ("vorr v1 v0 v0","vorr v1 v0 v0\n- - cmp x1 x5","exit"),
            ("cbnz x8 @1","ret","exit"),
            (a+"\n"+b,b+"\n"+a,"edits"),
            ("ldq v3 x0 x9","ldq v3 x0 x1","edits"),
            ("ldq v3 x0 x9","ldq v3 x18 x9","unavailable"),
            ("dup v0 x8","syscall","unsupported"),
            ("@step","@stale","unknown"),
            ("0000 2a0103e1","0000 2a0103e2","word"),
            ("0000 2a0103e1","0004 2a0103e1","offset")]:
        assert original in text
        lock.write_text(text.replace(original,replacement,1))
        def action():
            thing = Bundle(src)
            thing.verify(thing.assemble())
        refused(action,reason)
    store,read = ("st8","x2","x1","x3"),("ld8","x4","x1","x3")
    refused(lambda: Terms().prove([read,store],[store,read]),"reads")
    print("source and schedule negative tests passed")


def flips(bundle,blob):
    count = 0
    image = Image(blob,True)
    for plan in bundle.plans:
        (_,_,addr,_,off),start = image.symbols[("_"+plan.func.name).encode()]
        for j in range(plan.size*8):
            i = off+start-addr+j//8
            changed = bytearray(blob)
            changed[i] ^= 1<<(j%8)
            refused(lambda: bundle.verify(bytes(changed),linked=True))
            count += 1
    print(f"rejected all {count} one-bit changes in linked function bodies")


def native(tmp):
    def write(name):
        bundle = Bundle(name+".tide")
        obj = bundle.assemble()
        bundle.verify(obj)
        (tmp/(name+".o")).write_bytes(obj)
        return bundle

    extra = write("extra")
    for name in ("suite","alternate"):
        public = write(name)
        exe = tmp/"run"
        subprocess.run(["clang","-Wall","-Wextra","-Werror","-O2","exercise.c",tmp/(name+".o"),
                        tmp/"extra.o","-o",exe],check=True)
        blob = exe.read_bytes()
        for bundle in (public,extra):
            bundle.verify(blob,linked=True)
        subprocess.run([exe],check=True)
        if name=="alternate":
            flips(public,blob)
            stale = tmp/"stale.tide"
            stale.write_bytes(Path("alternate.tide").read_bytes()+b"\n")
            (tmp/"carry.lock").write_bytes(Path("carry.lock").read_bytes())
            refused(lambda: Bundle(stale).verify(blob,linked=True),"stale")
            print("rejected stale evidence, unchanged instructions")


if __name__=="__main__":
    with tempfile.TemporaryDirectory() as directory:
        tmp = Path(directory)
        sources(tmp)
        locks(tmp)
        native(tmp)
