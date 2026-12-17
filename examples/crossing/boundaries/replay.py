"""Darwin Arm64 extraction test for LLP 0049.010. Use a fresh directory."""
import csv
import json
import os
from pathlib import Path
import random
import re
from statistics import median
import subprocess
import sys

HERE = Path(__file__).resolve().parent
WORDS = HERE.parents[1]/"ibex3/bytecode/words.lsrk"
LASER = Path(os.environ["LASER"]).resolve()
ROOT = ["--prove-asm", "--asm-for", "cardinality"]
EXACT = ["--prove-asm", "--asm-only", "words.count"]
RUNS = 54


def run(*args):
    return subprocess.check_output(args, text=True)


def build(work, tag, flags, request, provider="words", words=None):
    d = work/tag
    d.mkdir()
    for name in ("parts", provider):
        text = (words or WORDS.read_text()) if name == provider else (HERE/"parts.lsrk").read_text()
        if name == "moved":
            text = re.sub(r"\bcount\(", "population(", text)
        (d/f"{name}.lsrk").write_text(text)
    (d/"request.lsrk").write_text(request.replace("words.lsrk",provider+".lsrk"))
    out = d/"out"
    lib = out/"lib.a"
    info = json.loads(run(LASER,"build",d/"request.lsrk","--release",*flags,
                           "--symbol-prefix",tag+"_", "--emit-abi",out,
                           "--static-lib",lib,"--json"))
    assert info == json.loads((out/"selection.json").read_text())
    modules = {m["module"]: m for m in info["modules"]}
    proofs = modules["request"]["return_proofs"]
    assert bool(proofs) == (tag != "bare")
    if proofs:
        [proof] = proofs
        assert [f["function"] for f in proof["frames"]] == ["parts.pick","request.width"]
        assert not proof["elision"]
    selected = modules[provider]["assembly"]["selections"]
    if flags==ROOT:
        op = info["operation"]
        assert [edge["callee"] for edge in op["edges"]] == [provider+".length",op["terminal"]]
        assert info["selected"] == [op["terminal"]]
    if selected:
        assert len(selected)==1 and not info["linked_verified"]
    if selected and "--codegen-group" not in flags:
        targets = run("llvm-objdump","-r",lib)
        for op in ("pick","advance","length"):
            assert re.search(r"ARM64_RELOC_BRANCH26\s+_"+tag+"_"+op+r"$",targets,re.M)
    print(tag, round(info["elapsed_ms"]), "ms",lib.stat().st_size, "bytes",
          sum(m["checks_emitted"] for m in modules.values()),"ordinary checks",flush=True)
    return lib, selected[0]["words"] if selected else None


def inspect(exe, tag, words):
    text=run("llvm-objdump","-d",exe)
    def body(name):
        parts=text.split(f"<_{tag}_{name}>:\n")
        assert len(parts)==2
        return parts[1].split("\n\n")[0]
    for caller,callee in [("process","advance"),("process","pick"),("process","cardinality"),
                          ("cardinality","length")]:
        assert re.search(r"\bbl?\s+.*<_"+tag+"_"+callee+r">",body(caller)),(caller,callee,tag)
    instructions=re.findall(r"^[0-9a-f]+:\s+([0-9a-f]{8})\s",body("length"),re.M)
    wanted=[s[2:] for s in words]
    hits=[i for i in range(len(instructions)) if instructions[i:i+len(words)]==wanted]
    assert len(hits)==1 and len(words)==6,(tag,hits)
    print(tag, "linked length offset",hex(4*hits[0]))


def experiment(work):
    work.mkdir()
    src=(HERE/"request.lsrk").read_text()
    bare=src.replace("  ensures result==cut\n","")
    shadow=src.replace("  return tail+%", "  if not fits(keys:): return 0\n  return tail+%")
    combined=src.replace("  if not fits(keys:): return 0","""  var bits:u32=0
  var subtotal:u64=0
  for i in 0..<keys.len:
    bits=bits|keys[i]
    subtotal=subtotal+%as_u64(keys[i])
  if bits>=256: return 0""").replace("+%sample(keys:)", "+%subtotal")
    arms=[("root", ROOT, src), ("exact",EXACT,src), ("relocated",ROOT,src,"moved"),
          ("bare",ROOT,bare), ("shadow",ROOT,shadow), ("combined",ROOT,combined), ("portable",["--portable-blocks"],src)]
    libs, declarations, calls, words=[],[],[],{}
    for tag, *args in arms:
        lib, words[tag]=build(work,tag,*args)
        libs.extend(["-C",f"link-arg={lib}"])
        declarations.append(f'#[path="{tag}/out/request.rs"] mod {tag};')
        calls.append(f'("{tag}", |a,b,c,d|{tag}::process(a,b,c,d).unwrap())')
    calls+=['("rust",rust::<true>)', '("fused",rust::<false>)']
    # The return clause and choice mechanism add no extra C guards.
    # Keep the validation clause and hence the same public ABI disjointness checks.
    def emitted(tag):
        return (work/tag/"out/request.c").read_text().replace(tag+"_", "common_")
    assert emitted("bare")==emitted("root")==emitted("exact")
    (work/"arms.rs").write_text("\n".join(declarations)+'\nconst ARMS:&[(&str,Entry)]=&['+",".join(calls)+'];')
    (work/"run.rs").write_text((HERE/"run.rs").read_text())
    exe=work/"run"
    run("rustc","+1.99.1","--edition=2024","-Copt-level=3","-Ctarget-cpu=native",
        "-Cpanic=abort","-Clto=fat",*libs,work/"run.rs","-o",exe)
    for tag in words:
        if tag=="portable":
            assert not words[tag]
        else:
            assert words[tag]==words["root"]
            inspect(exe,tag,words[tag])
    print(run(exe),flush=True)
    with (work/"times.csv").open("w") as f:
        print("trial,case,n,arm,offset,ns",file=f)
        for i in range(RUNS):
            f.write(run(exe,str(i)))
    summarize(work/"times.csv")


def summarize(file):
    cells={}
    with file.open() as f:
        for r in csv.DictReader(f):
            cells.setdefault((r["case"],r["n"]),{}).setdefault(r["arm"],{})[int(r["trial"])]=float(r["ns"])
    rng=random.Random(119)
    for label,times in cells.items():
        root=times["root"]
        print(*label,round(median(root.values()),2),"ns")
        ratios=[(arm,root,other) for arm,other in sorted(times.items()) if arm!="root"]
        ratios.append(("both fused",times["combined"],times["fused"]))
        for arm,first,other in ratios:
            pairs=[first[i]/other[i] for i in range(RUNS)]
            s=sorted(median(rng.choices(pairs,k=RUNS)) for _ in range(10000))
            print(f"  {arm:10} {median(pairs):.3f} [{s[249]:.3f}, {s[9749]:.3f}]")


if __name__=="__main__":
    target=Path(sys.argv[1]).resolve()
    if target.is_file():
        summarize(target)
    else:
        experiment(target)
