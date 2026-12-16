"""Check linked Arm64 register results against Rust, K and the model."""
import copy
import json
import re
import shutil
import subprocess
import tempfile
from pathlib import Path

from domain import assemble
from proof_cases import HERE, rejects
from prove import LASER, literal, observe, proof, query, require, words

SITES = {"decode": "parts", "only_width": "parts", "late": "fields",
         "ends": "ends", "pressure": "pressure", "mixed": "mixed"}


def controls(p):
    rejects("record outputs", literal, dict(p, outputs=p["outputs"][:-1]))
    ref = p["proof_input"]
    rejects("record outputs", literal, dict(p, proof_input=dict(ref, results=ref["results"][:-1])))
    rejects("record outputs", literal, dict(p, outputs=p["outputs"][::-1]))
    short = dict(ref, u64_fields=ref["u64_fields"][:-1], results=ref["results"][:-1])
    rejects("record outputs", literal, dict(p, outputs=p["outputs"][:-1], proof_input=short))
    rejects("declaration", literal, dict(p, declaration=dict(p["declaration"], revision="stale")))
    bad = copy.deepcopy(p)
    bad["outputs"][-1]["register"] = bad["outputs"][0]["register"]
    rejects("unsupported machine computation", proof, [bad])
    bad = copy.deepcopy(p)
    bad["proof_input"]["results"][-1] = 0
    rejects("Lean did not close", proof, [bad])
    proof([bad], [0xab32])


def stress(d):
    # Sixty uses of the previous value on both sides of each addition
    # should still close within the offline driver's normal resource limits.
    path = d / "stress.lsrk"
    path.write_text("record Many:\n" + "".join(f"  {c}: u64\n" for c in "abcdef")
                    + "\nfn doubles(a,b,c,d,e,f:u64) -> Many:\n"
                    + "  unsafe asm arm64 block inputs x9 x2 x3 x4 x5 x6"
                    + " outputs a x9 b x2 c x3 d x4 e x5 f x6"
                    + ' "add x9, x9, x9"' * 60 + "\n  facets no_gc\n  var y=a\n"
                    + "  y=y+%y\n" * 60 + "  return Many(a:y,b:b,c:c,d:d,e:e,f:f)\n")
    proof([query(path, "doubles")])
    print("proved sixty dependent additions and six results")


def run(d, mode):
    path = d / "results.lsrk"
    text = (HERE / path.name).read_text()
    wrong = mode == "wrong"
    if wrong:
        text = text.replace("x9, x9, #8, #8", "x9, x9, #7, #8", 1)
        text = text.replace("0xd3483d29", "0xd3473929", 1)
    path.write_text(text)
    requests = {name: query(path, name) for name in sorted(set(SITES.values()))}
    for fn, req in requests.items():
        line = text.split(f"fn {fn}(", 1)[1].splitlines()[1]
        require(list(assemble(re.findall(r'"([^"]+)"', line))) == words(req), fn)
    if wrong:
        proof([requests["parts"]], [0xab32])
    elif mode == "checked":
        proof(list(requests.values()))
        controls(requests["parts"])
        stress(d)
    flag = "--asm" if mode == "trusted" else "--check-asm"
    if mode == "proved":
        d = d / "bundle"
        flag = "--prove-asm"
    report = json.loads(subprocess.check_output(
        [LASER, "build", path, "--release", flag, "--emit-abi", d,
         "--static-lib", d / "libresults.a", "--json"]))
    if mode == "proved":
        require(json.loads((d / "selection.json").read_text()) == report, "wrong release metadata")
        require({s["function"]: s["words"] for s in report["assembly"]["selections"]} ==
                {fn: words(p) for fn, p in requests.items()}, "selected words changed")
        replay = subprocess.check_output(["lean", "-DwarningAsError=true", d / "selection.lean"],
                                         cwd=HERE.parents[1] / "lean/LaserCheck", text=True)
        require(replay == report["axiom_report"], "proof replay differed")
    shutil.copyfile(HERE / "results_oracle.rs", d / "main.rs")
    exe = d / "run"
    levels = ["release", "-O0", "-O2"]
    if mode == "checked":
        levels.append("capture")
    for level in levels:
        if level != "release":
            if level == "capture":
                c = d / "results.c"
                old = "result.opcode = saved9;"
                require(old in c.read_text(), "opcode capture changed")
                c.write_text(c.read_text().replace(old, "result.opcode = saved10;", 1))
            subprocess.run(["clang", "-O3" if level == "capture" else level, "-c", "results.c", "-o", "results.o"], cwd=d, check=True)
            (d / "libresults.a").unlink()
            subprocess.run(["ar", "rcs", "libresults.a", "results.o"], cwd=d, check=True)
        subprocess.run(["rustc", "--edition=2024", "-O", "-C", "panic=abort", "-L", ".",
                        "-l", "static=results", "main.rs", "-o", exe], cwd=d, check=True)
        data = exe.read_bytes()
        for caller, name in SITES.items():
            observe(data, [requests[name]], "_laser_" + caller)
        subprocess.run([exe, "wrong" if level == "capture" else mode], check=True)
        print(mode, level, "all sites matched and Rust oracle passed")


# @ref LLP 0046.035#revision — probe the actual ninth parameter
# at an eight-byte-aligned address, including failed comparison.
def publication(root):
    source = HERE.parent/"ibex3/bytecode/stores.lsrk"
    text = source.read_text()
    for mode in ("proved", "trusted", "checked", "wrong"):
        d = root/mode
        src = root/"transfer.lsrk"
        if mode == "proved":
            src.write_text(text)
        else:
            unchecked = text.replace("  certify no_alloc\n","")
            if mode == "wrong":
                unchecked = unchecked.replace("stp q6, q7","stp q6, q6")
            src.write_text(unchecked)
        p = query(src,"transfer")
        flag = {"proved":"--prove-asm","trusted":"--asm"}.get(mode,"--check-asm")
        subprocess.run([LASER,"build",src,"--release",flag,"--emit-abi",d,
                        "--static-lib",d/"lib.a","--json"],check=True,stdout=subprocess.DEVNULL)
        (d/"host.c").write_text(r"""#include "transfer.h"
#include <string.h>
int main(void) {
    const uint64_t n[]={0x801234567abcdef0ULL,0xabc,0,0};
    const uint64_t defs[]={0x10,0x555,0x8888,2};
    const uint64_t e[]={0,0x80,2,1};
    const uint64_t u[]={1,8,4,0x8000000000000000ULL};
    uint64_t expected[8];
    for(int i=0;i<4;i++) {
        expected[i]=e[i]|(n[i]&~defs[i]);
        expected[4+i]=expected[i]|u[i];
    }
    for(int short_at=0;short_at<=4;short_at++) {
        _Alignas(16) struct { uint64_t head; Transfer value; uint64_t tail; } out={17,{0},23};
        if ((uintptr_t)&out.value%16!=8) return 1;
        memset(&out.value,0xa5,sizeof out.value);
        Transfer initial=out.value;
        LaserSliceU64 args[]={{n,4},{defs,4},{e,4},{u,4}};
        if(short_at<4) args[short_at].len=3;
        unsigned status=laser_transfer(args[0],args[1],args[2],args[3],&out.value);
        if(out.head!=17 || out.tail!=23) return 2;
        if(short_at<4 || WRONG) {
            if(status!=(short_at<4?LASER_TRAP_BOUNDS:LASER_TRAP_CONTRACT))return 3;
            if(memcmp(&initial,&out.value,64))return 4;
        } else if(status || memcmp(&out.value,expected,64))return 5;
    }
    return 0;
}
""")
        for level in ("-O0","-O2","-O3"):
            subprocess.run(["clang",level,"host.c","transfer.c","-o","run",
                            "-DWRONG="+str(int(mode=="wrong"))],cwd=d,check=True)
            observe((d/"run").read_bytes(),[p],"_laser_transfer")
            subprocess.run([d/"run"],check=True)
            print(mode,level,"8-mod-16 store order, boundaries and publication passed")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="laser-stores-") as wd:
        publication(Path(wd))
    subprocess.run([LASER, "test", HERE / "results.lsrk"], check=True)
    for job in ("trusted", "checked", "wrong", "proved"):
        with tempfile.TemporaryDirectory(prefix="laser-results-") as wd:
            run(Path(wd), job)
