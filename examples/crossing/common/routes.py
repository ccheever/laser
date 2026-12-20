"""Bind the graph proof to two noncontiguous slices per timed O5 call."""
import hashlib
import json
import os
from pathlib import Path
import struct
import sys
import subprocess as sp
from tempfile import TemporaryDirectory

from cuts import HERE, audit, audit_probe, section

if not __debug__:
    raise RuntimeError("Assertions are required")


# Entry, call, full continuation, short continuation, bounds failure,
# cursor register. These demands are external to the decoder.
SITES = [(0x100121c60,0x100121c70,0x100121c7c,0x100121dc4,0x100124b5c,24),
         (0x100123d14,0x100123d24,0x100123d30,0x100123d40,0x100124b70,23)]


# ASCII fallthrough and high-byte successor of each TBNZ.
EXITS = [(0x100121ddc,0x100122290), (0x100123d58,0x1001240c8)]

PINS = {
    "delegate_a": "6434760c4d57c0821389fa4b6742a4a2bd096f5b56de61bb84b71e4dd8abcfb2",
    "delegate_b": "448aacf9f76c22720a9dc80ef51648a532bb75ccb544abfefb2675eb110e7a63",
}


def extract(root,meta,names=("delegate_a","delegate_b")):
    windows = {}
    for name in names:
        exe = root/"vm"/name
        data = exe.read_bytes()
        assert hashlib.sha256(data).hexdigest()==meta[name]["sha256"]
        headers = sp.check_output(["otool","-l",exe],text=True)
        addr,size,off = section(headers,"__text")
        leaf = meta[name]["leaf"]
        size0 = bytes.fromhex(leaf["hex"])
        start0 = int(leaf["address"],16)-addr
        assert size0 and 0<=start0<=size-len(size0)
        assert data[off+start0:off+start0+len(size0)]==size0
        chunks = []
        for (start,_,full,short,bad,_),(ascii_pc,high) in zip(SITES,EXITS):
            assert addr<=start<full<short<short+24==ascii_pc<high<bad<addr+size
            pc = [*range(start,full,4),*range(short,short+24,4)]
            words = [struct.unpack_from("<I",data,off+p-addr)[0] for p in pc]
            chunks.append([hex(w) for w in words])
        info = dict(version=2, exits=EXITS, image=meta[name]["sha256"], text=[addr,size,off],
                    sites=SITES, windows=chunks)
        windows[name] = dict(info=info, checksum=checksum(info))
    return windows


def checksum(data):
    return hashlib.sha256(json.dumps(data,sort_keys=True).encode()).hexdigest()


def validate(meta,records):
    windows = {}
    assert set(records)=={"delegate_a","delegate_b"}
    for name,item in records.items():
        info = item["info"]
        assert checksum(info)==item["checksum"]==PINS[name] and info["version"]==2
        assert list(map(tuple,info["exits"]))==EXITS
        assert len(info["windows"])==len(SITES)==len(EXITS)==2
        assert all(len(window)==13 for window in info["windows"])
        assert info["image"]==meta[name]["sha256"]
        assert list(map(tuple,info["sites"]))==SITES
        addr,size,off = info["text"]
        assert off>=0 and off%4==0
        for start,_,_,_,bad,_ in SITES:
            assert addr<=start<bad<addr+size
        windows[name] = info["windows"]
    return windows


def controls(meta,records):
    stale = dict(meta,delegate_a=meta["delegate_b"])
    drift = json.loads(json.dumps(records))
    drift["delegate_b"]["info"]["windows"][0][9]="0x38e86aff"
    tail = json.loads(json.dumps(records))
    tail["delegate_a"]["info"]["windows"][0][10]="0xaa1503e0"
    repinned = json.loads(json.dumps(tail))
    repinned["delegate_a"]["checksum"] = checksum(repinned["delegate_a"]["info"])
    edge = json.loads(json.dumps(records))
    edge["delegate_b"]["info"]["exits"][1][1] += 4
    edge["delegate_b"]["checksum"] = checksum(edge["delegate_b"]["info"])
    bit = json.loads(json.dumps(records))
    info = bit["delegate_a"]["info"]
    info["windows"][0][12] = hex(int(info["windows"][0][12],16)^0xc00000)
    bit["delegate_a"]["checksum"] = checksum(info)
    for m,r in [(stale,records),(meta,drift),(meta,tail),(meta,repinned),(meta,edge),(meta,bit)]:
        try:
            validate(m,r)
        except AssertionError:
            continue
        raise AssertionError("stale evidence accepted")


def proofs(meta,windows):
    lines = ["import Route","open Route","set_option maxRecDepth 8192",
             "set_option maxHeartbeats 2000000"]
    lines += ["#print axioms Route.inside",
              "def initial (r : Nat) : Word := if r = 27 then 100 else if r = 21 then 8 else 3"]
    count = 1
    for name in ("delegate_a","delegate_b"):
        leaf = meta[name]["leaf"]
        assert len(windows[name])==len(leaf["bl"])==2
        for num,(start,bl,full,short,bad,cursor) in enumerate(SITES):
            tag = f"{name}_{num}"
            assert hex(bl)==leaf["bl"][num]
            pc = [*range(start,full,4),*range(short,short+12,4)]
            # The original observation stops just before LDRSB executes.
            words = [int(w,16) for w in windows[name][num][:10]]
            assert len(pc)==len(words)==10
            code = list(zip(pc,words))
            lines.extend([
                f"def code_{tag} : Code := {code}",
                f"def abi_{tag} : Convention := ⟨{leaf['address']},0,1,0,fun i => 19 ≤ i && i ≤ 29⟩",
                f"theorem route_{tag} (r other : Regs) (result : Word) :",
                f"    run code_{tag} [{full},{bad}] abi_{tag} result other 11 {start} {{ r := r }} =",
                f"      choice (r 27) (r 21) (r {cursor}) result {full} {short+8} {bad} := by rfl",
                f"#print axioms route_{tag}",
                f"theorem bound_{tag} (r other : Regs) (result : Word)",
                f"    (valid : r {cursor} ≤ r 21)",
                f"    (fit : (r 27).toNat + (r 21).toNat ≤ 2^64)",
                "    (args : Word × Word) (pc : Nat) (addr : Word)",
                f"    (hit : run code_{tag} [{full},{bad}] abi_{tag} result other 11 {start}",
                "      { r := r } = some (args,.read pc addr)) :",
                f"    pc = {short+8} ∧",
                f"    addr.toNat = (r 27).toNat + (r {cursor}).toNat + result.toNat ∧",
                "    (r 27).toNat ≤ addr.toNat ∧ addr.toNat < (r 27).toNat + (r 21).toNat :=",
                f"  inside (route_{tag} r other result) valid fit hit",
                f"#print axioms bound_{tag}"])
            # Preserve the same graph but remove all preservation facts.
            lines.extend([
                f"theorem lost_{tag} :",
                f"    run code_{tag} [{full},{bad}] {{ abi_{tag} with preserved := fun _ => false }}",
                f"      2 (fun _ => 0) 11 {start} {{ r := initial }} ≠",
                f"      choice 100 8 3 2 {full} {short+8} {bad} := by decide +kernel",
                f"#print axioms lost_{tag}"])
            count += 3
            # Well-formed words with a wrong operand, condition, edge or callee.
            # Retain all actual layouts. Only mutate proof inputs.
            for i,(idx,mask,result) in enumerate([(4,1,2),(5,1<<16,6),(6,3,2),
                    (7,1<<16,2),(8,32,6),(9,32,2),(0,(cursor^21)<<16,2)]):
                changed = list(code)
                changed[idx] = pc[idx],words[idx]^mask
                label = f"reject_{tag}_{i}"
                lines.extend([
                    f"theorem {label} :",
                    f"    run {changed} [{full},{bad}] abi_{tag} {result} (fun _ => 0) 11 {start}",
                    f"      {{ r := initial }} ≠ choice 100 8 3 {result} {full} {short+8} {bad} := by",
                    "  decide +kernel",f"#print axioms {label}"])
                count += 1
    return "\n".join(lines)+"\n",count


if __name__=="__main__":
    root = Path(sys.argv[1]).resolve() if len(sys.argv)==2 else HERE
    folder = root/"results"
    meta = json.loads((folder/"build.json").read_text())
    saved = folder/"routes.json"
    if len(sys.argv)==2:
        records = extract(root,meta)
    else:
        records = json.loads(saved.read_text())
    windows = validate(meta,records)
    controls(meta,records)
    source,count = proofs(meta,windows)
    with TemporaryDirectory() as d:
        env = dict(os.environ,LEAN_PATH=d)
        def lean(*args):
            return sp.check_output(["lean","-j2","-DwarningAsError=true",*args],
                                   env=env,cwd=HERE,text=True,stderr=sp.STDOUT)
        try:
            for module in ("Return","Route"):
                lean("-o",Path(d)/(module+".olean"),module+".lean")
            path = Path(d)/"Routes.lean"
            audit_probe(lean,path)
            path.write_text(source)
            audit(lean(path),count)
        except sp.CalledProcessError as e:
            print(e.output[:950])
            raise SystemExit(1)
    if len(sys.argv)==2:
        saved.write_text(json.dumps(records,indent=2,sort_keys=True)+"\n")
    print("4 call and branch theorems, 4 range applications and 32 negative checks")
