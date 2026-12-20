"""Run P's unchanged submit with a K supplier and replay its packet law."""
from pathlib import Path
import argparse
import hashlib
import os
import re
import struct
import subprocess as sp
import sys
import time
import shutil
import tempfile
import ctypes as ct
import random
import statistics
import csv

HERE = Path(__file__).resolve().parent
P_REV = "f70f744f5ac97aabab28d84039debb39e8242b23"


def need(ok, why):
    if not ok:
        raise ValueError(why)


def build(p, k):
    sys.path.insert(0, str(p / "p/packet"))
    import trial as t
    need(Path(t.__file__).resolve() == p / "p/packet/trial.py", "wrong P generator")
    abi_probe(t)
    t.interfaces()
    t.reject_sources()
    t.install(t.SOURCES, t.HERE / "scalar.arm", "packet", "p.dylib")
    for src in [t.SOURCES, t.ALT, t.HOT]:
        client = t.clipped(src, "bridge_", "submit", {"tally": "provider"})
        if src == t.SOURCES:
            pinned = client
        need(client == pinned, "supplier changed P client")
    Path("bridge.c").write_text((HERE / "adapter.c").read_text() + pinned)
    t.cmd(*t.CC, "-I", k / "calls-out", "-dynamiclib", "bridge.c",
          k / "calls.a", "-o", "bridge.dylib")
    t.cmd("rustc", "+1.99.1", "--edition=2024", "--crate-type", "lib", "--emit=obj",
          "-Cpanic=abort", "-Ctarget-cpu=native", "-Copt-level=3", "-Ccodegen-units=1",
          HERE.parent / "tally/matched.rs", "-o", "matched.o")
    t.cmd(*t.CC, "-I", k / "calls-out", "-Dlaser_tally=matched", "-dynamiclib",
          "bridge.c", "matched.o", "-o", "matched.dylib")
    t.cmd(*t.CC, "-dynamiclib", HERE / "clock.c", "-o", "clock.dylib")
    rust = t.cmd("git", "show", t.REV + ":o2/bench/packet_control.rs", cwd=p)
    Path("reference.rs").write_text(rust + (t.HERE / "hot.rs").read_text())
    t.cmd("rustc", "+1.99.1", "--edition=2024", "--crate-type", "cdylib", "-Cpanic=abort",
          "-Ctarget-cpu=native", "-Copt-level=3", "-Ccodegen-units=1", "reference.rs",
          "-o", "rust.dylib")

def abi_probe(t):
    # Independent native regression only. It tests no modified binary.
    saves, loads, set_up, tests = [], [], [], []
    for prefix, start, count, offset in (("x", 19, 12, 0), ("d", 8, 8, 96)):
        for i in range(start, start+count, 2):
            pair = f"{prefix}{i}, {prefix}{i+1}, [sp, #{offset+(i-start)*8}]"
            saves.append("stp " + pair)
            loads.append("ldp " + pair)
        for i in range(start, start+count):
            if prefix == "x" and i >= 29:
                continue
            value = f"movz x10, #{i+1}, lsl #48"
            set_up += [value, f"mov x{i}, x10" if prefix == "x" else f"fmov d{i}, x10"]
            tests += [value, f"cmp x{i}, x10" if prefix == "x" else f"fmov x11, d{i}"]
            if prefix == "d":
                tests.append("cmp x11, x10")
            tests.append("b.ne Lfail")
    # X29 is the frame pointer and uses the actual frame address.
    text = [".text", ".globl _preserved", "_preserved:", "sub sp, sp, #160", *saves,
            "add x29, sp, #80", "mov x9, x0", "mov w0, w1", "mov x1, x2", "mov w2, w3",
            "movk x0, #1234, lsl #48", "movk x2, #4321, lsl #48",
            *set_up, "blr x9", "add x10, sp, #80", "cmp x29, x10", "b.ne Lfail",
            *tests, "mov x0, #1", "b Ldone", "Lfail:", "mov x0, #0", "Ldone:",
            *loads, "add sp, sp, #160", "ret"]
    Path("abi.s").write_text("\n".join(text)+"\n")
    t.cmd("clang", "-arch", "arm64", "-dynamiclib", "abi.s", "-o", "abi.dylib")

def extract(path, names):
    from cuts import section
    data = Path(path).read_bytes()
    text = sp.check_output(["otool", "-l", path], text=True)
    start, size, filepos = section(text, "__text")
    nm = sp.check_output(["nm", "-n", path], text=True)
    res = {}
    for name, count in names:
        addr, = re.findall(r"^([0-9a-f]+) [Tt] _" + name + "$", nm, re.M)
        pc = int(addr, 16)
        need(start <= pc <= start + size - 4*count, name)
        words = struct.unpack_from(f"<{count}I", data, pc-start+filepos)
        res[name] = [pc, list(map(hex, words))]
    return res


def sites(target):
    return f"""
open Submit
set_option maxRecDepth 12000
set_option maxHeartbeats 2500000
theorem adapter : Submit.Sites a {target} := by
  constructor
  · exact ⟨by decide,rfl,rfl⟩
  · intros;simp only [Pause.Point.run,Walking.mark];rfl
  · intro f t l n zero
    have h : invoke a f 10 t l (n+7) =
        if (Route.low (t 0) == 0) != true then invoke a f 17 t l (n+6)
        else some (afterCall t l) := by
      simp only [invoke,Pause.Point.run,Walking.mark];rfl
    rw [h,ite_eq_right (by rw [zero];decide)]
#print axioms adapter
"""


def sources():
    from cross import proof
    image = extract("bridge.dylib", [("bridge_submit", 18), ("laser_tally", 41),
                                     ("laser_validate", 184), ("laser_update", 242)])
    adapter, words = image["bridge_submit"]
    peer = extract("p.dylib", [("add_counts", 11)])["add_counts"]
    info = {"laser_outlined": image["laser_tally"], "laser_validate": image["laser_validate"],
            "body": image["laser_update"], "update": image["laser_update"][0]}
    src = """import Submit
set_option maxRecDepth 11000
set_option maxHeartbeats 2400000
#print axioms O2.rollback
#print axioms Network.preserved
#print axioms Network.refused
#guard Paths.guards
#print axioms Grant.linked
#print axioms Grant.required
#print axioms Grant.restored
#print axioms Transfer.transfer
#print axioms Transfer.wrongStatus
#print axioms Transfer.collisions
#print axioms Submit.installed
#print axioms Submit.debit
#print axioms Submit.Example.ready
"""
    src += proof("Bridge", info, peer)
    src += f"""
namespace Delivery
open BuildBridge
def a : Rows.Image := ⟨{adapter},{[int(w, 16) for w in words]}⟩
{sites("images.caller.base")}
theorem installed {{r : Route.Regs}} {{o : Nat}} {{v : Transfer.View (Submit.args a r) o}}
    (fit : Submit.Ready a r v)
    (size : (Route.low (r 0)).toNat ≤ (Route.low (r 2)).toNat → (Route.low (r 0)).toNat ≤ 63)
    (l : Lap.Log) :
    ∃ fuel, ∀ n extra, ∃ trail, Transfer.Validation images (Submit.args a r) (Submit.saved r l) (n+fuel) trail ∧
      Submit.Observed a r v l trail
      (Submit.invoke a (Submit.lookup images (n+fuel)) 0 r l (extra+17)) :=
  Submit.installed adapter Client.bundle Client.steps Client.emission fit size l
#print axioms installed

theorem nine (l : Lap.Log) :
    ∃ fuel, ∀ n extra, ∃ trail, Transfer.Validation images (Submit.args a Submit.Example.caller)
      (Submit.saved Submit.Example.caller l) (n+fuel) trail ∧
      Submit.Observed a Submit.Example.caller (Submit.Example.view a) l trail
      (Submit.invoke a (Submit.lookup images (n+fuel)) 0 Submit.Example.caller l (extra+17)) :=
  installed (Submit.Example.ready a) (by intro;decide) l
#print axioms nine

theorem both {{r : Route.Regs}} {{o : Nat}} {{v : Transfer.View (Submit.args a r) o}}
    (fit : Submit.Ready a r v) (l : Lap.Log)
    (domain : Network.Supported (Submit.args a r) (Submit.saved r l).mem)
    (lanes : Lanes.Values) :
    let validate := Network.body images.validator lanes
    ∃ fuel, ∀ n extra, ∃ trail,
      Transfer.Validated images (Submit.args a r) (Submit.saved r l) (validate (n+fuel)) trail ∧
      Submit.Observed a r v l trail
        (Submit.invoke a (Submit.bindCall images (validate (n+fuel))) 0 r l (extra+17)) :=
  Submit.accept adapter fit (Client.Lifted.throughCaller fit.layout domain lanes)
#print axioms both

theorem small (lanes : Lanes.Values) (l : Lap.Log) :
    let validate := Network.body images.validator lanes
    let r := Submit.Example.request 63
    ∃ fuel, ∀ n extra, ∃ trail,
      Transfer.Validated images (Submit.args a r) (Submit.saved r l) (validate (n+fuel)) trail ∧
      Submit.Observed a r (Submit.Example.atSize (n:=63) a (by decide)) l trail
        (Submit.invoke a (Submit.bindCall images (validate (n+fuel))) 0 r l (extra+17)) :=
  both (Submit.Example.available (n:=63) a (by decide)) l
    (Network.below (by change 63 < 64;decide) _) lanes
#print axioms small
#guard Submit.mixedControls a images

theorem twoGroups (lanes : Lanes.Values) :
    let validate := Network.body images.validator lanes
    let r := Submit.Example.long
    let l := Submit.Example.sample
    ∃ fuel, ∀ n extra, ∃ trail,
      Transfer.Validated images (Submit.args a r) (Submit.saved r l) (validate (n+fuel)) trail ∧
      Submit.Observed a r (Submit.Example.large a) l trail
        (Submit.invoke a (Submit.bindCall images (validate (n+fuel))) 0 r l (extra+17)) :=
  both (Submit.Example.available (n:=257) a (by decide))
    Submit.Example.sample (Submit.Example.spread a) lanes
#print axioms twoGroups
#guard [0,1,127,129,256,257,261,600].all (Submit.wideRun a images)

#guard Submit.exampleRun a images == some (0,7)
#guard Submit.exampleRun (Returned.Test.replace a 7 0xaa0803e0) images != some (0,7)
#guard Submit.exampleRun (Returned.Test.replace a 13 0x2a0803e0) images == some (0,7)
#guard Submit.badKey a images == some (6,0xfffffffe)
#guard Submit.badKey (Returned.Test.replace a 13 0x2a0803e0) images == some (4,0xfffffffe)
#guard Submit.respects a images
#guard Submit.exampleRun (Returned.Test.replace a 2 0xaa0003f3) images == some (0,7)
#guard !(Submit.respects (Returned.Test.replace a 2 0xaa0003f3) images)
-- Reject a continuation that consumes absent flags or requires the abort stub.
#guard Submit.exampleRun (Returned.Test.replace a 10 0x540000e1) images == none
#guard (Submit.invoke a (fun _ => none) 10 (fun _ => 1) ⟨Framed.Example.ram,[]⟩ 7).isNone
end Delivery
"""
    return src + rust_proof() + arithmetic()


def rust_proof():
    # Check the same final client and implementation boundary at the
    # Rust link. Refusal of an opcode is not a native counterexample.
    peer = extract("matched.dylib", [("bridge_submit", 18), ("matched", 1)])
    pc, bridge = peer["bridge_submit"]
    entry, first = peer["matched"]
    need(first == ["0xf2407c30"], "revisit Rust coverage for the new first instruction")
    return f"""
namespace Rust
def a : Rows.Image := ⟨{pc},{[int(w, 16) for w in bridge]}⟩
def dest : Nat := {entry}
{sites("dest")}
theorem missing : policy.fetch dest {int(first[0],16)} = none := by decide +kernel
#print axioms missing
end Rust
"""


def arithmetic():
    # Assemble every supported shift and vary the register choices.
    asm, expected = [".text", ".globl _shifts", "_shifts:"], []
    asm.append("ands x16, x1, #0xffffffff")
    for k in range(64):
        d, a = (k*3) % 31, (k*5+1) % 31
        asm.append(f"lsr x{d}, x{a}, #{k}")
        expected.append(f".high {d} {a} {k}")
    for k in range(5):
        for b in range(31):
            d, a = (b*3+k) % 31, (b+1) % 31
            asm.append(f"add x{d}, x{a}, w{b}, uxtw #{k}")
            expected.append(f".addUXTW {d} {a} {b} {k}")
    Path("shifts.s").write_text("\n".join(asm)+"\n")
    sp.run(["clang", "-arch", "arm64", "-c", "shifts.s", "-o", "shifts.o"], check=True)
    words = extract("shifts.o", [("shifts", 1+len(expected))])["shifts"][1]
    need(words.pop(0) == "0xf2407c30", "expected the Rust ANDS encoding")
    return "".join(f"example : Submit.parse {w} = some ({op}) := by decide +kernel\n"
                   for w,op in zip(words, expected))

def entries():
    for name, lib, sym in [
        ("P+K", "bridge", "bridge_submit"), ("P", "p", "o2_submit"),
        ("P+Rust", "matched", "bridge_submit"),
        ("Rust", "rust", "packet_rust"), ("group4", "rust", "packet_checked"),
        ("ordered", "rust", "packet_expert"), ("hot", "rust", "packet_hot")
    ]:
        fn = getattr(ct.CDLL(str(Path(lib + ".dylib").resolve())), sym)
        word, ptr = ct.c_uint32, ct.POINTER(ct.c_uint32)
        native = lib == "rust"
        fn.argtypes = [ptr, word, word] if native else [word, ptr, word]
        fn.restype = ct.c_uint64
        yield name, fn, native


def cases():
    import itertools
    rng = random.Random(60257)
    for n in range(6):
        for data in itertools.product([0, 1, 2, 0xffffffff], repeat=n):
            for cut in range(n+2):
                yield list(data), cut
    for k in [0, 1, 7, 8, 9, 31, 62, 63, 64, 65, 127, 128, 129, 257, 1024, 4096]:
        for bins in [1, 3, 5, 17, 251]:
            keys = [rng.randrange(bins) for _ in range(k)]
            out = [0xffffffff-rng.randrange(4) for _ in range(bins)]
            data = keys+out
            yield data, k
            yield data, 0xffffffff
            if k:
                for i in sorted({0, k//2, k-1}):
                    bad = data.copy()
                    bad[i] = bins
                    yield bad, k


def oracle(data, k):
    if k > len(data):
        return 1, data
    result = data.copy()
    for i, key in enumerate(data[:k]):
        if key >= len(data)-k:
            return i+2, data
        result[k+key] = (1+result[k+key]) & 0xffffffff
    return 0, result


def covered(data, k, status):
    # Network.Supported and Paths.separated. This classifies inputs,
    # independently of whether the compiled call got the right answer.
    if status or k < 64:
        return True
    keys = data[:k]
    return max(keys) - min(keys) >= 4


def compare():
    variants = list(entries())
    abi = ct.CDLL(str(Path("abi.dylib").resolve())).preserved
    abi.argtypes = [ct.c_void_p,ct.c_uint32,ct.POINTER(ct.c_uint32),ct.c_uint32]
    abi.restype = ct.c_uint64
    supported = 0
    for total, (data, k) in enumerate(cases(), 1):
        status, want = oracle(data, k)
        supported += covered(data, k, status)
        pad = [0xabbacafe] * (1 + total % 4)
        end = [0xedeceedf, 0x9900ff11]
        expected = pad + want + end
        for name, fn, native in variants:
            buf = (ct.c_uint32 * len(expected))(*(pad + data + end))
            p = ct.cast(ct.byref(buf, len(pad)*4), ct.POINTER(ct.c_uint32))
            if not native:
                need(abi(fn, k, p, len(data)) == 1 and list(buf) == expected, ("abi", name, total))
                buf[:] = pad + data + end
            got = fn(p, len(data), k) if native else fn(k, p, len(data))
            need(got == status and list(buf) == expected, (name, total, k, got, status))
    print(f"{total} cases x {len(variants)} entries, {supported} meet the mixed caller domain")

def measure(repeats, path):
    u, q = ct.c_uint32, ct.c_uint64
    clock = ct.CDLL(str(Path("clock.dylib").resolve()))
    for run in [clock.client, clock.reference]:
        run.argtypes = [ct.c_void_p, ct.POINTER(u), ct.POINTER(u), u, u, u, ct.POINTER(q)]
        run.restype = q
    rng = random.Random(60258)
    variants = list(entries())
    variants += [("repeat", variants[2][1], False)]
    with path.open("x") as out:
        csvout = csv.writer(out, lineterminator="\n")
        csvout.writerow(["shape", "round", "name", "ns", "calls", "total"])
        for shape, cut, bins in [("nine",9,5), ("max",63,17), ("grouped",65,17),
                                 ("mixed",1024,257), ("one",4096,1), ("late",4096,251)]:
            data = [rng.randrange(bins) for _ in range(cut)] + [0xffffffff] * bins
            if shape == "late":
                data[cut-1] = bins
            n = len(data)
            src, dst = (u*n)(*data), (u*n)()
            status, expected = oracle(data, cut)
            print(shape, "mixed caller domain", covered(data, cut, status))
            loops = max(200, 1600000//n)
            check = ((status + sum(expected))*loops) % (1 << 64)
            values = {}
            for index in range(repeats+1):
                rng.shuffle(variants)
                for name, fn, native in variants:
                    run = clock.reference if native else clock.client
                    observed = q()
                    ns = run(fn, src, dst, n, cut, loops, ct.byref(observed))
                    need(observed.value == check and list(dst) == expected, (shape, name))
                    if index:
                        csvout.writerow([shape, index, name, ns, loops, observed.value])
                        values.setdefault(name, []).append(ns)
            for name, ns in values.items():
                ratio = [k/b for k,b in zip(values["P+K"], ns)]
                print(shape, name, round(statistics.median(ns)/loops, 2),
                      round(statistics.median(ratio), 3))

def prove(p, ultra):
    from cuts import audit, audit_probe
    t = p / "p/packet"
    rev = "0d48858c3c92169ee37b38c37bc6d2b3133b0da4"
    base = b"".join(sp.check_output(["git", "show", rev + ":o2/lean/" + name + ".lean"],
                                    cwd=p) for name in ("Core", "Rules"))
    Path("Primitive.lean").write_bytes(base)
    shutil.copy(t / "Client.lean", "Client.lean")

    def lean(*args):
        proc = sp.run(["lean", "-j2", "-M1400", "-DwarningAsError=true", *args],
                      env=dict(os.environ, LEAN_PATH=str(Path.cwd())), text=True,
                      stdout=sp.PIPE, stderr=sp.STDOUT)
        if proc.returncode:
            print(proc.stdout[-2600:])
            proc.check_returncode()
        return proc.stdout

    def compile_lean(name):
        path = Path(name + ".olean")
        if path.exists():
            return
        source = next(d / (name + ".lean") for d in
                      [Path.cwd(), HERE, HERE.parent / "tally", HERE.parent]
                      if (d / (name + ".lean")).is_file())
        for line in source.read_text().splitlines():
            if line.startswith("import "):
                compile_lean(line.split()[1])
        record = lean("-R", source.parent, "-o", path, source)
        if name == "Client":
            audit(record, 1)

    start = time.perf_counter()
    compile_lean("Submit")
    tmp = Path("Delivery.lean")
    audit_probe(lean, tmp)
    query = sources()
    need((query.count("#print axioms "), query.count("#guard ")) == (70, 46), "check inventory")
    tmp.write_text(query)
    ready = time.perf_counter()
    output = ("-o", "Delivery.olean") if ultra else ()
    audit(lean(*output, tmp), 70)
    print(f"modules {ready-start:.3f}s, linked checks {time.perf_counter()-ready:.3f}s",
          "70 axiom audits and 46 guards")

    if ultra:
        # Read only the published ISA at a fixed revision. Generated Delivery
        # supplies the very same image as the already audited P theorem.
        started = time.perf_counter()
        path = "ultra/ibex/wire/observe/loop/Isa.lean"
        commit = "ae6124943888394a1a94c450483e6fc707277e0f"
        isa = sp.check_output(["git", "show", commit + ":" + path], cwd=ultra)
        Path("Isa.lean").write_bytes(isa)
        # Isa imports toolchain Std. Lean resolves this dependency itself.
        lean("-o", "Isa.olean", "Isa.lean")
        compile_lean("Exchange")
        test = HERE / "UltraTrial.lean"
        need(test.read_text().count("#guard ") == 8, "Ultra control inventory")
        audit(lean("-R", HERE, test), 3)
        print(f"Ultra transfer {time.perf_counter()-started:.3f}s, 3 axiom audits and 8 guards")


def identity(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main(p, k, timing, ultra=None):
    need(identity(k / "calls.a") ==
         "6d8c68359e51236c6a1026a15a8124100923df4e43834b0d95e91d6882347a94",
         "expected frozen K archive")
    need(__debug__, "assertions required")
    need(sp.check_output(["git", "rev-parse", "HEAD"], cwd=p, text=True).strip() == P_REV,
         "use the isolated P revision")
    sp.run(["git", "diff", "--quiet", "HEAD", "--", "p"], check=True, cwd=p)
    need(not sp.check_output(["git", "ls-files", "--others", "--", "p/packet"], cwd=p),
         "untracked P packet inputs")
    sys.path.insert(0, str(HERE.parent / "tally"))
    import cross  # load the frozen K proof generator before P adds its siblings
    need(Path(cross.__file__).resolve().parent == HERE.parent / 'tally', 'unexpected proof generator')
    start = time.perf_counter()
    build(p, k)
    print(f"build and P interface tests {time.perf_counter()-start:.3f}s")
    images = {f: identity(f) for f in Path.cwd().glob("*.dylib")}
    for path, digest in sorted(images.items()):
        print(path.name, path.stat().st_size, digest)
    prove(p, ultra)
    need(all(identity(f) == h for f,h in images.items()), "library changed during proof")
    compare()
    if timing:
        measure(21, timing)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("p", type=Path, metavar="PINNED_P_CHECKOUT")
    parser.add_argument("k", type=Path, metavar="K_TALLY_BUILD")
    parser.add_argument("csv", type=Path, nargs="?", metavar="FRESH_TIMINGS.csv")
    parser.add_argument("--ultra", type=Path, help="O Ultra repository for optional linked replay")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as work:
        p, k = args.p.resolve(), args.k.resolve()
        csv_path = args.csv.resolve() if args.csv else None
        ultra = args.ultra.resolve() if args.ultra else None
        os.chdir(work)
        main(p, k, csv_path, ultra)
