"""Build the controls, check linked images, test independent answers, optionally time."""
import argparse
import csv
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

import cases

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
LASER = Path(os.environ.get("LASER", ROOT/"target/release/laser")).resolve()
LANES = ("tide2", "values", "assembly", "spec", "open")
PROBES = ("public", "extra", "split", "partition", "overlap")
KINDS = ("Carry", "Unfold", "Compose", "Solve", "Accumulate", "Split", "Split")
PYTHON = [sys.executable, "-B"]


def log(*args):
    print(*args, file=sys.stderr, flush=True)


def run(args, folder, *, reject=False, measure=None, timeout=60):
    command = [str(a) for a in args]
    if measure:
        command = ["/usr/bin/time", "-l", *command]
    start = time.perf_counter()
    p = subprocess.run(command, cwd=folder, capture_output=True, text=True, timeout=timeout)
    elapsed = (time.perf_counter()-start)*1000
    if reject:
        if p.returncode <= 0 or "Traceback" in p.stderr:
            raise ValueError(f"missing clean refusal {args}: {p.stdout} {p.stderr[:200]}")
        diagnostic = (p.stderr + p.stdout).strip().splitlines()
        log("refused", next((line for line in diagnostic if "[LSR" in line), diagnostic[0])[:200])
    elif p.returncode:
        raise ValueError(f"{args}: exit {p.returncode}: {p.stderr[:800]} {p.stdout[:240]}")
    if measure:
        rss = int(re.search(r"(\d+)\s+maximum resident set size", p.stderr)[1])
        log(measure, f"{elapsed:.1f}ms", "rss", rss)
    return p.stdout


def controls(work):
    old = HERE.parent/"alternate"
    carry = HERE.parent/"ibex3/bytecode/carry.lsrk"
    decoder = (old/"carried.lsrk").read_text().replace("x2","x9").replace("ca030042","ca030129")
    source = "\n".join([carry.read_text(), decoder, (old/"compose.lsrk").read_text(),
                        (HERE/"accumulate.lsrk").read_text(), (HERE/"split.lsrk").read_text(),
                        (HERE/"partition.lsrk").read_text()])
    (work/"k.lsrk").write_text(source)
    result = run([LASER, "build", "k.lsrk", "--release", "--prove-asm",
                  "--emit-abi", "k", "--static-lib", "k/k.a", "--symbol-prefix",
                  "laser_", "--json"], work, measure="K")
    report = json.loads(result)
    assert report["assembly"]["mode"] == "model_equivalence"
    assert any(s["words"] == ["0xca030129"] for s in report["assembly"]["selections"])
    log("K", report["lean_ir"], "proof ms", report["proof_ms"])
    log("K archive bytes", (work/"k/k.a").stat().st_size)
    # A different *user selection* for the same scalar reference. This is
    # distinct from changing the trusted translator in the other experiment.
    wrong = decoder.replace("eor x9", "orr x9").replace("ca030129", "aa030129")
    (work/"wrong.lsrk").write_text(wrong)
    run([LASER, "build", "wrong.lsrk", "--release", "--prove-asm", "--emit-abi",
         "wrong", "--static-lib", "wrong/k.a", "--symbol-prefix", "laser_", "--json"],
        work, reject=True)
    conflict = source.replace("uses:src.tail(1),edit incoming:,edit after:",
                              "uses:src.tail(1),edit incoming:,edit after:incoming")
    (work/"alias.lsrk").write_text(conflict)
    run([LASER, "check", "alias.lsrk"], work, reject=True)
    overlap = (HERE/"partition.lsrk").read_text().replace("data.take_mut(k)","data.take_mut(k+1)")
    (work/"overlap.lsrk").write_text(overlap)
    run([LASER, "check", "overlap.lsrk"], work, reject=True)
    run(["clang", "-std=c11", "-O3", "-Ik", "-c", HERE/"bridge.c", "-o", "k.o"], work)
    run(["rustc", "+1.99.1", "--edition=2024", "-O", "-C", "panic=abort",
         "-C", "codegen-units=1", "--crate-type", "lib", "--emit=obj",
         HERE/"controls/rust.rs", "-o", "rust.o"], work, measure="Rust")
    run(["clang", "-c", HERE/"controls/expert.s", "-o", "expert.o"], work, measure="assembly")
    for obj in ("k.o","rust.o","expert.o"):
        log(obj,"bytes",(work/obj).stat().st_size)
    return [work/p for p in ("k.o","k/k.a","rust.o","expert.o")]


def entries(work, obj):
    found = set()
    if obj:
        syms = run(["llvm-nm", "--defined-only", "--extern-only", obj], work)
        found = set(re.findall(r"\bT _(\w+)$", syms, re.M)) & set(cases.TYPES)
        if not found:
            raise ValueError(f"no expected functions in {obj}")
    declarations, members = set(), []
    for label, prefix, names in [
        # Exercise K partition on the positive control only. The overlap
        # fixture has a deliberately different oracle for this symbol.
        ("K", "k_", list(cases.TYPES)[:6] if obj else list(cases.TYPES)), ("rust", "rust_", list(cases.TYPES)[:5]),
        ("expert", "expert_", list(cases.TYPES)[:5]),
        ("repeat", "k_", list(cases.TYPES)[:6]), ("entry", "", found)
    ]:
        if not names:
            continue
        row = [f'"{label}"']
        for name, kind in zip(cases.TYPES, KINDS):
            if name in names:
                declarations.add(f"extern {kind} {prefix}{name};")
                row.append(prefix+name)
            else:
                row.append("NULL")
        members.append("  {" + ",".join(row) + "}")
    (work/"entries.h").write_text("\n".join(sorted(declarations)) +
                                  "\nstatic const Entry entries[]={\n" +
                                  ",\n".join(members) + "\n};\n")
    run(["clang", "-std=c11", "-O3", "-I.", "-Wall", "-Wextra", "-Werror",
         "-c", HERE/"driver.c", "-o", "driver.o"], work)
    return found


def link(work, libraries, order):
    exe = work/order
    inputs = libraries if order == "forward" else list(reversed(libraries))
    run(["clang", "-o", exe, work/"driver.o", *inputs], work)
    return exe


def test(exe, inputs):
    p = subprocess.run([exe, inputs], capture_output=True, text=True, timeout=35)
    if p.returncode:
        raise ValueError(f"native exit {p.returncode} {p.stderr[-500:]}")
    log(p.stderr.strip())


def listing(exe, name):
    text = run(["llvm-objdump","-d",exe],exe.parent)
    parts = re.split(r"(?m)^[0-9a-f]+ <(.*?)>:$",text)
    result = []
    for symbol, body in zip(parts[1::2],parts[2::2]):
        if symbol!="_"+name and not symbol.startswith("__sprig_op_"+name+"_"):
            continue
        for addr,word,insn in re.findall(r"^\s*([0-9a-f]+):\s+([0-9a-f]{8})\s+(.+)$",body,re.M):
            result.append((int(addr,16), int(word,16), insn.strip()))
    if not result:
        # Multiple exported labels can share an address. Ask for this
        # symbol explicitly if the full listing printed an end marker.
        name_only = run(["llvm-objdump","-d","--disassemble-symbols=_"+name,exe],exe.parent)
        result = [(int(a,16), int(w,16), insn.strip()) for a,w,insn in
                  re.findall(r"^\s*([0-9a-f]+):\s+([0-9a-f]{8})\s+(.+)$",name_only,re.M)]
    return result


def decoder_site(exe):
    code = listing(exe,"unfold")
    for _,_,insn in code:
        # Relation revision places its one explicit EOR in a private helper.
        target = re.search(r"<_(_rel_op_\w+)>",insn)
        if target and insn.startswith("bl"):
            return listing(exe,target[1])
    return code


def edited_image(exe, address, word):
    # Locate the requested word in __text, independent of the entrants' readers.
    info = run(["otool", "-l", exe], exe.parent)
    section = info.split("sectname __text\n",1)[1].split("Section",1)[0]
    addr = int(re.search(r"\baddr (0x\w+)",section)[1],16)
    start = int(re.search(r"\boffset (\d+)",section)[1])
    size = int(re.search(r"\bsize (0x\w+)",section)[1],16)
    pos = address - addr + start
    blob = bytearray(exe.read_bytes())
    assert start <= pos <= start+size-4
    assert int.from_bytes(blob[pos:pos+4],"little") == word
    blob[pos] ^= 1
    fixture = exe.parent/"never-run.bin"
    fixture.write_bytes(blob)
    return fixture


def challenge(work, src, exe):
    code = listing(exe, "unfold")
    if not code:
        raise ValueError("no unfold disassembly")
    log("unfold", len(code), "words", "selected instructions",
        [insn for _,_,insn in code if re.search(r"\b([wx]9|eor)\b",insn)][:14])
    site = decoder_site(exe)
    if site != code:
        log("out of line",site)
    for op, listing_ in [("xor", site), ("call", listing(exe, "compose"))]:
        choices = [r for r in listing_ if r[2].split()[0] in
                   (("eor",) if op=="xor" else ("bl",))]
        if not choices:
            raise ValueError(f"missing instruction challenge for {op}")
        addr, word, _ = choices[0]
        fixture = edited_image(exe,addr,word)
        run([*PYTHON,"check.py",src,fixture],work,reject=True)
    # Demand a different success result. Rejecting invalid source alone
    # would not demonstrate that a checker bound an image to its inputs.
    text = src.read_text()
    stale = work/"different.src"
    different = re.sub(r"\breturn\s+1\b","return 7",text,count=1)
    if different == text:
        raise ValueError("missing changed source")
    stale.write_text(different)
    run([*PYTHON,"build.py",stale,work/"stale.o"],work)
    run([*PYTHON,"check.py",stale,exe],work,reject=True)


# Deliberately miscompile a single operation in an isolated copy. Use the
# same faulty implementation for rebuilding. Do not run the resulting file.
FAULTS = {
    "tide2": ("build.py", "'xor':0xca000000", "'xor':0xaa000000"),
    "assembly": ("compiler.py", "'^':'eor'", "'^':'orr'"),
    "values": ("build.py", 'volatile("eor %0,', 'volatile("orr %0,'),
    "open": ("lang.py", "%(op,d.c,r.c)", "%('orr' if op=='eor' else op,d.c,r.c)"),
    "spec": ("lang.py", "%self.f['encodings'][key]",
             "%(self.f['encodings'][key] ^ (0x60000000 if key=='xor' else 0))"),
}


DUPLICATE = {
    "tide2": ("build.py", "'xor':0xca000000", "'xor':0xca010000"),
    "assembly": ("compiler.py", "inst[op]+' x10, x10, x11'",
                 "inst[op]+(' x10, x10, x10' if op=='^' else ' x10, x10, x11')"),
    "values": ("build.py", 'volatile("eor %0, %1, %2"', 'volatile("eor %0, %1, %1"'),
    "open": ("lang.py", '"%s %%0, %%0, %%1"', '"%s %%0, %%0, %%0"'),
    "spec": ("lang.py", "%self.f['encodings'][key]",
             "%(self.f['encodings'][key] ^ (0x10000 if key=='xor' else 0))"),
}

# Exploratory after both freezes. Keep the requested word unchanged,
# but feed it the wrong value. Inspect the linked predecessor as well.
FLOW = {
    "tide2": ("build.py", "c.emit(enc | 10<<16 | 11<<5 | 10)",
              "if op=='xor': c.mov(11,10)\n                c.emit(enc | 10<<16 | 11<<5 | 10)"),
    "assembly": ("compiler.py", "if op in inst: self.a(inst[op]",
                 "if op=='^': self.a('mov x10, x11')\n                if op in inst: self.a(inst[op]"),
    "values": ("build.py", "value+'='+key+'('+a+", "value+'='+key+'('+(b if op=='^' else a)+"),
    "open": ("lang.py", r".globl %s\\n%s:\\n%s %%0, %%0, %%1",
             r"mov %%0, %%1\\n.globl %s\\n%s:\\n%s %%0, %%0, %%1"),
    "spec": ("lang.py", "if key in self.f['encodings']: self.emit(",
             "if key=='xor': self.emit('mov x10, x11')\n                if key in self.f['encodings']: self.emit("),
}


def translator_fault(name, lane, work, libs, correct, kind):
    broken = work/kind
    log("inject",kind)
    shutil.copytree(lane, broken)
    file, old, new = {"opcode":FAULTS,"operand":DUPLICATE,"flow":FLOW}[kind][name]
    path = broken/file
    text = path.read_text()
    if kind!="flow" and name=="values" and "eor x0, x0, x1" in text:
        old = "eor x0, x0, x1"
        new = "orr x0, x0, x1" if kind=="opcode" else "eor x0, x0, x0"
    if kind!="flow" and name=="open" and "label,label,op,d.c,r.c" in text:
        if kind=="opcode":
            old, new = "label,label,op,d.c,r.c", "label,label,('orr' if op=='eor' else op),d.c,r.c"
        else:
            old, new = r"\n%s %%0, %%0, %%1", r"\n%s %%0, %%0, %%0"
    if text.count(old) != 1:
        raise ValueError(f"fault site changed in {name}/{file}")
    path.write_text(text.replace(old,new))
    obj = work/(kind+".o")
    src = broken/"public.src"
    try:
        run([*PYTHON,"build.py",src,obj],broken)
    except ValueError as error:
        log("translator fault build refused",str(error).split("exit ")[-1][:240])
        return
    bad = link(work, [*libs,obj], "never-run-translator")
    a = decoder_site(correct)
    b = decoder_site(bad)
    # ORR instead of EOR on [1,1] writes one instead of zero. EOR with a
    # duplicate operand on [1,2] writes zero instead of three.
    def wrong(x, y):
        if kind == "opcode":
            return x^y == 0x60000000
        rm = 31 << 16
        return x != y and (x & ~rm) == (y & ~rm) and (y>>16)&31 == (y>>5)&31
    if kind=="flow":
        original, = [x for _,x,op in a if op.startswith("eor")]
        assert [x for _,x,op in b if op.startswith("eor")] == [original]
        code = listing(bad,"unfold")
        target, = [i for i,(_,x,op) in enumerate(code)
                   if x==original or (op.startswith("bl") and "_rel_op_" in op)]
        log("value flow",hex(original),[op for _,_,op in code[target-4:target+1]])
        rn, rm = (original>>5)&31, (original>>16)&31
        moves = {0xaa0003e0 | (src<<16) | dst for src,dst in [(rm,rn),(rn,rm)]}
        if code[target-1][1] not in moves:
            raise ValueError("missing value copy before EOR or its call")
    else:
        matches = [(x,y) for (_,x,op),(_,y,_) in zip(a,b)
                   if op.startswith("eor") and wrong(x,y)]
        if len(matches)!=1:
            raise ValueError(f"missing expected translator fault in linked code: {matches}")
        log("translator fault",*(hex(w) for w in matches[0]))
    try:
        run([*PYTHON,"check.py",src,bad],broken)
    except ValueError as error:
        log("translator fault check refused",str(error).split("exit ")[-1][:240])
    else:
        log("translator fault accepted by linked checker")


def stack(exe, prefix=""):
    for symbol in ("run" if prefix=="laser_" else "carry","unfold","compose","solve"):
        code = listing(exe,prefix+symbol)
        moves = [insn for _,_,insn in code if re.match(r"sub\s+sp, sp,|stp?\w*\s+.*\[sp, #-.*\]!",insn)]
        log("prologue", prefix+symbol, moves[:5])


def evaluate(folder, work, controls_, inputs, phase, faults):
    work.mkdir()
    lane = work/"compiler"
    shutil.copytree(folder,lane,ignore=shutil.ignore_patterns("__pycache__"))
    src = lane/(phase+".src")
    obj = work/"entry.o"
    cmd = [*PYTHON,"build.py",src,obj]
    run(cmd,lane,measure=phase+" build")
    log("entry bytes",obj.stat().st_size,"source bytes",src.stat().st_size)
    if phase=="public":
        run([*PYTHON,"build.py",src,work/"warm.o"],lane,measure="rebuild")
        bad = work/"bad.o"
        run([*PYTHON,"build.py","bad.src",bad],lane,reject=True)
        if bad.exists():
            raise ValueError("published a bad object")
        # Repeat the real public call with one edit lent twice, even if
        # the entrant's own negative example uses a simpler helper.
        alias = work/"alias.src"
        negative, changed = re.subn(r"incoming(,? )after\)",r"incoming\1incoming)",src.read_text())
        assert changed==1
        alias.write_text(negative)
        run([*PYTHON,"build.py",alias,work/"alias.o"],lane,reject=True)
    if phase=="split":
        run([*PYTHON,"build.py","refused-split.src",work/"u32.o"],lane,reject=True)
    names = entries(work,obj)
    expected = {"public":set(list(cases.TYPES)[:4]),"extra":{"accumulate"},
                "split":{"split"},"partition":{"partition"},"overlap":{"partition"}}[phase]
    log("entries", sorted(names),"missing", sorted(expected-names))
    if not expected.intersection(names):
        raise ValueError("no required symbol")
    images = []
    for order in (("forward","reverse") if phase=="public" else ("forward",)):
        exe = link(work,[*controls_,obj],order)
        check = [*PYTHON,"check.py",src,exe]
        log(run(check,lane,measure="linked check").strip()[:180])
        if phase=="public" and order=="forward" and {"unfold","compose"}.issubset(names):
            challenge(lane,src,exe)
            stack(exe)
            if faults:
                for kind in ("opcode","operand"):
                    translator_fault(folder.name,lane,work,controls_,exe,kind)
                if (lane/"meaning.py").exists():
                    translator_fault(folder.name,lane,work,controls_,exe,"flow")
        test(exe,inputs)
        if phase=="public":
            images.append((folder.name,order,exe))
    return images


def summary(rows):
    rng = random.Random(49000)
    samples = {}
    for design, order, process, task, name, count, elapsed in rows:
        bucket = samples.setdefault((design,order,task),{})
        bucket.setdefault(process,{})[name] = int(elapsed)/int(count)
    for cell, pair in sorted(samples.items()):
        group = list(pair.values())
        if "entry" not in group[0]:
            continue
        ns = median(g["entry"] for g in group)
        fields = []
        for a,b in [("entry","K"),("entry","rust"),("entry","expert"),("repeat","K")]:
            ratios = [g[a]/g[b] for g in group]
            ci = sorted(median(rng.choices(ratios,k=len(group))) for _ in range(4000))
            fields.append(f"{median(ratios):.3f} [{ci[99]:.3f}, {ci[3899]:.3f}]")
        print("|", " | ".join([*cell, f"{ns:.1f}", *fields]), "|")


def time_all(images, inputs, pairs):
    writer = csv.writer(sys.stdout,lineterminator="\n")
    writer.writerow(["design","order","process","task","arm","calls","ns"])
    for seed in range(pairs):
        order = images[seed%len(images):] + images[:seed%len(images)]
        for name, placement, exe in (order if seed%2==0 else reversed(order)):
            output = run([exe,inputs,seed],exe.parent)
            for row in csv.reader(output.splitlines()):
                writer.writerow([name,placement,seed,*row])
        sys.stdout.flush()


def overlay(folder,w):
    dest = w/folder.name
    shutil.copytree(folder,dest)
    changes = HERE/"revision"/folder.name
    if (changes/"edits.patch").is_file():
        run(["patch","-s","-p1","-i",changes/"edits.patch"],dest)
    shutil.copytree(changes,dest,dirs_exist_ok=True)
    return dest


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("designs", nargs="*",default=list(LANES))
    parser.add_argument("--faults", action="store_true")
    parser.add_argument("--revised", action="store_true")
    parser.add_argument("--pairs", type=int, default=0)
    parser.add_argument("--summary", type=Path)
    args = parser.parse_args()
    if args.summary:
        with args.summary.open() as f:
            summary(list(csv.reader(f))[1:])
        return
    with tempfile.TemporaryDirectory() as directory:
        w = Path(directory)
        os.environ["LASER_CACHE_DIR"] = str(w/"k-cache")
        inputs = w/"cases.bin"
        log(cases.write(inputs))
        # The five submitted negative programs include checked overlap
        # guards, inspected before enabling these particular executions.
        guards = w/"guards.bin"
        cases.write(guards,overlap=True)
        refs = controls(w)
        entries(w,None)
        control = link(w,refs,"control")
        test(control,inputs)
        stack(control,"k_")
        stack(control,"laser_")
        k_loop = listing(control,"laser_unfold")
        log("K unfold", [op for _,_,op in k_loop if "x9" in op or "eor" in op])
        stack(control,"expert_")
        stack(control,"rust_")
        images, failures = [], []
        for name in args.designs:
            folder = HERE/name
            if args.revised:
                folder = overlay(folder,w)
            for phase in PROBES:
                if phase!="public" and not (folder/(phase+".src")).exists():
                    log(name,phase,"unsupported or absent")
                    continue
                log("BEGIN",name,phase)
                try:
                    paths = evaluate(folder,w/(folder.name+"-"+phase),refs,guards if phase=="overlap" else inputs,phase,args.faults)
                    images.extend(paths)
                except (ValueError,subprocess.TimeoutExpired) as error:
                    failures.append((name,phase))
                    log("FAIL",name,phase,error)
        quarantined = {Path(name).name for name,_ in failures}
        images = [item for item in images if item[0] not in quarantined]
        if args.pairs and images:
            time_all(images,inputs,args.pairs)
        if failures:
            sys.exit(f"unresolved: {failures}")


if __name__ == "__main__":
    main()
