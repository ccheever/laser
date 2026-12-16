"""LLP 0046.042. Replay the compiler's closed proof and change its data.

Run independently of timing. Only replay bundles produced locally by the
compiler being tested. Lean source is executable input.
"""
import json
import re
import subprocess
import tempfile
from pathlib import Path

from live import HERE, require
import sweep


def changed(text, before, after):
    require(text.count(before) == 1, before)
    return text.replace(before, after)


def mutants(data, words):
    # Keep all unrelated declarations (including the theorem) unchanged.
    for name, i, mask in [
        ("cbz-width", 0, 1 << 31),
        ("zero-target", 0, 1 << 5),
        ("writeback", 1, 1 << 23),
        ("row-offset", 1, 1 << 15),
        ("callee-saved", 1, 12),
        ("undefined", 3, 16 << 5),
        ("immutable", 8, 2 << 5),
        ("store-lane", 8, 1),
        ("count", 14, 1),
        ("flags", 14, 1 << 29),
        ("back-target", 15, 1 << 5),
        ("condition", 15, 1),
        ("return", 16, 1 << 5),
    ]:
        w = int(words[i], 16)
        yield name, changed(data, str(w), str(w ^ mask))
    for name, old, new in [
        ("column-order", "⟨[0, 1, 2, 3]", "⟨[0, 1, 3, 2]"),
        ("bounds", "], 4, 5, [6,", "], 5, 4, [6,"),
        ("lane-in", "[6, 7, 8, 9, 10", "[7, 6, 8, 9, 10"),
        ("lane-out", "[0, 1, 2, 3, 4, 5, 6, 7]", "[0, 1, 2, 3, 4, 5, 7, 6]"),
        ("stride", ", 4⟩,", ", 8⟩,"),
        ("effects", "[false, false, true, true]", "[false, false, true, false]"),
        ("portable-kill", "(2, 0, 9)", "(2, 0, 10)"),
        ("return-value", "[27, 32, 37, 42, 29", "[27, 32, 37, 42, 30"),
    ]:
        yield name, changed(data, old, new)


def overlaps(w):
    # The checked ABI rejects byte-range intersections. All pointers
    # have distinct starting addresses, even on the rejected calls.
    source = """
#include "walk.h"
#include <assert.h>
#include <string.h>
int main(void) {
    struct Buffers {
        uint64_t defs[12], uses[12], slots[26], state[8], result;
    } all, snapshot;
    memset(&all, 0x3a, sizeof all);
    memcpy(&snapshot, &all, sizeof all);
    LaserSliceU64 defs={all.defs,12}, uses={all.uses,12};
    LaserMutSliceU64 dst={all.slots,12}, state={all.state,8};
    for (unsigned skip=1; skip<=11; ++skip) {
        LaserMutSliceU64 shifted={all.slots+skip,12};
        assert(CALL(defs,uses,dst,shifted,4,12,state,&all.result)==LASER_TRAP_CONTRACT);
        assert(memcmp(&all,&snapshot,sizeof all)==0);
        assert(CALL(defs,uses,shifted,dst,4,12,state,&all.result)==LASER_TRAP_CONTRACT);
        assert(memcmp(&all,&snapshot,sizeof all)==0);
    }
    LaserMutSliceU64 adjacent={all.slots+12,12};
    assert(!CALL(defs,uses,dst,adjacent,4,12,state,&all.result));
    assert(all.result==1);
}
"""
    for name in ("portable", "exact", "replay", "prior"):
        test = w / "intersect.c"
        test.write_text(source.replace("CALL", name + "_try_rows"))
        subprocess.run(["clang", "-O3", "-std=c11", "-I", w/name, test,
                        w/("lib"+name+".a"), "-o", w/"intersect"], check=True)
        subprocess.run([w/"intersect"], check=True)
    print("partial overlap and adjacency on four exports")


def indexed_mutants(data, words):
    # The last mutation coordinates all three bridge slots. The typed
    # DAG still identifies the original column in every extra read.
    for name,i,mask in [
        ("count-register",0,1), ("descriptor-stride",1,1<<15),
        ("descriptor-lanes",1,1<<10), ("marker",2,1<<5),
        ("flags",2,1<<29), ("first-skip",3,1<<5), ("marker-condition",3,1),
        ("index-width",4,1<<31), ("shift",4,1<<16), ("capacity",5,1<<16),
        ("unsigned",6,2^8), ("second-skip",6,1<<5), ("base",7,4<<5),
        ("scale",7,6<<10), ("address",8,1<<5), ("indexed-pair",8,2<<10),
        ("taken-only",9,1<<16), ("undefined-skip",13,16<<5),
        ("back-flags",24,1<<29), ("counter",24,1), ("back-target",25,1<<5),
    ]:
        word=int(words[i],16)
        yield name,changed(data,str(word),str(word^mask))
    for name,end in [
        ("source","3, 0, 4, 2, 2"),("field","2, 1, 4, 2, 2"),
        ("descriptor","2, 0, 3, 2, 2"),("base-slot","2, 0, 4, 3, 2"),
        ("capacity-slot","2, 0, 4, 2, 3"),("retarget","3, 0, 4, 3, 3"),
    ]:
        yield name,changed(data,", 2, 0, 4, 2, 2⟩",", "+end+"⟩")
    yield "source-cell",changed(data,"(1, 1, 520)","(1, 1, 521)")
    yield "taken-result",changed(data,"[31, 36, 41, 46", "[31, 36, 41, 45")
    yield "skip-result",changed(data,"[27, 32, 37, 42", "[27, 32, 37, 41")


def elf(w):
    # Link the same generated bridge for ELF without a system runtime.
    # No execution claim on the cross target.
    for name in ("exact","replay"):
        obj=w/(name+".o")
        image=w/(name+".elf")
        subprocess.run(["clang","--target=aarch64-none-elf","-mno-strict-align",
                        "-ffreestanding","-DLASER_FREESTANDING","-O3","-std=c11",
                        "-c",w/name/"walk.c","-o",obj],check=True)
        subprocess.run(["ld.lld","-e",name+"_solve",obj,"-o",image],check=True)
        data=image.read_bytes()
        words=json.loads((w/name/"selection.json").read_text())["assembly"]["selections"][0]["words"]
        sym="_"+name+"___k_reverse_sweep"
        table=subprocess.check_output(["llvm-nm","-nS","-"],input=data).decode()
        (addr,size),=re.findall(r"^([0-9a-f]+) ([0-9a-f]+) t "+sym+r"$",table,re.M)
        require(int(size,16)==4*len(words),"ELF size")
        for label in (sym,name+"_solve",name+"_try_rows"):
            listing=subprocess.check_output(["llvm-objdump","--disassemble-zeroes",
                "--disassemble-symbols="+label,"-"],input=data).decode()
            code=[(int(pc,16),int(w,16)) for pc,w in re.findall(
                r"^\s*([a-f0-9]+):\s+([0-9a-f]{8})\s",listing,re.M)]
            if label==sym:
                require(code==[(int(addr,16)+4*i,int(v,16)) for i,v in enumerate(words)],"ELF body")
            else:
                require(any(v>>26==0b100101 and pc+4*(((v&0x3ffffff)^0x2000000)-0x2000000)
                            ==int(addr,16) for pc,v in code), "ELF direct call")
        print(name, "ELF words and calls",len(words))


def replay(w, indexed=False):
    # The retained script is self-contained apart from the pinned Lean toolchain.
    lean = ["lean", "-M", "2048", "-DwarningAsError=true"]
    base = HERE.parents[2] / "lean/LaserCheck"
    script = (w / "exact/selection.lean").read_text()
    report = json.loads((w / "exact/selection.json").read_text())
    with tempfile.TemporaryDirectory() as new:
        p = Path(new) / "Replay.lean"
        p.write_text(script)
        ok = subprocess.check_output([*lean, p], cwd=base, text=True)
        require(ok.strip() == report["axiom_report"].strip(), "different replay verdict")
        definition, = [s for s in script.splitlines() if s.startswith("def reverse0 ")]
        words = report["assembly"]["selections"][0]["words"]
        # Reuse the identical model in one Lean invocation. Attach each
        # negative example to its own closed theorem. Require a specific
        # diagnostic inside each proof, never just a failed process.
        head, rest = script.split(definition)
        proof = rest[:rest.index("#print axioms")]
        batch = head
        ranges = {}
        changes=indexed_mutants if indexed else mutants
        for i, (name, bad) in enumerate(changes(definition, words), 1):
            body = (bad + proof).replace("reverse0", f"reverse{i}")
            body = body.replace("result0_", f"result{i}_")
            first = batch.count("\n") + 1
            batch += body
            ranges[name] = range(first + 1, batch.count("\n") + 1)
        p.write_text(batch + "\nend Laser.Machine\n")
        result = subprocess.run([*lean, p], cwd=base, text=True, capture_output=True)
        require(result.returncode == 1, "unexpected mutation replay outcome")
        errors = re.findall(r"Replay\.lean:(\d+):\d+: error: ([^\n]+)", result.stdout)
        require(len(errors) == len(ranges), str(errors)[:512])
        for name, lines in ranges.items():
            hits = [msg for line, msg in errors if int(line) in lines]
            require(len(hits) == 1 and hits[0] in (
                "invalid portable transfer or reverse machine body", "unsolved goals"
            ), f"{name}: {hits}")
        print("one replay and", len(errors), "independent proof refusals")


if __name__ == "__main__":
    import argparse
    parser=argparse.ArgumentParser()
    parser.add_argument("--indexed",action="store_true")
    parser.add_argument("--elf",action="store_true")
    args=parser.parse_args()
    indexed=args.indexed
    with tempfile.TemporaryDirectory() as directory:
        trial = Path(directory)
        sweep.build(trial, proved=True, indexed=indexed)
        if not indexed:
            sweep.witness(trial)
            overlaps(trial)
        if args.elf:
            elf(trial)
        replay(trial,indexed)
