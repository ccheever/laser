"""Private caller with five physical types. Same typed Ibex3 observer."""
# @ref LLP 0050.001.008#moving-the-pc-field
import csv
import hashlib
import json
import random
import re
import shutil
from statistics import median
import struct
import subprocess

from check import AXIOMS, LASER, compile_lean, require, run
from cursor.model import ENTRY, HERE, replay
from cursor.trial import proof_inputs, rust_words, unchanged
from typed.proof import DECODER, query, renamed, replace

from cursor.placements import BODIES, HOST, SHAPES, images, lean_data, refusals, statements


def assemble(w,images,i,bypass=False):
    # Invert branch direction and vary both loop addresses. Leave the
    # equivalent single-copy implementation installed in every image.
    entry,body = [],[]
    for shape in SHAPES:
        dest = shape+("_walk" if bypass and shape=="tagged" else "_twice")
        if bypass and shape=="dense":
            dest = "tagged_twice"
        destination = "_"+dest+"_walk"
        if bypass and shape=="middle":
            destination += "+4"
        for role,target in (("entry",destination),("offset_entry","_"+shape+"_offset_walk")):
            name = "_"+shape+"_"+role
            entry.extend([".private_extern "+name,name+":","b "+target])
        for variant in ("walk","twice","offset"):
            symbol = "_"+shape+"_"+variant+"_walk"
            body.extend([".p2align 6",".space "+str(32*(i^(shape=="dense"))),
                         ".private_extern "+symbol,".no_dead_strip "+symbol,symbol+":"])
            body.extend(f".long {word}" for word in images[shape+"_"+variant])
    text = [".text"]+(body+entry if i else entry+body)
    (w/"layout.S").write_text("\n".join(text)+"\n")
    obj = w/"layout.o"
    run("clang","-c",w/"layout.S","-o",obj)
    return obj


def build(root,w,images,i,bypass=False):
    w.mkdir()
    obj = assemble(w,images,i,bypass)
    subprocess.run(["cargo","+1.99.1","rustc","--target-dir",root/"target",
                    "--offline","--release","--","-Ctarget-cpu=native",
                    "-Clink-arg="+str(obj),"-Clink-arg="+str(root/"record_control.o"),
                    *[f"-Clink-arg=-Wl,-unexported_symbol,_{shape}_{role}"
                      for shape in SHAPES for role in ("control","pair")]],cwd=root,check=True)
    exe = w/"compare"
    shutil.copy(root/"target/release/compare",exe)
    return exe


def read_text(exe):
    # Frozen query entry requires a public symbol. For private entries
    # check local definitions and compare section bytes with LLVM's words.
    image = exe.read_bytes()
    hdr = run("llvm-objdump","--macho","--private-headers",exe)
    require(re.search(r"MH_MAGIC_64\s+ARM64\s+ALL\s+0x00\s+EXECUTE",hdr),exe)
    segments=[part for part in hdr.split("Load command ") if "segname __TEXT" in part
              and "sectname __text\n" in part]
    require(len(segments)==1 and "initprot r-x" in segments[0],exe)
    positions = re.findall(r"sectname __text\s+segname __TEXT\s+addr (0x\w+)\s+size (0x\w+)\s+offset (\d+)",hdr)
    require(len(positions)==1,positions)
    base,size,offset = [int(n,0) for n in positions[0]]
    require(offset+size<=len(image) and offset%4==0 and base%4==0,exe)
    syms = run("llvm-objdump","--syms",exe)
    asm = run("llvm-objdump","-d","--demangle",exe)
    (exe.parent/"linked.s").write_text(asm)
    addresses = {}
    for name in re.findall(r"^.*\s(_(?:dense|tagged|triple|middle|last)_\w+)$",syms,re.M):
        loc = re.findall(rf"^([a-f0-9]+)\s+l\s+F __TEXT,__text (?:\.hidden )?{name}$",syms,re.M)
        require(len(loc)==1 and name not in addresses,name)
        addresses[name]=int(loc[0],16)
    listing = {int(pc,16):int(word,16) for pc,word in
               re.findall(r"^ *([0-9a-f]+):\s+([a-f0-9]{8})\s",asm,re.M)}
    spans = []

    calls = {s+suffix:(s,"_"+s+"_"+label) for s in SHAPES for suffix,label in
             (("","entry"),("_direct_call","twice_walk"),("_offset_call","offset_entry"),
              ("_straight_call","offset_walk"))}

    def read(name,n):
        if name in calls:
            shape,edge = calls[name]
            arg = "u32" if shape=="dense" else "compare::record_slots::"+HOST[shape][0]
            start = f"<compare::execute::<{arg}>>:"
            require(asm.count(start)==1,start)
            caller = asm.split(start)[1].split("\n\n",1)[0]
            sites = re.findall(rf"^ *([a-f0-9]+):\s+[a-f0-9]+\s+bl\s+0x[0-9a-f]+ <{edge}>$",caller,re.M)
            require(len(sites)==1 and len(re.findall(rf"\bbl\s+0x[0-9a-f]+ <{edge}>$",asm,re.M))==1, (start,sites))
            require(all(f"<_{shape}_{arm}>" in caller for arm in ("control","pair")),("missing Rust control",name))
            start = int(sites[0],16)
        else:
            start=addresses["_"+name]
        end=start+4*n
        require(start%4==0 and base<=start<end<=base+size,name)
        require(all(end<=a or b<=start for a,b in spans),name)
        spans.append((start,end))
        words = list(struct.unpack_from(f"<{n}I",image,offset+start-base))
        require(words==[listing[p] for p in range(start,end,4)],name)
        return start, words
    return read, addresses["_tagged_twice_walk"]


def imports():
    return ["import Body"+key.title() for key in SHAPES]


def wrong_offsets(w,images):
    # One wrong field, one wrong second lane, one wrong loop stride.
    # Re-run the very same tactic and require an arithmetic obligation.
    proof=w/"proof"
    old,words=images["middle_twice"],images["middle_offset"]
    require([words[i] for i in (12,25,26)]==[0xb9000449,0xb9001049,0x91006042],words)
    for name,index,delta in (("FirstLane",12,1024),("SecondLane",25,-1024),
                             ("NextPair",26,-(12<<10)),("Swapped",12,3<<10)):
        other=words.copy()
        other[index]+=delta
        if name=="Swapped":
            other[25]-=delta
        lines=["import Offsets","open ArmBlock ArmBlock.Values","set_option maxRecDepth 8192",
               "set_option maxHeartbeats 8000000",*pair_proof(old,other,4)]
        (proof/(name+".lean")).write_text("\n".join(lines)+"\n")
        try:
            compile_lean(proof,name)
        except ValueError:
            log=(proof/(name+".log")).read_text()
            require(log.startswith(f"{name}.lean:6:2: error: omega could not prove") and
                    "heartbeat" not in log and "timeout" not in log,log[:250])
        else:
            raise ValueError(("wrong displacement accepted",name,index))


def pair_proof(old,new,bias):
    return [f"theorem pairProof : Certifies {old} {new} := by",
            f"  carry_offsets (offsets {6+int(bias!=0)} 6 [(0,0),(1,1),(4,4),(6,6),(9,9),(11,11)] [] [9] "
            f"[(2,2,{bias})]) within 90"]


def checked_bodies(root, images, views):
    # Same-build reuse only. Each representation has its own proof.
    # Relinking rechecks the concrete terms, entries and caller edges.
    proof=root/"proof"
    for shape in SHAPES:
        inputs=proof_inputs(proof)
        offset = int(HOST[shape][1][0]!="pc")
        full = [images[shape+"_"+name] for name in BODIES]
        other,flags,recover,actual = [body[offset:] for body in full]
        lines = ["import Offsets","import Physical","open ArmBlock ArmBlock.Values PCs.Machine",
                 "set_option maxRecDepth 8192","set_option maxHeartbeats 8000000"]
        lines.extend([
            f"namespace {shape}",
            *statements(root,shape,views[shape]),
            f"def requestedSingle : Words := {full[0]}",
            f"def requested : Words := {full[-1]}",
            f"theorem seed : matchesPlan lane {other} ⟨false,false,false,false⟩ := by",
            "  exact ⟨by rfl,by rfl,by decide +kernel⟩",
            f"theorem route : WritesField lane {flags} :=",
            "  (writesField seed).move (by decide +kernel) (by decide +kernel)",
            f"theorem recover : Certifies {flags} {recover} := by",
            "  carry_values (loop 6 6 [(0,0),(1,1),(2,2),(4,4),(6,6),(9,9),(11,11)] [] [9]) within 40",
            f"theorem unfoldLoop : Certifies {recover} {actual} := by",
            "  carry_values (loop 6 6 [(0,0),(1,1),(2,2),(4,4),(6,6),(9,9),(11,11)] [] [9]) within 72",
            f"theorem scheduled : WritesField lane {actual} :=",
            "  (route.rename recover (by decide +kernel)).rename unfoldLoop (by decide +kernel)",
            "theorem selected : WritesField lane requested 0 :=",
            "  enter scheduled (by decide +kernel) (by decide +kernel)",
            f"def requestedOffset : Words := {images[shape+'_offset']}",
            *pair_proof(full[-1],images[shape+"_offset"],4*HOST[shape][1].index("pc")),
            "theorem shifted : WritesField lane requestedOffset 0 :=",
            "  selected.rename pairProof (by decide +kernel)",
            "theorem plain : WritesField lane requestedSingle 0 :=",
            "  enter (writesField seed) (by decide +kernel) (by decide +kernel)",
        ])
        name = "Body"+shape.title()
        lines.extend(["#print axioms selected","#print axioms shifted",f"end {shape}"])
        (proof/(name+".lean")).write_text("\n".join(lines)+"\n")
        compile_lean(proof,name,{shape+".selected":AXIOMS,shape+".shifted":AXIOMS})
        current=proof_inputs(proof)
        for ext in (".lean",".olean"):
            current.pop(proof/(name+ext))
        require(current==inputs,"changed body proof input")

    # A tagged proof cannot be imported as a dense-store implementation
    # even when every register and the logical question are the same.
    source = [*imports(),"open PCs.Machine",
              f"example : WritesField dense.lane {images['dense_twice']} 0 := tagged.selected"]
    (proof/"Stale.lean").write_text("\n".join(source)+"\n")
    compile_lean(proof,"Stale",rejection=f"Stale.lean:{len(source)}:")


def schedules(read,shape,images,target,i,lines,claims):
    # Two calls into each *same* physical body. Keep branch geometry
    # comparable and require exact targets even for equivalent images.
    d,[db,_] = read(shape+"_direct_call",2)
    c,[bl,_] = read(shape+"_offset_call",2)
    e,[op] = read(shape+"_offset_entry",1)
    s,[sb,_] = read(shape+"_straight_call",2)
    p,words = read(shape+"_offset_walk",len(images[shape+"_offset"]))
    require(words==images[shape+"_offset"] and p%64==target%64 and (e>p)==bool(i),shape)
    print(shape,"direct/offset/entry/straight/body",*(hex(x) for x in (d,c,e,s,p)),flush=True)
    lines.extend([f"def shiftedBody : Words := {words}",
                  "example : shiftedBody = requestedOffset := rfl",
                  f"theorem viaOffset : Called lane shiftedBody {c} {bl} {e} {op} {p} :=",
                  "  called (install shifted (by unfold Fits; decide +kernel)",
                  "    (by unfold Tail; decide +kernel) (by decide +kernel))",
                  "    (by unfold Reaches; decide +kernel) (by unfold Segments; decide +kernel)",
                  f"theorem placedOffset : PlacedCall placement revision prior extra shiftedBody {c} {bl} {e} {op} {p} :=",
                  "  ⟨layoutOK, by decide, viaOffset⟩",
                  f"example : ¬ Tail {e} {op} {target} := by unfold Tail; decide +kernel",
                  "#print axioms placedOffset"])
    claims[shape+".placedOffset"]=AXIOMS
    for name,body,proof,call,word,dest,wrong in (
            ("Old","body","selected",d,db,target,p),("New","shiftedBody","shifted",s,sb,p,target)):
        args = f"{body} {call} {word} {dest}"
        lines.extend([f"theorem direct{name} : Direct lane {args} :=",
                      f"  direct {proof} (by unfold Fits; decide +kernel)",
                      "    (by unfold Reaches; decide +kernel) (by decide +kernel) (by decide +kernel)",
                      f"theorem site{name} : PlacedDirect placement revision prior extra {args} :=",
                      f"  ⟨layoutOK, by decide, direct{name}⟩",
                      f"theorem live{name} : ∀ n, n ≤ 3 → PCs.Machine.invoke {call} {word} (Test.initial n) =",
                      f"    some ({dest}, (Test.initial n).set 30 ({call}+4)) ∧",
                      f"    Delivered lane {body} {call} {dest} (Test.window n) (Test.env {dest})",
                      f"      ((Test.initial n).set 30 ({call}+4)) Test.heap ⟨{call},8⟩ :=",
                      f"  Test.exampleDirect (f := lane) (target := {dest}) (call := {call})",
                      f"    (by decide) (by decide) (by decide) direct{name}",
                      f"example : ¬ Reaches {call} {word} {wrong} := by unfold Reaches; decide +kernel",
                      f"example : ¬ Reaches {call} {word-2**31} {dest} := by unfold Reaches; decide +kernel",
                      f"#print axioms site{name}",f"#print axioms live{name}"])
        for claim in ("site","live"):
            claims[shape+"."+claim+name]=AXIOMS


def prove(root,exe,i,images,views,inputs,bypass=False):
    proof = root/"proof"
    read,read_tagged = read_text(exe)
    lines = [*imports(), "open ArmBlock PCs.Machine", "set_option maxRecDepth 8192"]
    claims = {}
    controls=rust_words(root/"record_control.o",tuple(k+end for k in SHAPES for end in ("_control","_pair")))
    for shape in SHAPES:
        base,twice = images[shape+"_walk"],images[shape+"_twice"]
        symbol=shape+"_control"
        expected=[int(word,16) for word in controls[symbol]]
        loc,matched=read(symbol,len(expected))
        # Keep the supplied widths, byte loads, typed record step and
        # result slot. An internalized Rust implementation can lose all
        # but the actual loads even with inline(never).
        column=HOST[shape][1].index("pc")
        ops=((0x9100004b+(column<<12),0xb800c568,0x386c688c) if column else
             (0xb8000448 | (views[shape]["size"] << 12),0x386b688b))
        require(matched==expected and matched[0]==0x710400bf and all(op in matched for op in ops)
                and matched[-3:]==[0xf90000c8,0x52800000,0xd65f03c0],
                ("Rust ABI changed",shape,hex(loc)))
        pair=[int(word,16) for word in controls[shape+"_pair"]]
        _,linked_pair=read(shape+"_pair",len(pair))
        # Two table lookups, both stores, minimum trip count and slot
        # return are distinct from the single-step object above.
        ops=((0x386b688b,0xb900004b+(column<<10),0xb900004c+((3+column)<<10),0x91006042)
             if column else (0x386d688d,0xb900004b,0xb900016c))
        require(pair==linked_pair and pair[0]==0x710400bf and all(op in pair for op in
                (0x9ac96d09,0x386c688c,*ops)) and
                pair[-3:]==[0xf90000cd,0x52800000,0xd65f03c0],"Rust pair control changed")
        call,[bl,continuation] = read(shape,2)
        pc,[op] = read(shape+"_entry",1)
        target,actual = read(shape+"_twice_walk",len(twice))
        alt,other = read(shape+"_walk_walk",len(base))
        require(actual == twice and other == base and target%64==32*(i^(shape=="dense")),shape)
        require((pc>target)==bool(i),shape)
        print(shape,hex(call),hex(bl),hex(continuation),hex(pc),hex(op),hex(target),len(actual)*4,"bytes",flush=True)
        lines.extend([f"namespace {shape}",
                      f"def single : Words := {other}",
                      f"def body : Words := {actual}",
                      f"example : placement = {lean_data(views[shape])} := rfl",
                      "example : requestedSingle = single := rfl",
                      "example : requested = body := rfl"])
        if not bypass:
            schedules(read,shape,images,target,i,lines,claims)
        if bypass and shape=="middle":
            lines.extend([f"example : ¬ Tail {pc} {op} {target} := by unfold Tail; decide +kernel",
                          f"example : Tail {pc} {op} {target+4} := by unfold Tail; decide +kernel"])
        elif bypass and shape=="dense":
            # Same symbol and signature at the caller. The entry branch
            # reaches the strided body, so its demand must be false.
            dest = read_tagged
            lines.extend([f"example : ¬ Tail {pc} {op} {target} := by unfold Tail; decide +kernel",
                          f"example : Tail {pc} {op} {dest} := by unfold Tail; decide +kernel"])
        elif bypass and shape=="tagged":
            lines.extend([f"example : ¬ Tail {pc} {op} {target} := by unfold Tail; decide +kernel",
                          f"theorem fallback : Installed lane single {pc} {op} {alt} :=",
                          "  install plain (by unfold Fits; decide +kernel)",
                          "    (by unfold Tail; decide +kernel) (by decide +kernel)",
                          "#print axioms fallback"])
            claims[shape+".fallback"]=AXIOMS
        else:
            lines.extend([f"theorem installed : Installed lane body {pc} {op} {target} :=",
                          "  install selected (by unfold Fits; decide +kernel)",
                          "    (by unfold Tail; decide +kernel) (by decide +kernel)",
                          f"theorem actualCall : Called lane body {call} {bl} {pc} {op} {target} :=",
                          "  called installed (by unfold Reaches; decide +kernel) (by unfold Segments; decide +kernel)",
                          f"example : ¬ Reaches {call} {bl} {target} := by unfold Reaches; decide +kernel",
                          f"theorem witness : ∀ n, n ≤ 3 → PCs.Machine.invoke {call} {bl} (Test.initial n) =",
                          f"    some ({pc}, (Test.initial n).set 30 ({call}+4)) ∧",
                          f"    Fulfilled lane body {pc} {op} {target} (Test.window n) (Test.env {target})",
                          f"      ((Test.initial n).set 30 ({call}+4)) Test.heap ⟨{call},8⟩ :=",
                          f"  Test.exampleCall (f := lane) (pc := {pc})",
                          f"  (call := {call}) (target := {target}) (by decide) (by decide) (by decide)",
                          "  (by decide) actualCall",
                          f"theorem boundCall : PlacedCall placement revision prior extra body {call} {bl} {pc} {op} {target} :=",
                          "  ⟨layoutOK, by decide, actualCall⟩",
                          "#print axioms installed","#print axioms actualCall","#print axioms witness",
                          "#print axioms boundCall"])
            claims[shape+".installed"]=AXIOMS
            claims[shape+".actualCall"]=AXIOMS
            claims[shape+".witness"]=AXIOMS
            claims[shape+".boundCall"]=AXIOMS
        wrong = "dense" if shape=="tagged" else "tagged"
        lines.extend([f"example : ¬ matchesPlan Field.{wrong} single ⟨false,false,false,false⟩ := by",
                      "  intro h; have := h.2.1; contradiction",
                      f"end {shape}"])
    unchanged(proof,inputs)
    (proof/"Plans.lean").write_text("\n".join(lines)+"\n")
    compile_lean(proof,"Plans",claims)
    shutil.copy(proof/"Plans.lean",exe.parent)
    unchanged(proof,inputs)


def setup(w,trial):
    w.mkdir()
    for name in ("Cargo.toml","Cargo.lock","decode.rs","layout.bin"):
        shutil.copy(trial/name,w)
    shutil.copy(HERE.parent/"walk.rs",w)
    for name in ("record_slots.rs","record_control.rs"):
        shutil.copy(HERE/name,w)
    queried = images(w)
    run("rustc","+1.99.1","--edition=2024","--crate-type=lib","--emit=obj","-Copt-level=3",
        "-Cpanic=abort","-Ctarget-cpu=native",w/"record_control.rs","-o",w/"record_control.o")
    shutil.copy(HERE/"records.rs",w/"main.rs")
    return queried


def types(w):
    # Ask rustc to check each wrong private signature, without linking.
    # Confirm the unmodified declaration has passed before changing it.
    original = (w/"main.rs").read_text()
    run("cargo","+1.99.1","check","--offline","--bin","compare","--target-dir",w/"target",
        "--manifest-path",w/"Cargo.toml")
    libs = list((w/"target/debug/deps").glob("libibex_bc-*.rmeta"))
    require(len(libs)==1,libs)
    for shape,other in zip(SHAPES,SHAPES[1:]+SHAPES[:1]):
        name = shape+"_entry"
        wrong = HOST[other][0]
        src = w/"Mismatch.rs"
        src.write_text(original+f"\nconst _: Entry<{wrong}> = {name};\n")
        # Check the negative variant against the same crate dependency.
        check = subprocess.run(["rustc","+1.99.1","--edition=2024","--emit=metadata",src,
                "-L","dependency="+str(libs[0].parent),"--extern","ibex_bc="+str(libs[0])],
                cwd=w,text=True,capture_output=True)
        require(check.returncode==1 and check.stderr.count("error[E")==1 and
                "error[E0308]" in check.stderr and f"Entry<{wrong}> = {name}" in check.stderr,check.stderr)
        (w/(name+".refusal")).write_text(check.stderr)


def wrong_caller(w,trial):
    # Test the real typed quotation and its object separately. Keep the
    # clean build directory pristine while testing a stale pair.
    bad = w/"observer"
    bad.mkdir()
    shutil.copy(trial/"decode.lsrk",bad)
    src = (trial/"observe.lsrk").read_text()
    changed = replace(src,"if result.status == 0 and result.count > 0:","if result.written > 0:")
    changed = replace(changed,"pcs[result.count - 1]","pcs[result.written - 1]")
    (bad/"observe.lsrk").write_text(changed)
    altered = query(bad/"observe.lsrk",DECODER)
    proof = w/"proof"
    for suffix in (".lean",".olean"):
        shutil.copy(proof/("Question"+suffix),bad)
    inputs=proof_inputs(bad)
    (bad/"Question.lean").write_text(altered)
    try:
        unchanged(bad,inputs)
    except ValueError as err:
        require(err.args==( ("changed proof inputs",["Question.lean"]), ),err)
    else:
        raise ValueError("stale observer accepted")
    # A fresh name forces elaboration alongside the unchanged contract.
    code = "import FieldCases\n"+renamed(altered,"Unpublished")+"""
open PCs PCs.Machine PCs.Machine.Test
def observe (f : Laser.Edit.K.Product.Service) := (f (projected heap) views
  (pull Field.tagged slots heap)).map (fun o => o.values)
example : observe Quoted.closed1 = some [4294967296] ∧
    observe Unpublished.closed1 = some [1] := by decide +kernel
"""
    (proof/"Failure.lean").write_text(code)
    compile_lean(proof,"Failure")


def wrong_entry(w,images):
    # Challenge this particular selected image. The alternate layouts
    # share the entire suffix, including both indexed stores.
    proof=w/"proof"
    word,*body=images["middle_twice"]
    require(body==images["triple_twice"],"unexpected body")
    lines=[*imports(),"open PCs.Machine ArmBlock","set_option maxRecDepth 8192",
           f"def suffixWords : Words := {body}",
           "example : starts middle.lane middle.requested suffixWords = true := by decide +kernel",
           "example : ¬ Layout middle.placement middle.revision last.prior last.extra := by unfold Layout; decide +kernel",
           "example : ¬ Layout middle.placement middle.revision [\"origin\"] [\"tag\"] := by unfold Layout; decide +kernel"]
    # Missing, wrong displacement, wrong width, wrong root, extra
    # adjustment and a store before the adjustment respectively.
    for prefix in ([],[images["last_twice"][0]],[word-2**31],[word+32],[word,word],[0xb9000049,word]):
        lines.append(f"example : starts middle.lane {prefix+body} suffixWords = false := by decide +kernel")
    (proof/"Prefixes.lean").write_text("\n".join(lines)+"\n")
    compile_lean(proof,"Prefixes")


def wrong_stride(w,images):
    # Replace exactly one post-indexed store at a time. Require rejection
    # by the same register transfer used in the positive proof.
    proof=w/"proof"
    for shape in SHAPES:
        wrong = "triple" if shape=="tagged" else "tagged"
        offset = int(HOST[shape][1][0]!="pc")
        actual,other = images[shape+"_twice"][offset:],images[wrong+"_twice"]
        diffs = [i for i,(x,y) in enumerate(zip(actual,other)) if x!=y]
        require(len(actual)==len(other) and diffs==[12,25],diffs)
        for index in diffs:
            body = actual.copy()
            body[index]=other[index]
            name=f"Stride{shape}{index}"
            code = ("import CarryValues\nopen ArmBlock ArmBlock.Values\n"
                    "set_option maxRecDepth 8192\nset_option maxHeartbeats 4000000\n"
                    f"theorem changed : Certifies {images[shape+'_recover'][offset:]} {body} := by\n"
                    "  carry_values (loop 6 6 [(0,0),(1,1),(2,2),(4,4),(6,6),(9,9),(11,11)] [] [9]) within 72\n")
            (proof/(name+".lean")).write_text(code)
            try:
                compile_lean(proof,name)
            except ValueError:
                log=(proof/(name+".log")).read_text()
                require(log.startswith(f"{name}.lean:6:") and "error: unsolved goals" in log
                        and "heartbeat" not in log and "timeout" not in log and ".r 2 +" in log
                        and all(f"+ {4*len(HOST[s][1])}" in log for s in (shape,wrong)),log[:250])
            else:
                raise ValueError(("wrong stride accepted",shape,index))


def save_rotations(root):
    # Preserve the actual initial order and all samples in a rotation
    # block. The arms move left by one after each complete round.
    blocks={}
    with (root/"fields.csv").open() as stream:
        for link,process,case,block,r,arm,time in csv.reader(stream):
            blocks.setdefault((link,process,case,block),[]).append((int(r),arm,time))
    with (root/"placements.csv").open("w") as stream:
        out=csv.writer(stream,lineterminator="\n")
        for key,values in blocks.items():
            order=[arm for r,arm,_ in values if r==0]
            n=len(order)
            require(n==10 and len(set(order))==n and len(values)==n*n,key)
            for i,(r,arm,_) in enumerate(values):
                require(r==i//n and arm==order[(r+i)%n],(key,r,arm))
            out.writerow([*key," ".join(order),*(time for _,_,time in values)])
    with (root/"fields.csv").open() as raw, (root/"placements.csv").open() as compact:
        require(list(csv.reader(raw))==list(rotations(compact)), "changed paired samples")


def rotations(stream):
    for row in csv.reader(stream):
        if len(row)==7:
            yield row
            continue
        require(len(row) in (54,69,105),"incomplete block")
        order=row[4].split()
        n=len(order)
        require(n in (7,8,10) and len(row)==5+n*n and len(set(order))==n,"invalid rotation")
        for i,value in enumerate(row[5:]):
            yield [*row[:4],str(i//n),order[(i//n+i)%n],value]


def summarize_fields(path):
    # Bootstrap complete rotation blocks or whole processes within one image.
    data = {}
    with path.open() as stream:
        for link,run_no,case,block,r,arm,ns in rotations(stream):
            batch=data.setdefault((link,case),{}).setdefault(arm,{})
            key=(int(run_no),int(block),int(r))
            require(key not in batch and float(ns)>0,(case,key,arm))
            batch[key]=float(ns)
    arms=data["0","mini-react-runtime-full-dense-entry"]
    legacy = "twice" not in arms
    crossed = "straight" in arms
    shapes = SHAPES[:2] if legacy else SHAPES if "pad" in arms or crossed else SHAPES[:3]
    expected={f"{app}-{mode}-{kind}-{part}" for app in ("mini-react-runtime","sloppy-react-dashboard")
              for mode,part in (("full","entry"),("full","use"),("half","entry")) for kind in shapes}
    require(set(data)=={(i,c) for i in ("0","1") for c in expected},set(data))
    controls=("native","matched","typed","k2") if legacy else ("native","twice","matched","pair","typed","k2")
    if "pad" in arms:
        controls+=("pad",)
    if crossed:
        controls+=("direct","offset","straight")
    runs=3 if legacy else 5
    rounds=len(controls)+1
    rng = random.Random(182 if legacy else 183)
    estimates={}
    for key,arms in sorted(data.items()):
        require(set(arms)=={"k",*controls} and all(
            set(values)=={(k,b,r) for k in range(runs) for b in (1,2) for r in range(rounds)}
            for values in arms.values()),key)
        for selected in (("k","direct","offset","straight") if crossed else ("k",)):
            results=compare(selected,arms,controls,legacy,runs,rounds,rng)
            estimates[key,selected]=results
            print(*key,*([selected] if crossed else []),
                  *(f"{arm} {m:.1f} [{lo:.1f},{hi:.1f}]" for arm,(m,lo,hi) in results.items()))
    if crossed:
        resolutions(expected,estimates)


def resolutions(cases,estimates):
    # Two links must independently clear both the fixed threshold
    # and the same-body noise control, before rounding for display.
    for case in sorted(cases):
        for selected,controls in (("k",()),("direct",("k",)),("offset",("k",)),
                                  ("straight",("direct","offset","k"))):
            for arm in (*controls,"native","twice","matched","pair"):
                signs=[]
                for link in ("0","1"):
                    key=link,case
                    floor=max(2,abs(estimates[key,"k"]["k2"][0]))
                    m,lo,hi=estimates[key,selected][arm]
                    signs.append(1 if lo>0 and m>floor else -1 if hi<0 and m < -floor else 0)
                if signs[0] and signs[0]==signs[1]:
                    print("resolved",case,selected,"slower" if signs[0]>0 else "faster",arm)


def compare(selected,arms,controls,legacy,runs,rounds,rng):
    results={}
    for arm in ("k",*controls):
        if arm==selected:
            continue
        def sample(k,b):
            return [100*(arms[selected][k,b,r]/arms[arm][k,b,r]-1) for r in range(rounds)]
        # Retain the historical six-block statistic for data/fields.csv.
        # For the new trial resample both blocks of each process together.
        groups=([sample(k,b) for k in range(runs) for b in (1,2)] if legacy else
                [sample(k,1)+sample(k,2) for k in range(runs)])
        # Preserve the seeded draws. Five processes have just 126
        # unordered resamples, so avoid repeatedly sorting identical data.
        cache={}
        def draw():
            ids=tuple(sorted(rng.choices(range(len(groups)),k=len(groups))))
            if ids not in cache:
                cache[ids]=median(sum((groups[i] for i in ids),[]))
            return cache[ids]
        draws=sorted(draw() for _ in range(4000))
        results[arm]=(median(sum(groups,[])),draws[99],draws[3899])
    return results


def check_sources(root,trial):
    paths = [trial/x for x in ("layout.bin","decode.lsrk","observe.lsrk")]
    paths.extend(p for p in root.iterdir() if p.suffix in (".lsrk",".lsrm",".rs",".bin",".o")
                 and p.name!="Mismatch.rs")
    paths.extend(root/k/"walk.lsrk" for k in SHAPES)
    return {p:hashlib.sha256(p.read_bytes()).digest() for p in paths}


def fields(w,trial):
    queries,views = setup(w,trial)
    sources = check_sources(w,trial)
    proof = w/"proof"
    replay(proof,trial,w/"walk.lsrk")
    shutil.copy(HERE/"Embed.lean",proof)
    compile_lean(proof,"Embed",{"ArmBlock.ByteAccess.liftRun":AXIOMS})
    for name,claim in [("FieldTrace","writesField addresses"),("Entrance","enter padded"),
                       ("ObserveField","direct called install untouched"),
                       ("FieldCases","Test.usable Test.exampleDirect Test.exampleCall")]:
        shutil.copy(HERE/(name+".lean"),proof)
        compile_lean(proof,name,{"PCs.Machine."+step:AXIOMS for step in claim.split()})
    shutil.copy(HERE/"Physical.lean",proof)
    compile_lean(proof,"Physical",{"PCs.Machine.preserveColumn":"[propext, Quot.sound]"})
    shutil.copy(ENTRY/"Offsets.lean",proof)
    compile_lean(proof,"Offsets")
    types(w)
    refusals(w,views,queries)
    wrong_caller(w,trial)
    wrong_stride(w,queries)
    checked_bodies(w,queries,views)
    wrong_entry(w,queries)
    wrong_offsets(w,queries)
    inputs = proof_inputs(proof)
    bad = build(w,w/"bypass",queries,1,True)
    prove(w,bad,1,queries,views,inputs,True)
    apps = [trial/"mini-react-runtime.ibc",trial/"sloppy-react-dashboard.ibc"]
    with (w/"fields.csv").open("w") as stream:
        for i in range(2):
            d = w/("run"+str(i))
            exe = build(w,d,queries,i)
            digest = hashlib.sha256(exe.read_bytes()).hexdigest()
            prove(w,exe,i,queries,views,inputs)
            require(hashlib.sha256(exe.read_bytes()).hexdigest()==digest,"image changed")
            (d/"checked.txt").write_text(digest+"\n")
            for j in range(5):
                require(hashlib.sha256(exe.read_bytes()).hexdigest()==digest,"image changed")
                unchanged(proof,inputs)
                require(sources==check_sources(w,trial),"host or K input changed")
                samples=d/f"samples{j}.csv"
                timing=d/f"time{j}.txt"
                seed=1850+10*i+j
                with samples.open("w") as out, timing.open("w") as err:
                    subprocess.run(["/usr/bin/time","-l",exe,str(seed),*apps],stdout=out,stderr=err,check=True)
                print(timing.read_text().split("page reclaims")[0],flush=True)
                for line in samples.read_text().splitlines():
                    print(i,j,line,sep=",",file=stream)
    save_rotations(w)
    summarize_fields(w/"placements.csv")
