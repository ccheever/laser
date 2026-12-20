"""Local delivery obligations. Replay uses recorded intervals, never runs images."""
import hashlib
import json
import os
from pathlib import Path
import re
import struct
import subprocess as sp
import sys
from tempfile import TemporaryDirectory

HERE = Path(__file__).resolve().parent
if not __debug__:
    raise RuntimeError("Assertions are required")


def contract(key, index):
    if key.startswith("delegate_"):
        return ".reg 0", [".compare 22",".compare 25"][index], 1
    demand = [".low31 21",".test31"][index]
    if key.startswith(("k_","matched_")):
        return ".out32 2 0 752", demand, [4,9][index]
    return ".reg 0", demand, [4,7][index]


def section(headers, name):
    s = headers.split("sectname "+name+"\n",1)[1].split("flags",1)[0]
    assert "segname __TEXT\n" in s
    return [int(re.search(r"\b"+k+r"\s+(\w+)",s)[1],0) for k in ("addr","size","offset")]


def extract(root, reports):
    cuts = {}
    for key, info in reports.items():
        if key == "shipping":
            continue
        exe = root/"vm"/key
        raw = exe.read_bytes()
        assert hashlib.sha256(raw).hexdigest() == info["sha256"]
        base,size,offset = section(sp.check_output(["otool","-l",exe],text=True),"__text")
        text = raw[offset:offset+size]
        leaf = info["leaf"]
        address = int(leaf["address"],16)-base
        expected = bytes.fromhex(leaf["hex"])
        assert expected and 0 <= address < size
        assert text[address:address+len(expected)] == expected
        cuts[key] = []
        for i,pc in enumerate(leaf["bl"]):
            start = int(pc,16)-base-4
            n = contract(key,i)[2] + 2
            assert 0 <= start <= size-4*n
            cuts[key].append([hex(w) for w in struct.unpack_from(f"<{n}I", text, start)])
    return cuts


def instances(cuts, reports):
    names = ["k","matched","mixed","expert","tuned","delegate"]
    assert set(cuts) == {a+"_"+p for a in names for p in "ab"} == set(reports)-{"shipping"}
    lines = ["import Return", "open Return", "set_option maxRecDepth 4000"]
    total = 0
    for key, windows in sorted(cuts.items()):
        leaf = reports[key]["leaf"]
        assert len(windows) == len(set(leaf["bl"])) == len(leaf["bl"]) == 2
        for i,words in enumerate(windows):
            pc = int(leaf["bl"][i],16)
            addr = int(leaf["address"],16)
            c,d,n = contract(key,i)
            pre,call,*body = map(lambda x:int(x,16),words)
            assert len(body)==n

            def emit(tag, expect, *, code=body, target=addr, typ=c):
                nonlocal total
                label = f"test_{key}_{i}_{tag}"
                site = f"⟨{pc}, {target}, {pre}, {call}, {code}⟩"
                lines.extend([f"theorem {label} : check ({typ}) ({d}) {site} = {expect} := by",
                              "  decide +kernel",f"#print axioms {label}"])
                total += 1

            emit("actual","true")
            emit("differentEntry","false",target=addr+4)
            emit("unknownStep","false",code=[0]+body)
            emit("differentSource","false",code=body[:-1]+[body[-1]^(1 if d==".test31" else 32)])
            if d.startswith(".low31") and c==".reg 0":
                emit("zeroRegister","false",code=[0xaa0003ff,0x12007bf5])
            if c.startswith(".out32"):
                emit("failureRejoins","false",code=body[:1]+[0x35000020]+body[2:])
                emit("missingGuard","false",code=body[:1]+body[2:])
                emit("wrongSlot","false",code=body[:2]+[body[2]^0x4000]+body[3:])
                emit("alias","false",code=[0xb81903a0 if i==0 else 0xb818c3a0]+body[1:])
                emit("zeroLoad","false",code=body[:2]+[body[2]|31]+body[3:])
                emit("partialAlias","false",code=[0xb81913a0 if i==0 else 0xb818d3a0]+body[1:])
                # At the second site this loads precisely the first site's slot.
                if i==1:
                    emit("previous","false",code=body[:2]+[0xb85903a8]+body[3:])
            else:
                emit("wrongConvention","false",typ=".reg 9")
                if key.startswith("delegate_"):
                    rhs = 22 if i==0 else 25
                    emit("comparedWithSelf","false",code=[0xaa0003e0|rhs,body[-1]|(rhs<<5)])
                    emit("changedRhs","false",code=[0xaa0103e0|rhs]+body)
                    emit("zeroCompare","false",code=[0xaa0003ff,body[-1] | (31<<5)])
                if not key.startswith("delegate_"):
                    emit("stale","false",code=[0xaa0803e0]+body)
    return "\n".join(lines)+"\n", total


def audit(record, expected):
    names = re.findall(r"^'([^']+)' (?:does not depend on any axioms|depends on axioms: \[.*?\])",
                       record, re.M)
    assert len(set(names))==len(names)==expected,record[:300]
    for group in re.findall(r"depends on axioms: \[(.*?)\]",record,re.S):
        assert set(group.split(", ")) <= {"propext","Quot.sound","Classical.choice"},group


def audit_probe(lean,test):
    test.write_text("axiom unproved : False\n#print axioms unproved\n")
    try:
        audit(lean(test),1)
    except AssertionError as exc:
        assert str(exc)=="unproved"
    else:
        raise AssertionError("unexpected axiom accepted")


def verify(source, count):
    with TemporaryDirectory() as directory:
        folder = Path(directory)
        env = dict(os.environ,LEAN_PATH=directory)
        def lean(*args):
            return sp.check_output(["lean","-j2","-DwarningAsError=true",*args],
                                   cwd=HERE,env=env,text=True,stderr=sp.STDOUT)
        try:
            for name in ("Use","Return"):
                lean("-o",folder/(name+".olean"),name+".lean")
            audit(lean("Prefix.lean"),3)
            test = folder/"Checks.lean"
            audit_probe(lean,test)
            test.write_text(source)
            audit(lean(test),count)
        except sp.CalledProcessError as e:
            print("\n".join(line for line in e.output.splitlines() if "depends on axioms" not in line)[:1300])
            raise


if __name__=="__main__":
    if len(sys.argv)==2:
        root = Path(sys.argv[1]).resolve()
        folder = root/"results"
        reports = json.loads((folder/"build.json").read_text())
        cuts = extract(root,reports)
        (folder/"cuts.json").write_text(json.dumps(cuts,sort_keys=True,indent=2)+"\n")
    else:
        assert len(sys.argv)==1
        folder = HERE/"results"
        reports = json.loads((folder/"build.json").read_text())
        cuts = json.loads((folder/"cuts.json").read_text())
    source,count = instances(cuts,reports)
    verify(source,count)
    print(f"{2*len(cuts)} real call sites and {count-2*len(cuts)} negative examples passed")
