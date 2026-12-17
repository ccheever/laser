"""LLP 0049. Independent answers and a paired Darwin Arm64 replay. No compiler edits."""
import argparse
import csv
import hashlib
import json
import os
from pathlib import Path
import random
import re
import shutil
from statistics import median
import subprocess
import sys
import tempfile
import time

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
LASER = Path(os.environ.get("LASER", ROOT / "target/release/laser")).resolve()
CARRY = HERE.parent / "ibex3/bytecode/carry.lsrk"
sys.path.insert(0, str(HERE.parent / "direct"))
from prove import linked_words, require, require_body

# Pin the complete K symbol from the reference run, independently of the
# compiler's six selected words. This part is compiler-version sensitive.
PIN = ["0x" + x for x in """
d2800008 7200043f 540004a1 6b01007f 54000461 6b0100bf 54000421 6b0100ff
540003e1 71001028 54000423 d37d7d08 91004109 8b0900cb 8b09008c 8b08004a
8b080009 6f00e401 5280008d 52800028 6f00e400 710011bf 54000343 ad400d22
ad401544 4e621c02 4e631c23 4ea41c40 4ea51c61 51001021 ad3f8d62 d100816b
ad3f8580 d100818c 110011ad d100814a d1008129 71000c3f 54fffde8 52800000
f94003e9 f9000128 d65f03c0 52800028 52800000 f94003e9 f9000128 d65f03c0
52800020 d65f03c0
""".split()]


def measured(work, command, label, size):
    start = time.monotonic()
    p = subprocess.run(["/usr/bin/time", "-l", *command], cwd=work,
                       capture_output=True, text=True)
    ms = (time.monotonic() - start) * 1000
    if p.returncode:
        raise ValueError(f"{label}: {p.stdout}\n{p.stderr}")
    rss = int(re.search(r"(\d+)\s+maximum resident set size", p.stderr)[1])
    print(f"{label}: {ms:.1f} ms, max RSS {rss}, retained {size()}", file=sys.stderr)
    return p.stdout


def refused(work, command, reason):
    p = subprocess.run(command, cwd=work, capture_output=True, text=True)
    require(p.returncode and reason in p.stdout + p.stderr,
            f"expected rejection {reason}: {p.stdout}\n{p.stderr}")
    print(f"refused: {reason}", file=sys.stderr)


def source(name):
    base = CARRY.read_text().split("const NONE:")[0]
    decode = "carried" if name == "authored" else "unfold"
    if name == "compact":
        base = (HERE / "compact.lsrk").read_text()
    return base + "".join((HERE / (f + ".lsrk")).read_text()
                          for f in ("window", decode, "compose"))


def reference(work, costs):
    for name in ("ordinary", "authored", "compact"):
        folder = work / name
        src = work / "core.lsrk"
        full = source(name)
        text = full.removesuffix((HERE/"compose.lsrk").read_text()) if costs and name != "compact" else full
        src.write_text(text)
        mode = "--prove-asm" if name == "authored" else "--portable-blocks"
        args = [LASER, "build", src, "--release", "--symbol-prefix", name + "_",
                "--emit-abi", folder, "--static-lib", folder / "lib.a", "--json", mode]

        def size():
            return sum(f.stat().st_size for f in folder.rglob("*") if f.is_file())

        if name == "compact":
            args.pop()
        report = json.loads(measured(work, args, name, size))
        if name == "compact":
            continue
        print(name, report["lean_ir"], "checks", report["checks_emitted"],
              "proof ms", report["proof_ms"], "archive", (folder/"lib.a").stat().st_size,
              file=sys.stderr)
        if name == "authored":
            step, combine = report["assembly"]["selections"]
            require(combine["words"] == ["0xca030042"], "K carry register")
            require(step["words"] == PIN[23:29] and
                    report["assembly"]["mode"] == "model_equivalence", "K proof")
        if costs:
            # The verified K path requires a fresh output directory on every build.
            folder.rename(work/(name+"-first"))
            measured(work, args, name + " warm", size)
            folder.rename(work/(name+"-warm"))
            # Change the result on mismatch. Do not run this version.
            edit = text.replace("needle): return 1\n  return 0", "needle): return 1\n  return 3")
            require(edit != text, "window edit")
            src.write_text(edit)
            measured(work, args, name + " edit", size)
            folder.rename(work/(name+"-edit"))
            # Only now add the non-leaf caller for the separate composition test.
            text = full
            src.write_text(text)
            report = json.loads(subprocess.check_output(args, cwd=work))
            if name == "authored":
                require(report["assembly"]["selections"][0]["words"] == PIN[23:29],
                        "K block changed in composed build")
        if name == "authored":
            bad = work / "bad.lsrk"
            for before, after, reason in [
                ("edit incoming:,edit after:", "edit incoming:,edit after:incoming", "LSR1003"),
                ("let ok=run(", "let ok=missing(", "LSR0102")
            ]:
                require(text.count(before) == 1, "mutation site")
                bad.write_text(text.replace(before, after))
                refused(work, [LASER, "check", bad], reason)
            bad.write_text(text.replace("v2.16b, v4.16b", "v2.16b, v5.16b"))
            refused(work, [LASER, "build", bad, "--release", "--prove-asm",
                           "--emit-abi", work/"bad", "--static-lib", work/"bad/lib.a"],
                    "Lean did not prove")
            require(not (work/"bad/lib.a").exists(), "bad archive")


def link(work, order, obj=None, transfer=False):
    libraries = [work / name / "lib.a" for name in ("ordinary", "authored", "compact")]
    exe = work / order
    args = ["rustc", "+1.99.1", "--edition=2024", "-O", "-C", "panic=abort",
            "-C", "codegen-units=1", "trial.rs", "-o", exe]
    if obj:
        libraries.append(obj)
        args.extend(["--cfg", "tide"])
    if transfer:
        args.extend(["--cfg", "transfer"])
    if order == "reverse":
        libraries.reverse()
    for path in libraries:
        args.extend(["-C", f"link-arg={path}"])
    subprocess.run(args, cwd=work, check=True)
    data = exe.read_bytes()
    print(order, require_body(data, "_authored_run", PIN), file=sys.stderr)
    labels = ["_ordinary_run", "_compact_run", "_neon_carry", "_rust_carry",
              "_ordinary_unfold", "_authored_unfold", "_authored_window"]
    if obj:
        labels.extend(["_carry", "_window"])
    if transfer:
        labels.append("_unfold")
    for label, (start, words) in linked_words(data, labels).items():
        print(label, hex(start), len(words), "words", file=sys.stderr)
        if label == "_authored_unfold":
            require(words.count("0xca030042") == 1, "K demanded x2 XOR")
        if label == "_unfold" and transfer == "carried":
            require(words[7] == "0xf8627802" and words[16:18] == ["0xca0200a2","0xf8247802"],
                    "Tide demanded seed, XOR and store")
    return exe


def mutations(data, symbol):
    """Static test images. Keep every byte outside the chosen symbol unchanged."""
    _, raw = linked_words(data, [symbol])[symbol]
    words = [int(x, 16) for x in raw]
    body = b"".join(x.to_bytes(4, "little") for x in words)
    require(data.count(body) == 1, "require unique function")
    start = data.index(body)
    # First vector BIC, its first source, the base of a vector read,
    # a conditional edge and two stores. K uses pairs, Tide singles.
    op = next(i for i, x in enumerate(words) if x & ~0x1f03ff == 0x4e601c00)
    load = next(i for i, x in enumerate(words) if
                x & ~0x1f03ff == 0x3ce06800 or x >> 22 == 0xad400000 >> 22)
    stores = [i for i, x in enumerate(words) if
              x & ~0x1f03ff == 0x3ca06800 or x >> 22 == 0xad000000 >> 22]
    cond = next(i for i, x in enumerate(words) if x >> 24 == 0x54)
    ret = words.index(0xd65f03c0)
    a, b = stores[:2]
    edits = {
        "source": {op: words[op] ^ 32},
        "base": {load: words[load] ^ 32},
        "condition": {cond: words[cond] ^ 1},
        "stores": {a: words[b], b: words[a]},
        "clobber": {op: 0x6f00e400 | (words[op] & 31)},
        "return": {ret: words[ret] ^ 32},
    }
    for name, changes in edits.items():
        changed = bytearray(data)
        for i, new in changes.items():
            pos = start + 4*i
            require(words[i] != new, "empty mutation")
            changed[pos:pos+4] = new.to_bytes(4, "little")
        yield name, bytes(changed)


def challenge(work, exe, check):
    data = exe.read_bytes()
    for name, changed in mutations(data, "_authored_run"):
        try:
            require_body(changed, "_authored_run", PIN)
        except ValueError as e:
            require(str(e).startswith("_authored_run+"), f"K {name}: {e}")
        else:
            raise ValueError(f"K accepted changed {name}")
    # Keep the code but demand the opposite order for the independent loads.
    different = PIN.copy()
    different[23], different[24] = different[24], different[23]
    try:
        require_body(data, "_authored_run", different)
    except ValueError as e:
        require(str(e).startswith("_authored_run+92:"), str(e))
    else:
        raise ValueError("K image met a changed word request")
    print("K external symbol pin refused 6 changes and changed request", file=sys.stderr)
    if check:
        fixture = work / "never-run.bin"
        for name, changed in mutations(data, "_carry"):
            fixture.write_bytes(changed)
            p = subprocess.run([*check, fixture], cwd=work, text=True, capture_output=True)
            why = (p.stdout + p.stderr).strip()
            require(p.returncode and "Traceback" not in why, f"Tide {name}: {why}")
            print(f"Tide {name}: {why[-160:]}", file=sys.stderr)


def summarize(rows):
    rng = random.Random(4900)
    for variant, order, task in sorted(set(r[:3] for r in rows)):
        samples = {}
        for v, o, t, run, name, reps, ns in rows:
            if (v, o, t) == (variant, order, task):
                samples.setdefault(run, {})[name] = int(ns) / int(reps)
        values = list(samples.values())
        print(variant, order, task,
              {k: round(median(s[k] for s in values), 2) for k in values[0]}, file=sys.stderr)
        for a, b in [("repeat", "rust"), ("tide", "ordinary"), ("tide", "authored"),
                     ("tide", "compact"), ("tide", "rust"), ("tide", "neon"),
                     ("authored", "neon")]:
            if a not in values[0] or b not in values[0]:
                continue
            ratios = [s[a]/s[b] for s in values]
            intervals = sorted(median(rng.choices(ratios, k=len(values))) for _ in range(5000))
            print(f"  {a}/{b} {median(ratios):.3f} [{intervals[124]:.3f},"
                  f" {intervals[4874]:.3f}]", file=sys.stderr)


def record(images, count):
    rows = []
    writer = csv.writer(sys.stdout, lineterminator="\n")
    writer.writerow(["variant", "order", "task", "process", "arm", "calls", "total_ns"])
    for run in range(count):
        for variant, order, exe in (images if run%2 == 0 else reversed(images)):
            text = subprocess.check_output([exe, str(run)], text=True)
            for task, name, reps, ns in csv.reader(text.splitlines()):
                row = variant, order, task, run, name, reps, ns
                rows.append(row)
                writer.writerow(row)
    summarize(rows)


def candidate(work, compiler, variant, transfer, costs):
    src = work / (variant + ".tide")
    text = (compiler / src.name).read_text()
    if transfer:
        text += "\n\n" + (HERE / (transfer + ".tide")).read_text()
    src.write_text(text)
    obj = work / (variant + ".o")
    cmd = [sys.executable, "-B", compiler/"tide.py"]
    build = [*cmd, "build", src, "-o", obj]
    def size():
        return obj.stat().st_size

    measured(work, build, variant, size)
    if costs:
        measured(work, build, variant + " warm", size)
        edit = text.replace("return 0", "return 3", 1)
        require(edit != text, "Tide window edit")
        src.write_text(edit)
        measured(work, build, variant + " edit", size)
        src.write_text(text)
        subprocess.run(build, cwd=work, check=True)
    return obj, [*cmd, "check", src]


def graph_test(work, compiler):
    # Load the existing tight fixed point fixtures, not the Ibex3 engine.
    sys.path.insert(0, str(CARRY.parent))
    from pass_trials import tight_cases
    lines = [row for row, _ in tight_cases()]
    folder = work / "graph"
    folder.mkdir()
    src = folder / "reference.lsrk"
    src.write_text(CARRY.read_text() + "\n" + (CARRY.parent / "pass_limit.lsrk").read_text())
    subprocess.run([LASER, "build", src, "--release", "--symbol-prefix", "ref_",
                    "--emit-abi", folder, "--static-lib", folder / "lib.a"],
                   stdout=sys.stderr, check=True)
    cmd = [sys.executable, "-B", compiler/"tide.py"]
    graph = HERE/"pass_limit.tide"
    obj = folder/"cap.o"
    subprocess.run([*cmd, "build", graph, "-o", obj], check=True)
    shutil.copy(HERE/"graph.rs", folder)
    exe = folder/"graph"
    subprocess.run(["rustc", "+1.99.1", "--edition=2024", "-O", "graph.rs",
                    "-C", "link-arg=lib.a", "-C", f"link-arg={obj}"], cwd=folder, check=True)
    subprocess.run([*cmd, "check", graph, exe], stdout=sys.stderr, check=True)
    subprocess.run([exe], text=True, input="\n".join(lines)+"\n", check=True)


def inventory(compiler):
    for path, expected in [
        (HERE/"brief.md", "464ec0191298809d320c10b692639d9ad894680419ef6cfb5b71b9b3a027c62e"),
        (HERE/"transfer.md", "b80e102ef635b43d15171a2fdcecfced7ec30ef1a8294794545f58598e312b37"),
        (HERE/"graph.md", "c6d1757f02a00bcc2b7f2a759adf967ecf6301e378a4758efb8bbfed05f843ac"),
    ]:
        require(hashlib.sha256(path.read_bytes()).hexdigest() == expected, f"changed task {path}")
    files = [compiler/name for name in ("source.py", "machine.py", "tide.py")]
    core = b"".join(path.read_bytes() for path in files)
    digest = hashlib.sha256(core).hexdigest()
    print("Tide SHA-256", digest, len(core.splitlines()), "lines", len(core), "bytes", file=sys.stderr)
    require(digest == "5eb7cca68d48d2eaa1cc21641ab70b9835fa79371dda1e64d66a6697dd7b2830",
            "compiler differs from the transfer freeze")

    def count(label, text):
        # Same lexical proxy in both languages. Include assembly inside
        # strings. Count offsets and exact encodings in locks separately.
        code = re.sub(r"(?m)^\s*(?://|#).*|\s+# source line.*", "", text)
        tokens = re.findall(r"\w+|==|!=|>=|<=|->|<<|>>|[^\s\w\x22]", code)
        print(label, len(tokens), "tokens", len(code.encode()), "bytes", file=sys.stderr)

    base = CARRY.read_text().split("const NONE:")[0]
    count("K carry", base)
    count("K carry without asm", re.sub(r"(?m)^  unsafe asm.*\n", "", base))
    for name in ("window", "unfold", "carried", "compact", "compose"):
        count("K " + name, (HERE/(name+".lsrk")).read_text())
    for path in [compiler/"suite.tide", compiler/"alternate.tide", compiler/"carry.lock",
                 HERE/"unfold.tide", HERE/"carried.tide", HERE/"carried.lock"]:
        if path.exists():
            count("Tide " + path.name, path.read_text())


def limits(work, compiler):
    folder = work/"refused"
    folder.mkdir()
    cases = HERE/"refused"
    cmd = [sys.executable, "-B", compiler/"tide.py", "build"]
    target = folder/"unused.o"

    def reject(name, text, reason):
        path = folder/(name+".tide")
        path.write_text(text)
        refused(folder, [*cmd, path, "-o", target], reason)
        require(not target.exists(), "published rejected source")

    for name in ("solve", "scoped", "unrolled", "pass_limit", "slice"):
        reason = {"pass_limit": "expected [start,] stop", "slice": "unsupported expression Slice"}
        reject(name, (cases/(name+".tide")).read_text(), reason.get(name, "out of x registers"))

    carry = (compiler/"suite.tide").read_text()
    caller = (cases/"caller.tide").read_text()
    shutil.copy(HERE/"carried.lock", folder)
    for kind in ("unfold", "carried"):
        decode = (HERE/(kind+".tide")).read_text()
        body = carry + "\n" + decode + "\n" + caller
        reject("compose", body, "unknown operation carry")
        reject("alias", body.replace(", incoming, after)", ", incoming, incoming)"),
               "unknown operation carry")
    plain = (HERE/"unfold.tide").read_text()
    forward = "\n@entry(2)\ndef forward(incoming: edit64):\n    return unfold(incoming)\n"
    reject("forward", plain + forward, "unknown operation unfold")
    for other in ("incoming", "after"):
        simple = "\n@entry(2)\ndef forward(src: read64, incoming: edit64, after: edit64):\n"
        reject("direct", carry + simple + f"    return carry(src, src, incoming, {other})\n",
               "unknown operation carry")
    shutil.copy(cases/"x9.lock", folder/"carried.lock")
    reject("x9", (HERE/"carried.tide").read_text(), "different x2 at block boundary")

    # K can request a different register inside the XOR. Observe the
    # surrounding load and store separately in this specific object.
    text = (HERE/"carried.lsrk").read_text().replace("x2", "x9").replace("ca030042", "ca030129")
    (folder/"nine.lsrk").write_text(text)
    report = json.loads(subprocess.check_output(
        [LASER, "build", "nine.lsrk", "--release", "--prove-asm", "--emit-abi", "nine",
         "--static-lib", "nine/lib.a", "--json"], cwd=folder))
    require(report["assembly"]["selections"][0]["words"] == ["0xca030129"], "K x9")
    obj = subprocess.check_output(["llvm-objdump", "-d", folder/"nine/lib.a"], text=True)
    require(all(word in obj for word in ("f8408409", "ca030129", "f8008409")), "K x9 object")
    print("K x9 seed, XOR, store observed in object", file=sys.stderr)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--costs", action="store_true")
    parser.add_argument("--pairs", type=int, default=0)
    parser.add_argument("--summary", type=Path)
    parser.add_argument("--public", action="store_true")
    args = parser.parse_args()
    if args.summary:
        with args.summary.open() as f:
            summarize([tuple(row) for row in list(csv.reader(f))[1:]])
        return
    compiler = HERE/"tide"
    inventory(compiler)
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        shutil.copy(HERE/"trial.rs", work)
        os.environ["LASER_CACHE_DIR"] = str(work/"cache")
        reference(work, args.costs)
        for lock in [*compiler.glob("*.lock"), *HERE.glob("*.lock")]:
            shutil.copy(lock, work)
        images = []
        for variant, transfer in [("suite", "unfold"), ("alternate", "carried")]:
            if args.public:
                transfer = None
            obj, check = candidate(work, compiler, variant, transfer, args.costs)
            for order in ("forward", "reverse"):
                exe = link(work, order, obj, transfer)
                print(measured(work, [*check, exe], variant + " linked", lambda: exe.stat().st_size),
                      file=sys.stderr, end="")
                if order == "forward":
                    challenge(work, exe, check)
                    stale = work / "stale.tide"
                    stale.write_text(check[-1].read_text().replace("return 0", "return 3", 1))
                    refused(work, [*check[:-1], stale, exe], "stale")
                subprocess.run([exe], check=True)
                images.append((variant, order, exe.rename(work/(variant + order))))
        if not args.public:
            graph_test(work, compiler)
            limits(work, compiler)
        if args.pairs:
            record(images, args.pairs)


if __name__ == "__main__":
    main()
