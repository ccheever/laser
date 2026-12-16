"""Harvest direct field-independent navigation calls from the pinned test bodies."""
import os
from pathlib import Path
import sys
import struct
import shutil
import subprocess
import json
import mechanical

ROOT = Path(__file__).resolve().parents[2]
NAV = ROOT / "navigation"
ORACLE = NAV / "oracle"
sys.path.insert(0,str(ROOT / "oracle"))
os.chdir(ROOT)
import check as c
import integration
import combined

WORK = c.WORK / "navigation"


def harvest():
    tree = c.workspace()
    pkg = tree / "android/hybrid"
    path = WORK / "trace.txt"
    path.unlink(missing_ok=True)
    capture = (ORACLE / "marshal.rs").read_text() + (ORACLE / "capture.rs").read_text()
    # Only switch test imports. Every wrapper forwards to the pinned body.
    (pkg / "src/nav_capture.rs").write_text("use crate::entries_delta as original;\n"+capture+(ORACLE/"boundaries.rs").read_text())
    with (pkg/"src/lib.rs").open("a") as out:
        out.write("\n#[cfg(test)] mod nav_capture;\n")
    win = pkg / "src/window.rs"
    assert win.read_text().count("use crate::entries_delta::{") == 1
    win.write_text(win.read_text().replace("use crate::entries_delta::{","use crate::nav_capture::{"))
    for rel in ("predictive_back/main.rs","predictive_back/incoming.rs","wire/tab_back.rs","regressions_1241.rs"):
        f = pkg / "tests" / rel
        text = f.read_text().replace("exact_android::entries_delta::","crate::nav_capture::")
        if rel in ("predictive_back/main.rs","regressions_1241.rs"):
            text += "\nmod nav_capture { use exact_android::entries_delta as original;\n"+capture+"}\n"
        f.write_text(text)
    cmd = ["cargo","test","--offline","--locked","-p","exact-android",*c.FEATURES,"--lib",
           "--test","predictive_back","--test","regressions_1241","--test","tab_bar","--no-fail-fast"]
    env = dict(os.environ,RUSTFLAGS=c.FLAGS,RUST_TEST_THREADS="1",AH_NAV_LOG=str(path))
    c.LOG.append(" ".join(cmd))
    counts = integration.suite(tree,cmd,env,WORK/"capture.log")
    tabs=["cargo","test","--offline","--locked","-p","exact-android",*c.FEATURES,
          "--features","back-to-first-tab","--test","predictive_back","back_at_a_secondary_root"]
    c.LOG.append(" ".join(tabs))
    tab_result=integration.suite(tree,tabs,env,WORK/"tabs.log")
    portable=["cargo","test","--offline","--locked","-p","exact-android","--lib","nav_extra_boundaries"]
    c.LOG.append(" ".join(portable))
    second=integration.suite(tree,portable,dict(env,RUSTFLAGS=""),WORK/"portable.log")
    return path.read_text(),dict(native=counts, portable=second, tab_root=tab_result)


def graph():
    WORK.mkdir(exist_ok=True, parents=True)
    (WORK/"abi").mkdir(exist_ok=True)
    return combined.joined(WORK, ["navigation"])


def replay(text):
    buf = bytearray()
    for line in text.splitlines():
        items = line.split()
        chunks = [c.unhex(x) for x in items[5:]]
        row = struct.pack("<4IQ5I",*map(int,items[:5]),*map(len,chunks))+b"".join(chunks)
        buf.extend(struct.pack("<I",len(row))+row)
    graph()
    program = (WORK/"hybrid.lsrk").read_text()
    program += c.literal("NAV_DATA",buf)+(ORACLE/"replay.lsrk").read_text()
    (WORK/"replay.lsrk").write_text(program)
    out=c.run([c.LASER,"test","replay.lsrk"],WORK)
    print(out,flush=True)
    passed,total=map(int,c.re.search(r"(\d+)/(\d+) passed",out).groups())
    assert total == passed > 0 and "Native -O3 == ASan/UBSan == Pilot" in out
    return program,passed


def build():
    results = {}
    for target, args in [
        ("native", ["--static-lib","libnav.a","--emit-abi","abi"]),
        ("wasm32", ["--target=wasm32","-o","entries.wasm"]),
    ]:
        out = c.run([c.LASER,"build","hybrid.lsrk","--release","--lean",*args],WORK)
        print(out,flush=True)
        passed,total=map(int,c.re.search(r"LEAN (\d+)/(\d+)",out).groups())
        results[target] = dict(approved=passed,residual=total-passed)
    return results


def compare(mode):
    tree = c.workspace()
    sample = (ORACLE/"marshal.rs").read_text() + (ORACLE/"stress.rs").read_text()
    # Compile the actual adapter conversion in the timed example.
    adapter = (ORACLE/"adapter/entries_delta.rs").read_text()
    unpack = adapter[adapter.index("fn unpack"):adapter.index("impl EntryDeltaRow")]
    decode = adapter[adapter.index("pub fn decode_entries_tail"):adapter.index("pub fn predictive_back_enabled")]
    sample += "\nmod owned {use super::{k, EntryDeltaRow};\n" + unpack + decode + "}\n"
    (tree/"android/hybrid/examples/entr.rs").write_text(sample)
    env=dict(os.environ,RUSTFLAGS="--cfg exact_native",AH_ABI=str(WORK/"abi"),CARGO_PROFILE_DEV_DEBUG="0")
    result=c.run(["cargo","rustc","--offline","--locked","--message-format=json",
                  "--config","profile.dev.package.exact-android.opt-level=3",
                  "-p","exact-android","--example","entr","--","-L",str(WORK),"-l","static=nav"],tree,env=env)
    binary,=[r["executable"] for r in map(json.loads,result.splitlines())
             if r.get("executable") and r["target"]["name"]=="entr"]
    output=c.run([binary,mode],WORK)
    print(output,flush=True)
    return output


FAULTS = [
    ("!=AH_ENTRIES_TAIL_MAGIC","==AH_ENTRIES_TAIL_MAGIC"),
    ("n>(data.len-8)/36","n>=(data.len-8)/36"),
    ("0x001bffff","0x001fffff"),
    ("flags=flags|4","flags=flags|2"),
    ("if size>as_u64(dst.len)","if size>=as_u64(dst.len)"),
    ("if found!=rows.len or","if found==rows.len or"),
    ("a.column!=b.column","a.column==b.column"),
    ("if scene_back_guarded(stack)","if not scene_back_guarded(stack)"),
    ("if has_top and top==raw[at]","if has_top and top!=raw[at]"),
    ("if top.back_guarded==0","if top.back_guarded!=0"),
    ("if effects[i]==1","if effects[i]==2"),
    ("if order[i]!=i+1", "if false"),
    ("if row.column<8","if row.column<0"),
    ("if old==0: continue","if old!=0: continue"),
]


def mutations(program):
    refused=[]
    for a,b in FAULTS:
        assert program.count(a)==1,a
        (WORK/"fault.lsrk").write_text(program.replace(a,b))
        p=subprocess.run([c.LASER,"test","fault.lsrk"],cwd=WORK,text=True,
                         stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        (WORK/f"nav_fault_{len(refused)}.log").write_text(p.stdout)
        if p.returncode==0 or "FAIL test_ah_nav_" not in p.stdout:
            raise RuntimeError(f"unconfirmed {a} -> {b}: {p.stdout[:400]}")
        refused.append([a,b])
        print("navigation refused",a,flush=True)
    return refused


def main():
    mode = sys.argv[1] if len(sys.argv)>1 else "check"
    sources = graph()
    path = ORACLE / "vectors.txt"
    if mode == "mutant":
        # Play just the pinned Rust answers through the Wasm ABI.
        c.run([c.LASER, "build", "hybrid.lsrk", "--release", "--lean",
               "--target=wasm32", "-o", "entries.wasm"], WORK)
        count = int(c.run(["node", str(ORACLE/"wasm.js"), str(WORK/"entries.wasm"), str(path)], WORK))
        assert count == len(path.read_text().splitlines()) > 0
        print("Navigation Wasm vectors", count, flush=True)
        return
    if mode == "replay":
        replay(path.read_text())
        return
    if mode == "faults":
        mutations(replay(path.read_text())[0])
        return
    lean=build()
    if mode=="build":
        return
    if mode=="bench":
        compare("bench")
        return
    assert mode in ("check","audit")
    data,counts=harvest()
    if data != path.read_text():
        raise SystemExit("inspect navigation/trace.txt for changed Rust vectors")
    program,tests=replay(data)
    wasm=int(c.run(["node",str(ORACLE/"wasm.js"),str(WORK/"entries.wasm"),str(path)],WORK))
    assert wasm==len(data.splitlines())
    native, decisions = (row.split() for row in compare("stress").splitlines())
    assert native[0]=="decode" and int(native[1])>=1_000_000 and int(native[2])+int(native[3])==int(native[1])
    assert decisions[0]=="transitions" and int(decisions[1])>=100_000
    assert all(0 < int(n) < int(decisions[1]) for n in decisions[2:])
    refused=mutations(program)
    c.LOG.append("$LASER test fault.lsrk for each navigation fault")
    trials=mechanical.check(ROOT,WORK,mode=="audit")
    info=dict(compiler=os.environ["K_PIN"],exact3=os.environ["EXACT3_PIN"],
              rustc=c.run(["rustc","--version"]).strip(),host=c.platform.platform(),inputs=sources,
              reference=counts,rung1=lean,arms=3,tests=tests,vectors=len(data.splitlines()),wasm=wasm,
              native=dict(cases=int(native[1]),accepted=int(native[2]),rejected=int(native[3])),
              transitions=dict(cases=int(decisions[1]),enabled=int(decisions[2]),incoming=int(decisions[3])),
              faults=refused,commands=c.LOG,
              mechanical=dict(results=trials,reproduce="./check.sh audit"))
    (NAV/"evidence.json").write_text(json.dumps(info,indent=2)+"\n")
    print("Navigation checks passed",flush=True)


if __name__=="__main__":
    main()
