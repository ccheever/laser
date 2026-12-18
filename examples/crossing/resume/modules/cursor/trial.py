"""Darwin Arm64. Reuse measure.py ibex inputs. Run both placements before confirming."""
# @ref LLP 0049.017.010.001#byte-inputs-and-register-schedules
import csv
from itertools import product
import json
from pathlib import Path
import random
import re
import shutil
from statistics import median
import subprocess

from check import AXIOMS, LASER, compile_lean, require, run
from cursor.model import HERE, replay
from cursor.refusals import controls
from typed.proof import replace

SPEC = HERE/"walk.lsrk"
TRANSFER = ("capacity", "flags", "moved")


def schedules(w):
    # Three independent changes to one authored procedure. Keep the result
    # for each plan. No assembly text or instruction selection in Python.
    source = (HERE/"walk.lsrm").read_text()
    move = "\t\tmov w10,w9\n"
    diff = "\t\tsub remain,len,w9\n"
    bodies = {}
    for early, saved, wide in product(range(2), repeat=3):
        body = source
        if early:
            body = replace(replace(body, diff, ""), move, diff+move)
        if saved:
            body = replace(body, "[code,x9]", "[code,x10]")
        if wide:
            body = replace(body, "add w9,w9,w13", "add x9,x9,x13")
        bodies[f"k{early}{saved}{wide}"] = body
    for name in ("joined", *TRANSFER):
        bodies[name] = (HERE/(name+".lsrm")).read_text()
    queries = {}
    for name, body in bodies.items():
        path = w/(name+".lsrm")
        path.write_text(body)
        query = [LASER, "query", "entry", w/"walk.lsrk", path, "--symbol-prefix", name+"_", "--json"]
        image = json.loads(run(*query))
        require(image["symbol"] == "_"+name+"_walk" and not image["selectable"] and
                not image["proved"] and image["alignment"] == 32 and
                image["clobbers"] == ["x0","x2","x9","x10","x11","x13","x14","nzcv"], name)
        queries[name] = query, image
    require(len({tuple(img["words"]) for _,img in queries.values()}) == len(bodies), "duplicate plan")
    return queries


def link(w, queries, index):
    d = w/("run"+str(index))
    d.mkdir()
    order = list(queries)
    random.Random(176+index).shuffle(order)
    # Each symbol switches between the two possible positions in a
    # 64-byte interval. Randomize order independently on every relink.
    asm = ".text\n"
    for name in order:
        img = queries[name][1]
        symbol = img["symbol"]
        asm += ".p2align 6\n"
        if (name.count("1")+index)%2:
            asm += ".space 32\n"
        asm += f".globl {symbol}\n{symbol}:\n"
        asm += "".join(f".long {v}\n" for v in img["words"])
    (d/"plans.S").write_text(asm)
    run("clang", "-c", d/"plans.S", "-o", d/"plans.o")
    def pad(name, alternate):
        src = d/(name+".S")
        src.write_text(f".text\n.p2align 6\n.globl _{name}\n.no_dead_strip _{name}\n"
                       f"_{name}:\n.space {96 if alternate else 64}\n")
        obj = src.with_suffix(".o")
        run("clang","-c",src,"-o",obj)
        return obj
    objects = [d/"plans.o", pad("first", index//2), w/"matched.o", w/"via.o",
               pad("second", index in (1,2)), w/"portable/libk.a",w/"libk.a"]
    subprocess.run(["cargo","+1.99.1","rustc","--offline","--release","--",
                    *["-Clink-arg="+str(f) for f in objects]],cwd=w,check=True)
    exe = d/"compare"
    shutil.copy(w/"target/release/compare", exe)


def verify(w, queries, d, exe, index):
    lines = ["import PlacedWalk", "open PCs.Machine", "set_option maxRecDepth 4096",
             "set_option maxHeartbeats 1500000"]
    for name, (query, image) in queries.items():
        linked = json.loads(run(*query, "--require-linked-entries", exe))
        (d/(name+".json")).write_text(json.dumps(linked,indent=2))
        for key in ("words","rows","symbol","machine_blake3","source_blake3","clobbers"):
            require(linked[key] == image[key], (key,name))
        require(linked["linked"] and not linked["selectable"], linked["linked"])
        address = int(linked["linked"]["address"],16)
        require(address%64 == 32*((name.count("1")+index)%2), (name,address%64))
        with exe.open("rb") as f:
            f.seek(linked["linked"]["file_offset"])
            actual = [int.from_bytes(f.read(4),"little") for _ in image["words"]]
        require(actual == image["words"], name)
        if name in TRANSFER:
            lines.append(f"theorem {name}Proof : Certificate {actual} :=")
            lines.append("  transfer k000Proof (by decide +kernel) (by decide +kernel)")
        else:
            bits = "0001" if name == "joined" else name[1:]+"0"
            flags = ",".join("true" if bit=="1" else "false" for bit in bits)
            lines.append(f"theorem {name} : matchesPlan {actual} ⟨{flags}⟩ := by")
            lines.append("  unfold matchesPlan")
            lines.append("  exact ⟨by rfl,by rfl,by decide +kernel⟩")
            lines.append(f"theorem {name}Proof : Certificate {actual} := certify {name}")
        lines.append(f"theorem {name}Linked : Linked {actual} {address} :=")
        lines.append(f"  place {name}Proof (by unfold Fits; decide +kernel)")
        lines.append(f"#print axioms {name}Linked")
    # Bind a changed schedule to the original symbol. The old binary must fail.
    bad = queries["k001"][0].copy()
    bad[bad.index("k001_")] = "k000_"
    p = subprocess.run([*bad,"--require-linked-entries",exe],capture_output=True,text=True)
    require(p.returncode == 1 and not p.stdout and "linked" in p.stderr, p)
    (d/"refusal.txt").write_text(p.stderr)
    proof = w/"proof"
    (proof/"Plans.lean").write_text("\n".join(lines)+"\n")
    compile_lean(proof, "Plans", {name+"Linked":AXIOMS for name in queries})
    shutil.copy(proof/"Plans.lean",d)
    with (d/"linked.s").open("w") as out:
        subprocess.run(["llvm-objdump","-d",exe],stdout=out,check=True)


    # Record actual addresses rather than trusting the padding request.
    text = (d/"linked.s").read_text()
    names = [k+"_walk" for k in queries]
    names += ["matched_walk","trial_limited","portable_walk","laser_advancing_last"]
    with (d/"positions.csv").open("w") as f:
        print("symbol,entry_mod64,loop_mod64",file=f)
        for name in names:
            m = re.search(r"^([0-9a-f]+) <_"+name+r">:\n",text,re.M)
            require(m, name)
            entry = int(m.group(1),16)
            block = text[m.end():].split("\n\n",1)[0]
            if name == "flags_walk":
                # Cross-check LLVM's disassembly against the Lean decoder
                # at the changed subtraction, branch and destination.
                require(re.search(rf"^{entry+60:x}:\s+7100056b\s+subs\s+w11, w11, #0x1\s*$",
                                  block, re.M), name)
                require(re.search(rf"^{entry+64:x}:\s+540000c0\s+b\.eq\s+0x{entry+88:x}\b",
                                  block, re.M), name)
            if name in ("portable_walk","matched_walk"):
                other = bool(index//2) if name=="matched_walk" else int(index in (1,2))
                require(entry%64 == other*32,(name,entry%64))
            # For authored variants use the checked loop label. For these
            # controls take the unique backwards conditional branch.
            if name.removesuffix("_walk") in queries:
                rows = queries[name.removesuffix("_walk")][1]["rows"]
                require(rows[6]["instruction"] in ("mov w10,w9", "sub w14,w1,w9") and
                        any(6 in op["edges"] for op in rows[7:]), name)
                loop = entry+24
            else:
                targets = [int(to,16) for pc,to in re.findall(
                    r"^([0-9a-f]+):.*\bb\.lo\s+0x([0-9a-f]+)",block,re.M) if int(to,16)<int(pc,16)]
                require(len(targets)==1,(name,targets))
                loop = targets[0]
            print(f"{name},{entry%64},{loop%64}",file=f)


def setup(w, trial):
    from measure import build
    for file in ["Cargo.toml","Cargo.lock","decode.rs","libk.a","via.o","layout.bin"]:
        shutil.copy(trial/file,w)
    for file in ["samples.rs","walk.rs"]:
        shutil.copy(HERE.parent/file,w)
    shutil.copy(HERE/"matched.rs",w)
    shutil.copy(HERE/"compare.rs",w/"main.rs")
    build(w/"portable",w/"walk.lsrk","portable")
    subprocess.run(["rustc","+1.99.1","--edition=2024","--crate-type","lib","--emit=obj",
                    "-Copt-level=3","-Cpanic=abort","matched.rs"],cwd=w,check=True)


def exercise(w, trial, queries, index, repeat=False):
    d = w/("run"+str(index))
    if not repeat:
        link(w, queries, index)
    exe = d/"compare"
    verify(w, queries, d, exe, index)
    apps = [trial/"mini-react-runtime.ibc",trial/"sloppy-react-dashboard.ibc"]
    samples = d/("repeat.csv" if repeat else "samples.csv")
    timing = d/("repeat.txt" if repeat else "time.txt")
    with samples.open("w") as out, timing.open("w") as log:
        subprocess.run(["/usr/bin/time","-l",exe,*apps],cwd=d,stdout=out,stderr=log,check=True)
    print(timing.read_text().split("page reclaims")[0],flush=True)
    summarize(samples)


def cursor(w, trial):
    w.mkdir()
    shutil.copy(SPEC,w)
    replay(w/"proof",trial,w/"walk.lsrk")
    setup(w,trial)
    queries = schedules(w)
    controls(w, queries)
    for index in range(4):
        exercise(w,trial,queries,index)
    # Fresh paired samples in reverse placement order, with the same binaries.
    for index in reversed(range(4)):
        exercise(w,trial,queries,index,repeat=True)
    archive(w)


def samples(path, *, legacy=False):
    data = {}
    with path.open() as f:
        for group, r, arm, ns in csv.reader(f):
            xs = data.setdefault(group,{}).setdefault(arm,{})
            require(int(r) not in xs, "duplicate observation")
            xs[int(r)] = float(ns)
    expected = {f"k{n:03b}_walk" for n in range(8)}
    expected.update(("joined_walk","matched_walk","portable_walk","limit_abi",
                     "limited","advancing","typed"))
    if not legacy:
        expected.update(name+"_walk" for name in TRANSFER)
    require(set(data)=={f"{name}-{mode}" for name in ("mini-react-runtime","sloppy-react-dashboard")
                       for mode in ("full","half")}, "incomplete fixture set")
    for group, arms in data.items():
        require(set(arms)==expected and all(sorted(xs)==list(range(1,17)) for xs in arms.values()),
                "incomplete pairs")
    return data


def archive(w):
    """One row per paired observation, with the original ns precision."""
    with (w/"route.csv").open("w") as out:
        writer = csv.writer(out,lineterminator="\n")
        header = None
        for series in ("samples","repeat"):
            for i in range(4):
                for group, arms in samples(w/f"run{i}"/(series+".csv")).items():
                    if not header:
                        header = sorted(arms)
                        writer.writerow(["series","image","batch","round",*header])
                    for r in range(1,17):
                        writer.writerow([series,i,group,r,*[f"{arms[k][r]:.4f}" for k in header]])


def summarize(path, *, legacy=False):
    """Ratios within one linked image. Do not pool placements or average fixtures."""
    rng = random.Random(176)
    for group, arms in samples(path,legacy=legacy).items():
        print(group, " ".join(f"{k}={median(xs.values()):.1f}" for k,xs in sorted(arms.items())))
        plans = [k for k in sorted(arms) if k.startswith("k") or k=="joined_walk"]
        pairs = [(k,"matched_walk") for k in plans]
        pairs.extend(("joined_walk",k) for k in ["k000_walk","limit_abi","limited","portable_walk","advancing"])
        if not legacy:
            for name in TRANSFER:
                arm = name+"_walk"
                pairs.extend((arm,k) for k in ["matched_walk","k000_walk","joined_walk",
                             "limit_abi","limited","portable_walk","advancing","capacity_walk"]
                             if arm != k)
        for a,b in pairs:
            xs = [arms[a][i]/arms[b][i] for i in range(1,17)]
            dist = sorted(median(rng.choices(xs,k=16)) for _ in range(5000))
            print(a+"/"+b,"%.3f [%.3f, %.3f]"%(median(xs),dist[125],dist[4874]))
