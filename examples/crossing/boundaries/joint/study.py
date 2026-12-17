"""LLP 0049.010.003–005. Run from a clean output directory on Darwin Arm64."""
import json
from pathlib import Path
import random
import re
import shutil
import subprocess
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import replay
import apps

GROUP = ["--codegen-group", "request,parts,words"]
PAIR = ["--value-result", "request.cardinality,words.length"]
LEAF = "request.cardinality,request.value_cardinality"
FLAGS = ["-O3", "-fno-strict-aliasing", "-ffp-contract=off", "-fno-fast-math"]
LINKS = 4
TRIALS = 48
REGISTER = ["pin", "baseptr", "direct"]
TX_ONLY = ["plain", "combined"]
TAGS = ["root", "relocated", "all", "partial", "round", "repeat", "shift"]


def run(*args):
    return subprocess.check_output(args, text=True)


def prepare(work):
    src = (HERE.parent/"request.lsrk").read_text()
    words = None
    for tag in TAGS+TX_ONLY:
        provider = "moved" if tag in ("relocated","shift") else "words"
        flags = replay.ROOT + PAIR
        request = src
        if tag == "combined":
            request = src.replace("  if not fits(keys:): return 0","""  var bits:u32=0
  var subtotal:u64=0
  for i in 0..<keys.len:
    bits=bits|keys[i]
    subtotal=subtotal+%as_u64(keys[i])
  if bits>=256: return 0""").replace("+%sample(keys:)", "+%subtotal")
        if tag in ("all","shift","combined"):
            flags += GROUP + ["--require-object-leaf", LEAF+",request.process"]
        if tag == "partial":
            flags += ["--codegen-group", "request,words", "--require-object-leaf", LEAF]
        if tag == "plain":
            flags = ["--portable-blocks", *GROUP]
        lib, selected = replay.build(work, tag, [s.replace("words",provider) for s in flags], request, provider)
        if tag == "plain":
            assert not selected
            continue
        assert selected and (words is None or words == selected)
        words = selected
        info = json.loads((lib.parent/"selection.json").read_text())
        assert info["native"]["archive_blake3"] == info["archive_blake3"]
        assert info["operation"]["terminal"] == ("moved.population" if provider=="moved" else "words.count")
        if tag == "round":
            # Separate controls get the second optimization pass, too.
            # The alternate archive is independent of compiler evidence.
            objects = []
            for stem in ("parts", "words", "request"):
                bc, obj = lib.parent/(stem+".bc"), lib.parent/(stem+".o")
                run("clang", "-std=c11", *FLAGS, "-c", "-emit-llvm", lib.parent/(stem+".c"), "-o", bc)
                run("clang", "-x", "ir", *FLAGS, "-c", bc, "-o", obj)
                objects.append(obj)
            run("llvm-ar", "rcs", work/tag/"round.a", *objects)
    assert len(words)==6
    variants = {"all": [w[2:] for w in words]}
    for tag in REGISTER:
        body = replay.WORDS.read_text()
        expected = variants["all"].copy()
        if tag in ("direct","pin"):
            body = body.replace("output x10 ", "output x1 ", 1).replace("umov w10,", "umov w1,", 1)
            expected[-1] = "0e023c01"
        if tag in ("direct","baseptr"):
            body = body.replace("inputs x9 ", "inputs x0 ", 1).replace("[x9]", "[x0]", 1)
            expected[0] = "ad400400"
        flags = replay.ROOT+PAIR+GROUP+["--require-object-leaf",LEAF+",request.process"]
        _, selected = replay.build(work,tag,flags,src,words=body)
        assert [w[2:] for w in selected] == expected
        variants[tag] = expected
    return variants


def inspect(exe, variants):
    text = run("llvm-objdump", "-d", exe)
    for symbol in ("root_cardinality","all_cardinality","root_length","all_length",
                   "root_value_cardinality","all_value_cardinality","all_value_length",
                   "root_value_length","partial_cardinality","shift_cardinality",
                   "pin_value_cardinality","direct_value_cardinality","baseptr_value_cardinality",
                   "hand_value_length"):
        tag = symbol.split("_")[0]
        wanted = variants.get(tag, variants["direct" if tag == "hand" else "all"])
        body = text.split("<_"+symbol+">:\n")
        if len(body)==1 and exe.name=="run":
            continue
        assert len(body)==2, symbol
        body=body[1].split("\n\n")[0]
        words = re.findall(r"^[0-9a-f]+:\s+([0-9a-f]{8})\s",body,re.M)
        offsets=[4*i for i in range(len(words)) if words[i:i+len(wanted)]==wanted]
        calls = re.findall(r"\sbl?\s+.*?<(_[^+>]+)>",body)
        if symbol in ("root_cardinality","root_value_cardinality"):
            assert "_root_length" in calls and not offsets, (symbol,calls)
        else:
            assert len(offsets)==1 and not calls,(symbol,offsets,calls)
        print(exe.name,symbol,len(words)*4,"bytes",offsets,calls)


def transaction(work, order):
    calls, decls, libs = [], [], []
    for tag in TAGS+TX_ONLY:
        decls.append(f'#[path="{tag}/out/request.rs"] mod {tag};')
        calls.append(f'("{tag}", |a,b,c,d|{tag}::process(a,b,c,d).unwrap())')
    for tag in order+TX_ONLY:
        lib = work/tag/("round.a" if tag == "round" else "out/lib.a")
        libs.extend(["-C",f"link-arg={lib}"])
    calls.extend(['("rust",rust::<true>)', '("fused",rust::<false>)','("unfused",compare::<false,true>)'])
    (work/"arms.rs").write_text("\n".join(decls)+'\nconst ARMS:&[(&str,Entry)]=&['+",".join(calls)+'];')
    shutil.copyfile(HERE.parent/"run.rs",work/"run.rs")
    exe=work/"run"
    run("rustc","+1.99.1","--edition=2024","-Copt-level=3","-Ctarget-cpu=native",
        "-Cpanic=abort","-Clto=fat","-Ccodegen-units=1",*libs,work/"run.rs","-o",exe)
    print(run(exe),flush=True)
    with (work/"times.csv").open("w") as f:
        print("trial,case,n,arm,offset,ns",file=f)
        for i in range(TRIALS):
            f.write(run(exe,str(i)))


def measure(work,ibex):
    work.mkdir()
    wanted = prepare(work)
    for i in range(LINKS):
        order=TAGS.copy()
        if i:
            random.Random(i*37).shuffle(order)
        print("order",i,order,flush=True)
        transaction(work,order)
        inspect(work/"run",wanted)
        app_order = order + REGISTER
        if i:
            random.Random(i*73).shuffle(app_order)
        print("apps order",i,app_order,flush=True)
        apps.trial(work,ibex,TAGS[2:]+REGISTER,app_order,56)
        inspect(work/"apps",wanted)
        for f in ("times.csv","apps.csv","run","apps"):
            (work/f).rename(work/f"{i}-{f}")
    for name in ("apps","times"):
        with (work/(name+".csv")).open("w") as out:
            for i in range(LINKS):
                header,*lines=(work/f"{i}-{name}.csv").read_text().splitlines()
                if not i:
                    print("link,"+header,file=out)
                for row in lines:
                    print(f"{i},{row}",file=out)


if __name__=="__main__":
    measure(Path(sys.argv[1]).resolve(),Path(sys.argv[2]).resolve())
