"""Replay the typed slice and paired-load trial on a local Ibex3 3b2d0647 tree."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

from live import HERE, LASER, encoding, engine, observe, require, retain, summary

PAIR = '"ldp q0, q1, [x9]"'
TWO = '"ldr q0, [x9]" "ldr q1, [x9, #16]"'
OLD = """  if data.len>=4:
    var i:u32=0
    let limit=data.len-4
    while i<=limit:
      invariant i<=data.len
      sum=sum+%count(data:data.tail(i))
      i=i+%4
"""
FLAGS = ["rustc", "+1.99.1", "--edition=2024", "-O", "-C", "panic=abort", "-C", "codegen-units=1"]


def build(w):
    text = (HERE/"words.lsrk").read_text()
    single = text.replace(PAIR, TWO)
    old = single[:single.index("  var i:u32")] + OLD + single[single.index("  return sum"):]
    require(old != single != text, "check controls")
    untied = (text.replace("output x9 ", "output x13 ").replace("ldp x9, x12", "ldp x13, x12")
              .replace("orr x9, x9,", "orr x13, x13,"))
    byte = text.replace("Slice[u64]", "Slice[u8]").replace(">=4:", ">=32:").replace("+%4", "+%32")
    for i in range(4):
        byte = byte.replace(f"data[{i}]", f"data.read_u64_le({8*i})")
    variants = dict(paired=text, single=single, original=old, untied=untied, byte=byte,
                    portable=text, compare=text, exact=text)
    checked = {}
    for name, body in variants.items():
        flag = dict(portable="--portable-blocks", compare="--check-asm", exact="--asm").get(name, "--prove-asm")
        if name in ("compare", "exact"):
            body = body.replace("  certify no_alloc\n", "")
        src = w/"words.lsrk"
        src.write_text(body)
        d = w/name
        lib = f"lib{name}.a"
        result = json.loads(subprocess.check_output([LASER, "build", src, "--release", flag,
                            "--symbol-prefix", name+"_", "--emit-abi", d, "--static-lib", d/lib, "--json"]))
        if name in ("paired", "single", "original", "untied", "portable", "byte"):
            facts = tuple(result[k+"_blake3"] for k in ("ir", "mask", "witness"))
            if name == "paired":
                first = facts
            elif name not in ("original", "byte"):
                require(first == facts, "same portable implementation")
            require(result["lean_ir"] == dict(approved=8, total=16), "portable checks")
            if name == "portable":
                require(result["checks_emitted"] == 8 and not result["assembly"]["selections"], "portable mode")
            else:
                require(result["checks_emitted"] == 0 and result["checks_elided"] == 4 and
                        result["prefix_guards"] == 2 and result["displaced_prefix_sites"] == 8, "site accounting")
                checked[name] = {}
                if name == "paired":
                    mask = json.loads((d/"portable.json").read_text())["fn_masks"]
                    require([m["approved_sites"] for m in mask] == [[],[4],[5,6,7],[],[12],[13,14,15],[]]
                            and all(m["cutpoints_ok"] for m in mask), "caller mask")
                unit, limit = (1,32) if name == "byte" else (8,4)
                lines = [line for line in body.splitlines() if "unsafe asm" in line]
                for i, choice in enumerate(result["assembly"]["selections"]):
                    fn = ("count", "joined")[i]
                    words = encoding(lines[i])
                    require(choice["function"] == fn and choice["words"] == words
                            and choice["element_bytes"] == unit and choice["prefix_elements"] == limit
                            and choice["prefix_bytes"] == 32 and choice["guarded_sites"] == list(range(8*i,8*i+4)),
                            "instruction or unit mismatch")
                    q = json.loads(subprocess.check_output([LASER,"query","machine",src,fn,"--proof-input"]))
                    require(q["source_blake3"] == result["source_blake3"] and q["element_bytes"] == unit
                            and q["prefix_elements"] == limit and q["unchecked_no_alloc"] ==
                            ["count","length","total","joined","empty","empties","by_value"]
                            and q["proof_input"]["params"] == [f"Slice[u{unit*8}]"]
                            and [op[1] for op in q["proof_input"]["nodes"] if op[0] == "read"] == list(range(0,limit,8//unit))
                            and [op["expected_word"] for op in q["code"]] == words, "query mismatch")
                    checked[name][fn] = dict(function=fn, scope="block", code=[dict(expected_word=x) for x in words])
                require(len(checked[name]) == 2, "missing function")
            print(name, result["proof_ms"], "proof ms", result["elapsed_ms"], "wall ms",
                  sum(f.stat().st_size for f in d.iterdir()), "bytes", flush=True)
        (d/lib).rename(w/lib)
        (d/"words.rs").rename(w/(name+".rs"))
    return list(variants), checked


def emitters(root, w, libs, memory):
    # Modify only a disposable copy. The public accessor still returns by value.
    src = w/"ibex-aot/src"
    if not src.exists():
        shutil.copytree(root/"crates/ibex-aot/src", src)
        (w/"ibex-vm").symlink_to(root/"crates/ibex-vm", target_is_directory=True)
    emit = src/"emit.rs"
    vanilla = (root/"crates/ibex-aot/src/emit.rs").read_text()
    require(hashlib.sha256(vanilla.encode()).hexdigest() ==
            "0279518f4168235e4ec454a79e5dafb1223372193b871c256d11e7d81f79d369", "review emitter")
    changed, count = re.subn(r"\b(regs|entry_live|live_after)\.is_empty\(\)", r"k_empty(\1)", vanilla)
    require(count == 4, "review emitter sites")
    changed += """
#[allow(dead_code,unused_imports)]
#[path="../../paired.rs"] mod k;
#[cfg(feature="memory")]
pub static CALLS:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
#[inline(always)]
fn k_empty(s:RegSet)->bool {
    #[cfg(feature="memory")]
    CALLS.fetch_add(1,std::sync::atomic::Ordering::Relaxed);
    k::empty(&s.words()).unwrap()!=0
}
"""
    deps = libs["ibex_aot"].parent
    [libc] = deps.glob("liblibc-*.rlib")
    direct = changed.replace("k::empty(&s.words())", "let [a,b,c,d]=s.words(); k::by_value(a,b,c,d)")
    require(direct != changed, "scalar control")
    for name, body in (("control", vanilla), ("integrated", changed), ("scalar", direct)):
        emit.write_text(body)
        args = FLAGS + ["--crate-name", name, "--crate-type=rlib", "-L", f"dependency={deps}",
                        "--extern", "libc="+str(libc), "--extern", "ibex_bc="+str(libs["ibex_bc"])]
        if memory:
            args += ["--cfg", 'feature="memory"']
        subprocess.run(args + [src/"lib.rs"], cwd=w, check=True)
        libs[name] = w/f"lib{name}.rlib"


def inspect(exe, choices):
    data = exe.read_bytes()
    symbols = ["rust_total", "rust_empties", "neon_total", "portable_empties"]
    for name, packets in choices.items():
        for caller in ("length", "total", "empty", "empties"):
            key = "count" if caller in ("length", "total") else "joined"
            symbol = f"{name}_{caller}"
            report = observe(data, [packets[key]], "_"+symbol)
            match = report["word_matches"][0]
            print(symbol, match["offsets"], match["addresses"], report["sha256"])
            if caller in ("total", "empties"):
                symbols.append(symbol)
    for sym in symbols:
        code = subprocess.check_output(["llvm-objdump", "--disassemble-symbols=_"+sym, exe], text=True)
        ops = re.findall(r"^[0-9a-f]+:\s+[0-9a-f]{8}\s+(\w+)", code, re.M)
        require(ops, sym)
        print(sym, len(ops)*4, "bytes", " ".join(ops))


def run(args, w):
    root = args.ibex.resolve()
    libs = engine(root)
    apps = []
    for name in ("mini-react-runtime", "sloppy-react-dashboard"):
        output = w/(name+".ibc")
        subprocess.run([libs["ibex3c"], root/f"bench/apps/{name}.tsx", "-o", output], check=True)
        apps.append(output)
    variants, choices = build(w)
    for f in ("pairs.rs", "words.rs"):
        shutil.copy(HERE/f, w)
    rows = []
    for order in ("memory", "normal", "reverse"):
        print(order, flush=True)
        if order != "reverse":
            emitters(root, w, libs, order == "memory")
        cmd = FLAGS + ["-C", "lto=fat", "-L", f"dependency={libs['ibex_aot'].parent}", "-L", "."]
        if order == "memory":
            cmd += ["--cfg", 'feature="memory"']
        crates = ["ibex_bc", "ibex_aot", "integrated", "control", "scalar"]
        for k in (crates[::-1] if order == "reverse" else crates):
            cmd += ["--extern", f"{k}={libs[k]}"]
        for n in (variants[::-1] if order == "reverse" else variants):
            cmd += ["-l", "static=" + n]
        exe = w/"trial"
        subprocess.run(cmd + ["words.rs", "-o", exe], cwd=w, check=True)
        inspect(exe, choices)
        subprocess.run([exe, "check", *apps], check=True)
        if order == "memory":
            lines = subprocess.check_output([exe, "memory", *apps], text=True).splitlines()
            scans = [s for s in lines if "emit_" not in s]
            require(len(scans) == 84 and all(s.endswith(" 0 0") for s in scans), "scan allocations")
            print("no Rust allocations observed", len(scans))
            for s in lines:
                if "emit_" in s:
                    print(s)
        elif args.csv:
            for i in range(9):
                for line in subprocess.check_output([exe, str(i), *apps], text=True).splitlines():
                    tag, *parts = line.split()
                    require(tag == "ns", line)
                    rows.append([order, *parts])
    if rows:
        require(len(rows) == (42+12)*2*9*12, "missing time pairs")
        summary(rows)
        retain(args.csv, rows)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("ibex", type=Path)
    parser.add_argument("--csv", type=Path)
    with tempfile.TemporaryDirectory() as wd:
        run(parser.parse_args(), Path(wd))
