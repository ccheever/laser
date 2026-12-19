"""LLP 0049.017.013.004. Run on Arm64 Darwin. Refused images are never run."""
import argparse
from pathlib import Path
import json
import os
import re
import struct
import subprocess as sp
import tempfile
from time import monotonic

from blake3 import blake3

here = Path(__file__).resolve().parent
repo = here.parents[3]
target = Path(os.environ.get("CARGO_TARGET_DIR", repo/"target")).resolve()/"debug"
compiler = Path(os.environ.get("LASER_ENTRY_COMPILER", target/"laser")).resolve()
out = Path(tempfile.mkdtemp(prefix="visit."))
print(out, flush=True)
os.environ["ELAN_TOOLCHAIN"] = (repo/"lean/LaserCheck/lean-toolchain").read_text().strip()
rust = ["rustc", "--edition", "2024", "-O", "-C", "target-cpu=native"]
functions = {
    "lift": ("lift", "laser_", {8: 23, 10: 25, 14: 23}, [22, 24, 26]),
    "bottom_lift": ("lift", "bottom_", {8: 23, 10: 25, 14: 23}, [22, 24, 26]),
    "bottom_repair": ("repair", "bottom_", {9: 19}, [18, 21]),
    "early": ("lift", "early_", {8: 25, 10: 23, 16: 25}, [22, 24, 26]),
    "thin": ("thin", "laser_", {9: 20}, [19, 21]),
    "repair": ("repair", "laser_", {9: 19}, [18, 21]),
}


def require(ok, message):
    if not ok:
        raise ValueError(message)


def run(args, fail=None):
    p = sp.run(args, cwd=out, capture_output=True, text=True, timeout=240)
    if fail:
        require(p.returncode and fail in p.stderr, p.stderr[:600])
    else:
        require(not p.returncode, p.stderr[:600])
    return p.stdout


def digest(file):
    return blake3(file.read_bytes()).hexdigest()


def select(key, dest, image=None, refuse=None):
    name, prefix, calls, returns = functions[key]
    src, code = here/(name+".lsrk"), here/(key+".lsrm")
    return build(key, name, prefix, calls, returns, src, code, dest, image, refuse)


def build(key, name, prefix, calls, returns, src, code, dest, image, refuse, values=False, group=None):
    cmd = [compiler, "build", src, "--release", "--prove-asm", "--machine-entry", code,
           "--symbol-prefix", prefix, "--emit-abi", dest, "--static-lib", dest/"lib.a", "--json"]
    if values:
        cmd += ["--observe-values"]
        prefix = ("laser_k_groups__" if group else "laser_k_values__")+prefix
    if image:
        cmd += ["--require-linked-entries", image]
    start = monotonic()
    raw = run(cmd, refuse)
    if refuse:
        require(not dest.exists(), "output on refusal")
        return
    row = json.loads(raw)
    require(row == json.loads((dest/"selection.json").read_text()), "report")
    require(row["function"] == name+"."+name and row["symbol"] == "_"+prefix+name, "identity")
    if values:
        model = "grouped-u32-values" if group else "paired-u32-values"
        require(row["model"] == model and row["observation"] == "values", "scope")
        required = {"initialized_stable_views","exclusive_edits","no_edit_overlap",
            "separate_output","no_observers_or_faults","aligned_nonwrapping_spans"}
        if group:
            required.update(["representable_view_ends","disjoint_aligned_stack","aligned_writable_output"])
            if isinstance(group, list):
                require([p["width"] for p in row["group_points"]] == group, "headers")
            else:
                require(row["group_pairs"] == group and row["tail_pairs"] == 1, "width")
        require(set(row["requires"]) == required, "host")
        for ext in [".h",".rs"]:
            binding = (dest/(name+ext)).read_text()
            require(prefix+name in binding and "May access skipped cells" in binding, "binding")
    else:
        require(row["model"] == "local-call-u32-trace", "scope")
    require(row["private_frame_bytes"] == (16 if calls else 0), "frame")
    require(row["runtime_binding_verified"] is False, "runtime claim")
    for tag, item in [("source", src), ("machine", code), ("archive", dest/"lib.a"),
                      ("proof", dest/"selection.lean")]:
        require(row[tag+"_blake3"] == digest(item), "changed "+tag)
    print(dest.name, len(row["words"]), row["approved_sites"], round(monotonic()-start, 3), flush=True)
    if image is None:
        # Replay the two exact axiom reports outside the compiler too.
        report = run(["lean","-j2","-DwarningAsError=true",dest/"selection.lean"])
        axioms = "depends on axioms: [propext, Classical.choice, Quot.sound]"
        budget = ["'Laser.Entry.fragmentBudget' depends on axioms: [propext]"] if len(row["words"]) > 256 else []
        require(report.strip().splitlines() == budget + [
            f"'Laser.Entry.{thm}' {axioms}" for thm in ("projection","equivalent")
        ], report[:350])
        print("axioms checked", key, flush=True)
        return row
    link = row["linked"]
    pos, base = link["file_offset"], int(link["address"], 16)
    require(link["image_blake3"] == digest(image) and base % 64 == 0, "image or alignment")
    data = image.read_bytes()
    words = list(struct.unpack_from(f'<{len(row["words"])}I', data, pos))
    require(words == row["words"], "selected interval")
    actual = {}
    for i, w in enumerate(words):
        if w >> 26 == 37:
            # Signed immediate in words relative to the BL itself.
            offset = ((w & 0x3ffffff) ^ 0x2000000) - 0x2000000
            actual[i] = base + 4*i + 4*offset
    require(actual == {i: base+4*t for i,t in calls.items()}, (key,actual,base))
    require([i for i,w in enumerate(words) if w == 0xd65f03c0] == returns, "return PCs")
    print(key, hex(base), "calls", {i: hex(t) for i,t in actual.items()}, flush=True)
    if key == "lift" and not values:
        changes = [(8, 0x94000011), (8, 0x94000010), (24, 0xd65f0000),
                   (6, words[6] ^ 4096), (3, 0x54000003 | (17 << 5))]
        for i, word in changes:
            changed = bytearray(data)
            struct.pack_into("<I", changed, pos+4*i, word)
            path = out/"non-executable"
            path.write_bytes(changed)
            select(key, out/"refused", path, f"differs at word {i}")
        print("five linked changes refused")
    return row


def compile_control(tag, original=False):
    flags = ["--cfg",tag,"--emit=obj"]
    if tag == "scalar":
        flags += ["-C","no-vectorize-loops","-C","no-vectorize-slp"]
    if original:
        flags += ["--cfg","original"]
    path = out/(("original" if original else tag)+".o")
    run(rust + flags + [here/"control.rs","-o",path])
    return path


def client(objects, name, flags=()):
    cmd = rust + list(flags) + ["-L", f"dependency={target}/deps"]
    for crate in ("laser_ir","laser_pilot","laser_syntax"):
        cmd += ["--extern", f"{crate}={target}/lib{crate}.rlib"]
    image = out/name
    for obj in objects:
        cmd += ["-C", f"link-arg={obj}"]
    run(cmd + [here/"client.rs", "-o", image])
    return image


def instructions(image):
    for fn in ["calls_lift","calls_repair","difference","combine","mix",
               "fast_lift","fast_repair","ordered_lift","scalar_lift","scalar_repair","inner_lift","inner_repair"]:
        listing = run(["llvm-objdump","-d","--no-show-raw-insn","--disassemble-symbols=_"+fn,image])
        (out/(image.name+"."+fn+".txt")).write_text(listing)
        ins = re.findall(r"^[0-9a-f]+:\s+(.+)$", listing, re.M)
        while ins and ins[-1].startswith("nop"):
            ins.pop()
        require(ins and "panic" not in listing, fn)
        expected = {"calls_lift":["difference","combine","difference"],"calls_repair":["mix"]}
        got = re.findall(r"\bbl\s+\S+ <_(\w+)>",listing)
        if fn.startswith("inner_"):
            # rustc's private symbols include the crate and disambiguator.
            wanted = expected[fn.replace("inner_", "calls_")]
            require(len(got) == len(wanted) and all(g.endswith(t) for g,t in zip(got,wanted)), got)
            expected[fn] = got
        require(got == expected.get(fn, []) and len(got) == sum(i.startswith("bl\t") for i in ins), fn)
        simd = bool(re.search(r"\b[vq]\d+",listing))
        print(fn,4*len(ins),"stack",next((i for i in ins if "sp," in i),"-"),"vector",simd,"calls",got)


def paired(text):
    # Preserve all raw samples and their order in one row per comparison.
    rounds = {}
    for row in text.splitlines():
        place, rep, name, size, arm, batch, ns = row.split(",")
        key = (place, rep, name, size, batch)
        rounds.setdefault(key, []).append((arm, ns))
    for (place,rep,name,size,batch),samples in rounds.items():
        arms, times = zip(*samples)
        yield ",".join([place,rep,name,size," ".join(arms),batch," ".join(times)])+"\n"


def main():
    arg = argparse.ArgumentParser()
    arg.add_argument("--rounds",type=int,default=70)
    arg.add_argument("--diagnostic",action="store_true")
    opts = arg.parse_args()
    print(run(["rustc","-Vv"]), run(["sysctl","-n","machdep.cpu.brand_string"]))
    frozen = digest(compiler)
    print("compiler", frozen)
    built = {k:select(k,out/k) for k in functions}
    libs = [out/k/"lib.a" for k in functions]
    controls = [compile_control(tag) for tag in ["calls","fast","scalar","inner","ordered"]]
    args = [here/"lift.lsrk",here/"repair.lsrk",here/"thin.lsrk"]
    if opts.diagnostic:
        # Isolated reproducer. Never use this control for timings.
        old = client(controls[:2]+[compile_control("scalar",True)]+controls[3:]+libs, "diagnostic")
        p = sp.run([old,*args],capture_output=True,text=True)
        print("original subtraction control",p.returncode,p.stderr[:300])
    placements = set()
    images = []
    for i, objects in enumerate([controls+libs, (controls+libs)[::-1]]):
        image = client(objects, "client"+str(i))
        images.append(image)
        instructions(image)
        for k in functions:
            row = select(k,out/(image.name+k),image)
            require(row["words"] == built[k]["words"], "changed schedule")
            placements.add(row["linked"]["address"])
        print(run([image,*args]),flush=True)
    require(len(placements) == 12, "layouts not distinct")
    require(digest(compiler) == frozen, "compiler changed")
    if opts.rounds:
        with (out/"times.csv").open("w") as f:
            f.write("placement,round,workload,size,arm,batch,ns\n")
            for i,image in enumerate(images):
                f.writelines(paired(run([image,"time",str(opts.rounds),str(i)])))
    print("checked", out)


if __name__ == "__main__":
    main()
