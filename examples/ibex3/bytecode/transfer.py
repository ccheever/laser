"""Rebuild Ibex3 3b2d0647 with alternative liveness transfers in a temporary directory."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

from live import HERE, LASER, encoding, engine, observe, require, retain, summary
from words import FLAGS

SCALAR = '"ldp x0, x1, [x8]" "ldp x12, x13, [x9]" "bic x0, x0, x12" "bic x1, x1, x13" "ldp x12, x13, [x10]" "orr x0, x0, x12" "orr x1, x1, x13" "ldp x4, x5, [x11]" "orr x4, x4, x0" "orr x5, x5, x1" "ldp x2, x3, [x8, #16]" "ldp x12, x13, [x9, #16]" "bic x2, x2, x12" "bic x3, x3, x13" "ldp x12, x13, [x10, #16]" "orr x2, x2, x12" "orr x3, x3, x13" "ldp x6, x7, [x11, #16]" "orr x6, x6, x2" "orr x7, x7, x3"'
RUST = """            let after = exc_out.union(normal_out.difference(defs[i]));
            let lin = uses[i].union(after);"""
NORMAL = """            let mut normal_out = RegSet::EMPTY;
            for s in succs[i].into_iter().flatten() {
                normal_out.union_with(live_in[s]);
            }"""
BORROW = """            let temp;
            let normal_out = match succs[i] {
                [Some(a), Some(b)] => { temp = live_in[a].union(live_in[b]); &temp }
                [Some(a), None] | [None, Some(a)] => &live_in[a],
                [None, None] => &RegSet::EMPTY,
            };"""
CRATES = ("control", "kvec", "kint", "kplain", "khalf", "borrowed", "rustborrow", "rustsimd",
          "kaligned", "kcombo")
KERNELS = dict(kvec="vector", kint="integer", kplain="portable", khalf="half", borrowed="vector",
               kaligned="aligned", kcombo="integer")


def build(w):
    vector = (HERE/"transfer.lsrk").read_text()
    integer = re.sub(r'"ldp .*', SCALAR, vector)
    half = (vector.replace("size 64", "size 32").replace(", uses: Slice[u64]", "")
            .replace("x11 outputs", "outputs").replace("l3 x7 ", "").replace("l1 x5 ", "").replace("l2 x6 l0 x4 ", ""))
    half = re.sub(r'^  (l\d:|let u\d=).*\n| "ldp q6, q7, .*?\]"| "orr v[67][^"]+"| "umov x[4-7][^"]+"', "", half, flags=re.M)
    half = half[:half.index(",l0:")] + ")\n"
    aligned = vector.replace("inputs x8 x9 x10 x11","inputs x0 x2 x4 x6")
    for i in range(4):
        aligned = aligned.replace(f"[x{8+i}]", f"[x{2*i}]")
    variants = dict(vector=vector, aligned=aligned, integer=integer, portable=vector, half=half, compare=vector)
    packets = {}
    for name, text in variants.items():
        flag = dict(portable="--portable-blocks", compare="--check-asm").get(name, "--prove-asm")
        src = w/"transfer.lsrk"
        if name == "compare":
            text = text.replace("  certify no_alloc\n", "")
        src.write_text(text)
        d = w/name
        lib = f"lib{name}.a"
        result = json.loads(subprocess.check_output([LASER, "build", src, "--release", flag,
                            "--symbol-prefix", name+"_", "--emit-abi", d, "--static-lib", d/lib, "--json"]))
        if flag == "--prove-asm":
            n = 3 if name == "half" else 4
            query = json.loads(subprocess.check_output([LASER, "query", "machine", src, "transfer", "--proof-input"]))
            ops = encoding(next(s for s in text.splitlines() if "unsafe asm" in s))
            [sel] = result["assembly"]["selections"]
            views = [dict(parameter=i, register="x"+str(2*i if name == "aligned" else 8+i), element_bytes=8, prefix_elements=4,
                          prefix_bytes=32) for i in range(n)]
            require(sel["words"] == ops == [c["expected_word"] for c in query["code"]], "words")
            require(query["views"] == views and sel["output_registers"] == list(range(4 if n == 3 else 8)),
                    "view metadata")
            require(result["prefix_guards"] == n and result["displaced_prefix_sites"] == 4*n
                    and result["checks_emitted"] == 0 and result["lean_ir"]["total"] == n*4, "guard counts")
            require(sel["views"] == [dict(v, guarded_sites=list(range(4*i,4*i+4))) for i,v in enumerate(views)],
                    "guard sites")
            packets[name] = query
        if name in ("vector", "integer", "portable", "aligned"):
            identity = tuple(result[k+"_blake3"] for k in ("ir","mask","witness"))
            if name == "vector":
                first = identity
            require(identity == first, "portable body changed")
        print(name, result.get("proof_ms"), result.get("elapsed_ms"), sum(f.stat().st_size for f in d.iterdir()),
              (d/lib).stat().st_size, flush=True)
        (d/lib).rename(w/lib)
        (d/"transfer.rs").rename(w/(name+".rs"))
    return variants, packets


def variants(root, w, libs):
    src = w/"ibex-aot/src"
    shutil.copytree(root/"crates/ibex-aot/src", src)
    (w/"ibex-vm").symlink_to(root/"crates/ibex-vm", target_is_directory=True)
    path = src/"analyze.rs"
    vanilla = path.read_text()
    require(hashlib.sha256(vanilla.encode()).hexdigest() ==
            "2e7d2b5ec8bf17b2fa10ca927d1e8c85dc5f0eb2e1c99fe9df9c0678fdb7c2d4", "review analyzer")
    require(vanilla.count(NORMAL) == vanilla.count(RUST) == 1, "update sites")
    deps = libs["ibex_aot"].parent
    [libc] = deps.glob("liblibc-*.rlib")
    for name in CRATES:
        body = vanilla
        if name in ("borrowed", "rustborrow", "kcombo", "kaligned"):
            body = body.replace(NORMAL, BORROW)
        if name in KERNELS:
            mod = KERNELS[name]
            args = "&normal_out.0,&defs[i].0,&exc_out.0"
            live = "uses[i].union(after)"
            if mod != "half":
                args += ",&uses[i].0"
                live = "RegSet([r.l0,r.l1,r.l2,r.l3])"
            call = f"""            let r=selected::transfer({args}).unwrap();
            let after=RegSet([r.a0,r.a1,r.a2,r.a3]);
            let lin={live};"""
            body = body.replace(RUST,call)
            body += f'\n#[allow(dead_code,unused_imports)] #[path="../../{mod}.rs"] mod selected;\n'
        if name == "rustsimd":
            body = body.replace(RUST, """            let [a,b] = vectors(&normal_out.0,&defs[i].0,&exc_out.0,&uses[i].0);
            let (after,lin)=(RegSet(a),RegSet(b));""")
            body += (HERE/"vectors.rs").read_text()
        # Untimed oracle and isolated timing access the engine's own types.
        body += """
pub fn isolated(f:&FuncAnalysis)->(Vec<RegSet>,Vec<RegSet>,BTreeMap<usize,usize>){
    compute_liveness(&f.insts,&f.handlers,f.meta.num_regs)
}
"""
        body += """
pub fn self_edge() {
    let row = Inst { pc: 0, len: 4, op: DecodedOp::JTrue { cond: 255, target: 0 } };
    let (before,after,_)=compute_liveness(&[row],&[],256);
    let mut want=RegSet::EMPTY;
    want.insert(255);
    assert_eq!((before,after),(vec![want],vec![want]));
}
"""
        # Reuse the engine's exception regression for every implementation.
        case=vanilla[vanilla.index("    fn liveness_preserves_dst"):].rsplit("\n}",1)[0]
        body += case.replace("    fn liveness_preserves_dst_when_live_in_exception_handler", "\npub fn exception_case")
        if name == "control":
            trace = vanilla[vanilla.index("fn compute_liveness("):vanilla.index("#[cfg(test)]",vanilla.index("fn compute_liveness("))]
            trace = trace.replace("fn compute_liveness(", "pub fn trace(f:&FuncAnalysis, rows:&mut Vec<[[u64;4];6]>) {"
                                  " capture(&f.insts,&f.handlers,f.meta.num_regs,rows); }\nfn capture(")
            trace = trace.replace("    num_regs: u16,", "    num_regs: u16,rows:&mut Vec<[[u64;4];6]>,")
            trace = trace.replace(RUST, RUST+"\n            rows.push([normal_out.0,defs[i].0,exc_out.0,uses[i].0,after.0,lin.0]);")
            body += "\n"+trace
        path.write_text(body)
        args = FLAGS + ["--crate-name", name, "--crate-type=rlib", "-C", "linker-plugin-lto",
                        "-L", f"dependency={deps}", "--extern", "libc="+str(libc),
                        "--extern", "ibex_bc="+str(libs["ibex_bc"])]
        subprocess.run(args + [src/"lib.rs"], cwd=w, check=True)
        libs[name] = w/f"lib{name}.rlib"
        print("built", name, flush=True)


def link(w, libs, names, order):
    for f in ("pairs.rs", "transfer.rs", "vectors.rs"):
        shutil.copy(HERE/f, w)
    cmd = FLAGS + ["-C", "lto=fat", "-L", f"dependency={libs['ibex_aot'].parent}", "-L", "."]
    if order == "memory":
        cmd += ["--cfg", 'feature="memory"']
    crates = ["ibex_bc", "ibex_aot", *CRATES]
    for k in (crates[::-1] if order == "reverse" else crates):
        cmd += ["--extern", f"{k}={libs[k]}"]
    for n in (list(names)[::-1] if order == "reverse" else names):
        cmd += ["-l", "static=" + n]
    exe = w/order
    subprocess.run(cmd + ["transfer.rs", "-o", exe], cwd=w, check=True)
    return exe


def inspect(exe, packets):
    data = exe.read_bytes()
    for name in (*packets, "portable", "rust"):
        symbol = "_"+name+"_transfer"
        if name in packets:
            report = observe(data, [packets[name]], symbol)
            print(symbol, report["word_matches"][0]["addresses"], report["sha256"])
        code = subprocess.check_output(["llvm-objdump", "--disassemble-symbols="+symbol, exe], text=True)
        ops = re.findall(r"^[0-9a-f]+:\s+[0-9a-f]{8}\s+(\w+)", code, re.M)
        require(ops, symbol)
        print(symbol, len(ops)*4, "bytes", " ".join(ops))


def trial(exe, apps, packets, timing):
    inspect(exe, packets)
    subprocess.run([exe, "check", *apps], check=True)
    if exe.name == "memory":
        observed = {}
        for line in subprocess.check_output([exe, "memory", *apps], text=True).splitlines():
            tag, app, case, side, count, peak = line.split()
            key = app, case.split("_")[0]
            observed.setdefault(key, set()).add((int(count), int(peak)))
            require(tag == "memory" and side in ("K", "Rust"), line)
        require(len(observed) == 8 and all(len(v) == 1 for v in observed.values()), "memory comparison changed")
        print("memory", observed, flush=True)
    elif timing:
        for i in range(9):
            for line in subprocess.check_output([exe, str(i), *apps], text=True).splitlines():
                tag, *parts = line.split()
                require(tag == "ns", line)
                yield [exe.name, *parts]
            print("timed", exe.name, i, flush=True)


def run(args, w):
    root = args.ibex.resolve()
    libs = engine(root)
    apps = []
    for app in ("mini-react-runtime", "sloppy-react-dashboard"):
        output = w/(app+".ibc")
        subprocess.run([libs["ibex3c"], root/f"bench/apps/{app}.tsx", "-o", output], check=True)
        apps.append(output)
    names, packets = build(w)
    variants(root, w, libs)
    rows = []
    for order in ("memory", "normal", "reverse"):
        exe = link(w, libs, names, order)
        rows.extend(trial(exe, apps, packets, args.csv))
    if rows:
        require(len(rows) == 54*2*2*9*12, "missing time pairs")
        retain(args.csv, rows)
        summary(rows)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("ibex", type=Path)
    parser.add_argument("--csv", type=Path)
    with tempfile.TemporaryDirectory() as wd:
        run(parser.parse_args(), Path(wd))
