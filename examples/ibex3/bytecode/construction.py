"""@ref LLP 0047.002#revised-boundary — private, fixed comparison."""
import hashlib
import json
import shutil
from pathlib import Path
import subprocess
import sys

import alternatives as alt
from caller_bench import local_entry
from caller_trials import compare, thresholds
from live import LASER, engine, require
from pass_trials import tight_cases
from sweep import invalid_cases, region_cases


def cases(w):
    real = (w/"solver.cases").read_text().splitlines()
    accepted = real + [line for line, _ in tight_cases()] + list(thresholds())
    bad = invalid_cases()
    # Last-row fallthrough to the first missing row, skipped empty ranges,
    # a gap, an invalid target on a row reached after a write, dirty tails.
    none = (1 << 32) - 1
    fail = (1 << 64) - 1
    show = lambda x: json.dumps(x, separators=(",", ":"))
    for limit in (0, 1, 3):
        for first, row, edges, dirty in [
            (none, [8, none, 0, 0], [], -1),
            (none, [none, none, 2, 2], [], -1),
            (12, [none, none, 0, 0], [], -1),
            (none, [none, none, 2, 2], [0, 0], -1),
            (none, [none, none, 0, 2], [8, 3], -1),
            (none, [none, none, 0, 0], [], 0),
            (none, [none, none, 0, 0], [], 1),
        ]:
            graph = [first, none, 0, 0] + row
            output = [[0]*8, [0]*8]
            if dirty >= 0:
                output[dirty][-1] = 1 << 63
            fields = [graph, edges, [0]*8, [0]*7+[1], *output]
            bad.append(" ".join(map(show, fields))+f" {limit} => {fail} "+
                       " ".join(map(show, output)))
    require(len(accepted) == 703 and len(bad) == 46, "case count")
    (w/"accepted.cases").write_text("".join(s.rstrip()+"\n" for s in accepted))
    (w/"all.cases").write_text((w/"accepted.cases").read_text()+
                               "".join(s.rstrip()+"\n" for s in bad))


def check(w, tag, leaf, proof, caller):
    src = w/(tag+".lsrk")
    graph = w/(tag+".lsrm")
    shared = tag in ("shared", "repeat", "prior", "scanned", "loaded", "walked", "reused", "authored", "packed", "incumbent")
    entry = "checked" if shared else "quick"
    method = "quick"
    files = [("accepted",703),("all",749)]
    if tag == "incumbent":
        entry, method = "checked_low", "compact"
    if tag == "packed":
        entry, method = "checked_low", "compact"
        from packed import project
        files = [project(w, file) for file, _ in files]
    if shared:
        compare(src, graph, w/(files[0][0]+".cases"), method, "outer caller cannot itself require validation")
    for name, (file, count) in zip((entry,entry if shared else "checked"),files):
        p = compare(src, graph, w/(file+".cases"), name)
        require(p["direct_leaf_blake3"] == leaf and p["credit_proof_blake3"] == proof
                and p["cases"] == count, p)
        if file == files[0][0]:
            require(p["caller_c_blake3"] == caller and p["region_calls"] == count, p)
    out = w/(tag+"_abi")
    build = json.loads(subprocess.check_output([
        LASER, "build", src, "--release", "--symbol-prefix", tag+"_",
        "--emit-abi", out, "--static-lib", out/"libtest.a", "--json"]))
    require(build["verification_mode"] == "lean4", build)
    abi = (out/(tag+".rs")).read_text()
    public_name = entry if shared else "checked"
    symbol = tag+"_"+public_name+"("
    require(abi.count(symbol) == 2 and "pub fn "+method+"(" not in abi, "private entry")
    private = src.read_text().split("fn "+method+"(", 1)[1].splitlines()[0]
    public = src.read_text().split("fn "+public_name+"(", 1)[1].splitlines()[0]
    require(private == public, "different K parameter or return types")
    shutil.copy(out/"libtest.a", w/("lib"+tag+"_abi.a"))
    (w/(tag+"_checked.rs")).write_text(abi)
    abi = alt.edit(abi, "pub fn "+public_name+"(", "pub fn invoke_prepared(")
    (w/(tag+".rs")).write_text(abi.replace(symbol, tag+"_quick("))


def family_method(tag):
    return {"authored":"quick","packed":"compact","incumbent":"compact"}[tag]


def compile_arm(w, tag, family=None):
    # The leaf, direct site and probes have both C and assembler references.
    # Give each copy a distinct name. The wrapper is never exported from K.
    def scope(text):
        for symbol in ["local_site", "laser_trial", "laser_enter", "laser_leave",
                       "laser_mismatch", "trial_begin", "trial_end"]:
            text = text.replace(symbol, tag+"_"+symbol)
        return text

    source = scope(local_entry((w/(tag+".c")).read_text()))
    source += f"""
uint64_t {tag}_last(int charge) {{
    if (!observe || !called) fail("observation not active");
    return charge ? (uint64_t)demand : arg[6];
}}
"""
    assembly = scope((w/(tag+".s")).read_text())
    (w/(tag+"_leaf.s")).write_text(assembly)
    cc = ["clang", "-std=c11", "-O3", "-mno-red-zone", "-fstack-usage",
          "-fno-strict-aliasing", "-ffp-contract=off", "-fno-fast-math", "-c",
          "-DLOCAL_ENTRY", "-Dlaser_inner="+tag+"_inner", "-Dlaser_outer="+tag+"_outer",
          "-Dlaser_quick="+tag+"_outer", "-Dwide_outer="+tag+"_outer",
          "-Dprepare_image="+tag+"_init", "-Dmonitor_registers="+tag+"_observe",
          "-Dmeasured_limited="+tag+"_limited", "-Dmeasured_quick="+tag+"_quick",
          "-Dwide_quick="+tag+"_wide"]
    if tag in ("walked", "reused", "authored", "packed", "incumbent"):
        # @ref LLP 0046.044.007#revision — scope the timed link to the
        # final adapter, header, flags and assembly after local_entry.
        # The unmodified CLI links already have their own identities.
        cc.remove("-Dlaser_inner="+tag+"_inner")
        outer = w/(tag+"_outer.c")
        first, caller = outer.read_text().split("\n",1)
        old, site = source.split("\n",1)
        require(old==first and first.startswith("#define LASER_ROW_INNER laser_rows_"),
                "mismatched caller")
        writer = ""
        if tag in ("authored","packed","incumbent"):
            if tag == "packed":
                cc.append("-DLASER_PACKED")
            if family is None:
                writer = (w/(tag+"_writer.in")).read_text()
                suffix = ""
            else:
                writer = (w/"family.in").read_text()
                suffix = "_"+family_method(tag)+"@"
            for slot in ("method", "scan"):
                # Refuse a crossed unit even when both signatures match.
                name = "@writer_"+slot
                require(caller.count(name+suffix)==1, "wrong method unit")
                caller = caller.replace(name+suffix, name)
            for slot in ("call", "rescan"):
                require(writer.count("@writer_"+slot+suffix)==1, "missing writer bindings")
            cc.extend(["-DLASER_WRITER_METHOD=@writer_method","-DLASER_WRITER_CALL=@writer_call",
                       "-DLASER_WRITER_SCAN=@writer_scan"])
            # Use the rechecking site on exactly the same view.
            cc.remove("-Dmeasured_quick="+tag+"_quick")
            cc.append("-Dmeasured_quick=@writer_rescan")
        identity = hashlib.sha256()
        pair = [writer] if writer else []
        if family is not None:
            pair.append(suffix)
            cc.append("-Dwriter_route="+tag+"_route")
        for part in (first, caller, site, assembly, (w/"laser_rt.h").read_text(), *pair, *cc):
            payload = part.encode()
            identity.update(len(payload).to_bytes(8,"little"))
            identity.update(payload)
        header = "#define LASER_ROW_INNER timed_rows_"+identity.hexdigest()+"\n"
        if writer:
            stem = tag+"_"+identity.hexdigest()
            def bind(text):
                return (text.replace("@writer_method", stem+"_method")
                        .replace("@writer_scan", stem+"_scan")
                        .replace("@writer_call", stem+"_quick")
                        .replace("@writer_rescan", stem+"_rescan"))
            caller = bind(caller)
            cc = list(map(bind,cc))
            if family is None:
                (w/(tag+".rs")).write_text(bind(writer))
            else:
                require(tag not in family, "duplicate machine method")
                family[tag] = stem
            if tag=="authored":
                raw=(w/(tag+"_checked.rs")).read_text()
                raw=alt.edit(raw,"pub fn checked(","pub unsafe fn checked(")
                (w/(tag+"_raw.rs")).write_text(raw.replace(tag+"_checked(",stem+"_rescan("))
        outer.write_text(header+caller)
        source = header+site
    (w/(tag+"_site.c")).write_text(source)
    subprocess.run(cc+[tag+"_outer.c", tag+"_site.c"], check=True)
    subprocess.run(["clang", "-c", tag+"_leaf.s"], check=True)
    if tag == "packed":
        from packed import probe
        probe(w, source, cc)
    for suffix in ("_outer", "_site"):
        for line in (w/(tag+suffix+".su")).read_text().splitlines():
            print("stack", tag, line, flush=True)
    return [tag+s+".o" for s in ("_outer", "_site", "_leaf")]


def experiment(root, out, args):
    w = Path.cwd()
    libs = engine(root)
    apps = [w/(name+".ibc") for name in alt.APPS]
    for app in apps:
        subprocess.run([libs["ibex3c"], root/f"bench/apps/{app.stem}.tsx", "-o", app], check=True)
    region_cases(w, root, libs, apps)
    cases(w)
    objects = []
    for i in range(0, len(args), 4):
        check(w, *args[i:i+4])
        objects.extend(compile_arm(w, args[i]))
    subprocess.run(["ar", "rcs", "libconstruction.a", *objects], check=True)
    alt.build_k(w)
    validated = "shared" in args[::4]
    alt.build_driver(root, w, libs, construction=True, validated=validated)
    alt.measure(w, out, comparisons=55 if validated else 33)
    alt.summarize(out)


def ownership(w, rustc):
    # Check the real boundary from its parent, in an otherwise identical crate.
    path = w/"construction_pairs.rs"
    source = path.read_text()
    start = "fn challenge(g:&mut Built,s:&mut State,t:&mut State){"
    clear = "let mut fresh=g.clear(s).unwrap();"
    run = "inputs::solve::<true,false,false>(fresh,0);"
    try:
        for code, error in [
            (clear+run, None),
            ("g.0.rows.clear();", "E0616"),
            ("g.view().rows.clear();", "E0596"),
            (clear+"fresh.state=t;"+run, "E0616"),
            (clear+"s[0].clear();"+run, "E0499"),
            (clear+run+run, "E0382"),
            (clear+"drop(g);"+run, "E0505"),
        ]:
            path.write_text(source+"\n"+start+code+"}\n")
            test = subprocess.run(rustc, cwd=w, capture_output=True, text=True)
            if error:
                require(test.returncode != 0 and f"error[{error}]" in test.stderr, test.stderr)
            else:
                require(test.returncode == 0, test.stderr)
            print("ownership", error or "control", flush=True)
    finally:
        path.write_text(source)


if __name__ == "__main__":
    experiment(Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3:])
