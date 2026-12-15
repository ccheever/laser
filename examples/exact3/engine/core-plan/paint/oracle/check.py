"""Run from paint/. All intermediate files including mutated sources go in scratch."""
import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys, tempfile
from pathlib import Path

root = Path.cwd()
# Direct rustc links must contain machine code even with Apple's system linker.
os.environ["CARGO_PROFILE_RELEASE_LTO"]="false"
if sys.platform=="darwin" and not os.getenv("SDKROOT"):
    sdk=Path(subprocess.check_output(["xcrun","--sdk","macosx","--show-sdk-path"],text=True).strip())
    # Prefer the compatible 26.x SDK when Xcode also provides a 27.x SDK.
    versions=sorted(sdk.parent.glob("MacOSX26.*.sdk"))
    os.environ["SDKROOT"]=str(versions[-1] if versions else sdk)
# A clean checkout may only have the shared compiler and reference pins.
if not os.environ.get("CARGO_TARGET_DIR"):
    os.environ["CARGO_TARGET_DIR"]=tempfile.mkdtemp(prefix="cp_paint_target_")
os.environ.setdefault("CARGO_BUILD_JOBS","2")
os.environ.setdefault("LASER_CACHE_DIR",str(Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"laser-cache"))
target = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
target.mkdir(parents=True, exist_ok=True)
work = Path(tempfile.mkdtemp(prefix="cp_paint_", dir=target))
os.environ["TMPDIR"] = str(work)
laser = os.environ["LASER"]
mode = sys.argv[1] if len(sys.argv)>1 else "all"
focus=os.getenv("PAINT_FOCUS") if "KMUTATE_ROOT" in os.environ else None
vectors = (root/"oracle/vectors.tsv").read_text()
pin = Path(os.getenv("KPORT","."))/"compiler-pin"
def commit(tree):
    return subprocess.check_output(["git","-C",tree,"rev-parse","HEAD"],text=True).strip()

rust = Path(os.environ.get("RUST_TREE",os.environ.get("EXACT3_BASE","."))).resolve()
report = dict(host=platform.platform(), rust_pin=os.getenv("EXACT3_PIN") or (commit(rust) if mode!="replay" else None),
              laser_pin=os.getenv("K_PIN") or os.getenv("LASER_PIN") or (pin.read_text().strip() if pin.exists() else commit(Path(laser).resolve().parent)),
              laser_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
              release_lto=os.environ["CARGO_PROFILE_RELEASE_LTO"], rustc=subprocess.check_output(["rustc","--version"],text=True).strip(),
              rungs={"1":[],"2":[],"3":[]})

def run(rung,*cmd,cwd=work,refuse=False,**info):
    args=list(map(str,cmd))
    r=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    label=shlex.join(args).replace(os.environ["CARGO_TARGET_DIR"],str(target))
    for path,name in [(work,"BUILD"),(root,"PAINT"),(laser,"LASER"),(target,"CARGO_TARGET_DIR"),(rust,"RUST_TREE")]:
        label=label.replace(str(path),"$"+name)
    rec=dict(command=label,exit=r.returncode,**info)
    if args[0]=="./harvest":
        rec["vectors"]=len(r.stdout.splitlines())
        if not rec["vectors"]: raise ValueError("empty Rust harvester output")
    if args[0]=="node":
        rec["passed"]=int(re.search(r"(\d+) wasm tests passed",r.stdout)[1]) if not r.returncode else 0
    report["rungs"][str(rung)].append(rec)
    lean=re.search(r'(\d+)/(\d+) sites Lean-certified',r.stdout)
    if lean:
        rec.update(approved=int(lean[1]),residual=int(lean[2])-int(lean[1]))
    tests=re.search(r'(\d+)/(\d+) passed',r.stdout)
    if tests:
        rec.update(passed=int(tests[1]),tests=int(tests[2]))
    if not refuse and not r.returncode:
        if args[:2]==[laser,"test"] and (not tests or not rec["passed"] or rec["passed"]!=rec["tests"]):
            raise ValueError("empty or incomplete test report "+label)
        if args[0]=="node" and not (rec["passed"]==rec["count"]>0):
            raise ValueError("empty or incomplete wasm run")
        if args[:2]==[laser,"verify"] and (not lean or not int(lean[2])):
            raise ValueError("missing Lean report")
    if refuse:
        rec["refused"]=bool(r.returncode and tests and int(tests[1])<int(tests[2]))
    if (not refuse and r.returncode) or (refuse and not rec["refused"]):
        print(r.stdout[:1200],r.stdout[-1300:])
        raise RuntimeError(label)
    print(label[:90],r.returncode,flush=True)
    return r.stdout

def harness(record=False):
    log=run(2,"cargo","build","--offline","--locked","--release","-p","exact-core-plan","--message-format=json",cwd=rust)
    paths=[Path(f) for line in log.splitlines() if line.startswith("{")
           for f in json.loads(line).get("filenames",[]) if f.endswith((".rlib",".so",".dylib"))]
    crate,=[f for f in paths if f.name.startswith("libexact_core_plan")]
    flags=["-Cpanic=abort","--extern",f"exact_core_plan={crate}",
           *sorted({f"-Ldependency={f.parent}" for f in paths})]
    for dep in ["exact_plan","exact_core","exact_core_eval"]:
        path,=[f for f in paths if f.name.startswith(f"lib{dep}-")]
        flags+=["--extern",f"{dep}={path}"]
    if mode=="bench":
        return bench(flags)
    run(2,"rustc","--edition=2021","-O",*flags,root/"oracle/main.rs","-o","harvest")
    data=run(2,"./harvest")
    if record:
        Path("oracle/vectors.tsv").write_text(data)
    elif data!=vectors:
        raise ValueError("the pinned vectors changed")
    else:
        from bypass import probe
        probe(root,work,rust,log,paths,flags,vectors,run,report["rungs"]["2"])
        os.environ["PAINT_ABI"]=str(work/"abi")
        run(2,"rustc","--edition=2021","-O","-Adead_code",*flags,root/"oracle/generate.rs",
            "-L","abi","-lstatic=cppaint","-o","generate")
        cases,invalid,scalars=map(int,run(2,"./generate",seed="0x5eed1234").split())
        report["rungs"]["2"][-1].update(cases=cases,invalid_utf8=invalid,unicode_scalars=scalars)
        if cases<1_000_000 or scalars<1_000_000: raise ValueError("short generation")


        run(2,"rustc","--edition=2021","-O","-Adead_code","-Cpanic=abort",root/"oracle/scaling.rs",
            "-L","abi","-lstatic=cppaint","-o","scaling")
        lines=run(2,"./scaling",samples_per_size=7).splitlines()
        keys="entries text baked reverse_rows register retain dynamic mounts".split()
        samples=[]
        for line in lines:
            values=list(map(int,line.split()))
            if len(values)!=len(keys): raise ValueError(line)
            samples.append(dict(zip(keys,values)))
        if not samples or samples[-1]["entries"]<8000: raise ValueError("short scaling run")
        report["rungs"]["2"][-1]["median_ns"]=samples

def bench(flags):
    os.environ["PAINT_ABI"]=str(work/"abi")
    run(2,"rustc","--edition=2021","-O","-Adead_code",*flags,root/"oracle/bench.rs",
        "-L","abi","-lstatic=cppaint","-o","bench")
    samples=[]
    for i in range(10):
        pair={}
        for arm in (["rust","k"] if i%2==0 else ["k","rust"]):
            if sys.platform=="darwin":
                text=run(2,"/usr/bin/time","-l","./bench",arm)
                ns,checksum=map(int,text.splitlines()[0].split())
                peak=int(re.search(r"(\d+)\s+maximum resident set size",text)[1])//1024
            else:
                ns,checksum=map(int,run(2,"time","-o","rss","-f","%M","./bench",arm).split())
                peak=int((work/"rss").read_text())
            pair[arm]=dict(ns=ns,peak_kib=peak,checksum=checksum)
        assert pair["k"]["checksum"]==pair["rust"]["checksum"]
        if i:
            samples.append(pair)
            print(pair)
    baseline=dict(workload="field lookup",repetitions=5000,host=report["host"],pairs=samples)
    Path("baseline.json").write_text(json.dumps(baseline,indent=2)+"\n")

def suite(focus=None):
    lines=[]
    for row in vectors.splitlines():
        kind,*a=row.split("\t")
        groups={"paint":("op","symbol","indexed"),"baked":("clear","table","mounted","forest"),"rows":("prepare",),
                "motion":("press","shadow","anim"),"paint_field":("field",)}
        if focus and kind not in groups[focus]: continue
        if kind=="prepare":
            unit,inputs,ok=a
            lines.append(f'cp_paint_check_prepare(unit: {unit}, inputs: b"{inputs}", expected: {ok})')
        elif kind=="forest":
            forest,key,expected=a
            lines.append(f"cp_paint_check_forest(forest: {forest}, key: {key}, expected: {expected})")
        elif kind=="mounted":
            key,written,guarded,exists,left,right=a
            lines.append(f"cp_paint_check_mounted(index: {key}, written: {written}, guarded: {guarded}, present: {exists}, a: {left}, b: {right})")
        elif kind=="clear":
            name,theme,answer=a
            text="".join(f"\\x{b:02x}" for b in bytes.fromhex(name))
            lines.append(f'cp_baked_scalar_clear(word: b"{text}", themed: {theme})=={answer}')
        elif kind=="table":
            decl,scalar,string,clear,answer=a
            lines.append(f"cp_baked_needs_table(declaration: {decl}, scalar: {scalar}, string: {string}, clear: {clear})=={answer}")
        elif kind=="indexed":
            i,j,index,equal=a
            lines.append(f"cp_paint_check_indexed(i: {i}, j: {j}, index: {index}, equal: {equal})")
        elif kind=="op":
            fields="code a b sub field tag x y mask".split()
            if len(fields)!=len(a): raise ValueError(row)
            args=", ".join(f"{key}: {value}" for key,value in zip(fields,a))
            lines.append(f"cp_paint_check_op({args})")
        elif kind=="symbol":
            k,r,c,expect=a
            lines.append(f"cp_paint_inputs_symbol(kind: {k}, rendering: {r}, count: {c})=={expect}")
        elif kind=="press":
            bits,alpha,scale=a
            lines.append(f'cp_press_opacity_active({bits})=={alpha} and cp_press_scale_active({bits})=={scale}')
        elif kind in ("shadow","anim"):
            data,other,equal,count,is_exit=a
            left,right=["".join(f"\\x{b:02x}" for b in bytes.fromhex(h)) for h in (data,other)]
            anim=str(kind=="anim").lower()
            lines.append(f'cp_paint_check_list(data: b"{left}", other: b"{right}", equal: {equal}, count: {count}, exit: {is_exit}, anim: {anim})')
        elif kind=="field":
            name,code,ok=a
            text="".join(f"\\x{b:02x}" for b in name.encode())
            lines.append(f'cp_field(b"{text}")=={code}')
            if code!="4294967295":
                lines.append(f'cp_paint_field_supports_open_scalar({int(code)&255})=={ok}')
        else:
            raise ValueError(row)
    private={"paint":["ops"],"baked":["baked"],"rows":["rows"],"motion":["lists"],"paint_field":[]}.get(focus,["lists","ops","baked","rows"])
    body="".join(Path(f"oracle/{name}.lsrk").read_text() for name in private)
    for i in range(0,len(lines),20):
        body+=f"\n@export_abi\npub fn test_cp_paint_{i}() -> bool:\n\tfacets no_gc, fuel\n"
        body+="".join("\tif not ("+s+"): return false\n" for s in lines[i:i+20])
        body+="\treturn true\n"
    return body

edits={"A1_initial":(' or word.eq_at(start,b"initial")',''),
       "A2_mount_end":("bindings[low]<nodes[base+1]","bindings[low]<=nodes[base+1]"),
       "A3_pivot_order":("(point*factor)*size","(point*size)*factor"),
       "A4_shadow_pair":("data.len-pos<5: return CP_PAINT_MISSING","data.len-pos<4: return CP_PAINT_MISSING"),
       "A5_translate_mask":("if (mask&4)!=0: n+=16","if (mask&4)!=0: n+=12"),
       "A6_hash_wrap":("*%0x7feb352d","*0x7feb352d"),
       "A7_warning_width":("for i in 0..<10:\n\t\tdecimal[i]","for i in 0..<9:\n\t\tdecimal[i]"),
       "A8_property_end":("size-props<16","size-props<15"),
       "A10_percent_cap":("return 0x7f7fffff","return 0x7f800000"),
       "A11_sift_limit":("while i<n/2:","while i+1<n/2:"),
       "A12_ordinal_order":("return rows[a+1]<rows[b+1]","return rows[b+1]<rows[a+1]"),
       "A13_placeholder_dark":("return ops[at+2]==ops[other+2]","return true"),
       "M1_open_opacity":("tag==0 or tag==8 or (tag>=13","tag==0 or (tag>=13"),
       "M3_anim_infinite":("data[props+12]>1","data[props+12]>2"),
       "M4_percent_swap":("y=cp_paint_percent(extent: height, bits: x)\n\t\tx=cp_paint_percent(extent: width, bits: x)","y=cp_paint_percent(extent: width, bits: x)\n\t\tx=cp_paint_percent(extent: height, bits: x)"),
       "M5_clear_x":("if tag<=1: x=0","if tag==0: x=0"),
       "M7_clear_empty":("if end==0: return true","if end==0: return false"),
       "M8_exit_anim_ord":("if ordinal==142: store[at+6]=1","if ordinal==111: store[at+6]=1"),
       "M9_prepare_sort":("return rows[a+5]<rows[b+5]","return rows[a+5]>rows[b+5]"),
       "single_slot":("if index.len<6 or index[0]==0 or index[0]>(index.len-2)/4 or index[1]>index[0]","if index.len<=6 or index[0]==0 or index[0]>(index.len-2)/4 or index[1]>index[0]"),
       "dynamic_open":("if dynamic and open and","if dynamic or open and"),
       "fallback_continue":("if status!=0: return status\n\t\tlet form=", "if true: return status\n\t\tlet form="),
       "short_table":("if table.len<2: return 2\n\ttable[0]=0","if false: return 2\n\ttable[0]=0"),
       "store_header":("store.len<1 or answer.len<1","store.len<=1 or answer.len<1"),
       "sort_node":("if rows[a]!=rows[b]: return rows[a]<rows[b]","if false: return rows[a]<rows[b]"),
       "no_winner":("if kept!=0: rows[3]=flags","if true: rows[3]=flags"),
       "parse_clear":("if data[0]==1: clear=true","if false: clear=true"),
       "role_field":("if field==3 or field==5 or field==6 or field==28 or field==29: return false","if field==3 and field==5 or field==6 or field==28 or field==29: return false"),
       "choice_span":("if kind==1 or kind==2:","if false:"),
       "reader_count":("if store[0]>(store.len-1)/12: return 1","if false: return 1"),
       "M2_shadow_inset":("data[pos]>1: return CP_PAINT_MISSING","data[pos]>2: return CP_PAINT_MISSING"),
       "M6_baked_overwrite":("if kind!=4: table[at+5]=value","if kind==0: table[at+5]=value"),
       "M10_choices_gap":("if index>next or index>=count","if index>=count"),
       "ease_exact":("data.len-pos<17","data.len-pos<=17"),
       "stop_extent":("if n>data.len-pos: return 0","if false: return 0"),
       "failed_stop":("start: pos)\n\t\tif pos==0: return 0","start: pos)\n\t\tif false: return 0"),
       "invalid_exit":("if cp_anim_list_entries(data)==CP_PAINT_MISSING: return false","if cp_anim_list_entries(data)==CP_PAINT_MISSING: return true"),
       "invalid_anim_eq":("if cp_anim_list_entries(a)==CP_PAINT_MISSING: return false","if cp_anim_list_entries(a)==CP_PAINT_MISSING: return true"),
       "shadow_tag":("if tag>1: return CP_PAINT_MISSING","if false: return CP_PAINT_MISSING"),
       "copy_end":("if at>dst.len: return 2","if at>=dst.len: return 2"),
       "copy_after_end":("if at>dst.len: return 2","if false: return 2"),
       "bad_shadow":("if cp_shadow_list_layers(a)==CP_PAINT_MISSING: return false","if cp_shadow_list_layers(a)==CP_PAINT_MISSING: return true"),
       "bad_shadow_eq":("if cp_shadow_list_layers(a)==CP_PAINT_MISSING: return false","if false: return false"),
       "op_length":("if op.len<6: return 1","if false: return 1"),
       "code_32":("if code>=32 or field>32","if code>32 or field>32"),
       "side_4":("or tag>10 or side>=4","or tag>10 or side>4"),
       "tint_role":("if tag==7: present=3","if false: present=3"),
       "transition":("if x!=0: slot=44","if true: slot=44"),
       "side_reset":("if op[5]==4:","if true:"),
       "side_buffer":("40+(op[0]>>8), present: 0, a: 0, b: 0): return false","40+(op[0]>>8), present: 0, a: 0, b: 0): return true"),
       "closed_choice":("if choices: return 1","if false: return 1"),
       "header":("if handles.len<5: return 2","if handles.len<=5: return 2"),
       "regional_ordinal":("registry.len==0 or ordinal>65535 or kind>2","registry.len==0 and ordinal>65535 or kind>2"),
       "prop":("prop>65535 or written>1 or flags>8191","prop>65535 and written>1 or flags>8191"),
       "flags":("prop>65535 or written>1 or flags>8191","prop>65535 or written>1 and flags>8191"),
       "form_clear":("string: raw==2","string: raw!=2"),
       "themed_clear":("if themed==2:","if true:"),
       "full_index":("op[7]=as_u32(side>>32)","op[7]=0"),
       "eq":("i!=5 and a[i]!=b[i]","a[i]!=b[i]"),
       "baked_cursor":("if dynamic: return 7","if dynamic: return 5"),
       "property":("kind==4 and rows[at+3]!=15","kind==4 and rows[at+3]==15"),
       "dispatch":("if not mounted: return 0","if mounted: return 0"),
       "link_request":("if metric and column: return 3","if metric and column: return 2"),
       "warning":("48+n%10","47+n%10"),
       "slot_epoch":("windows[at+1]!=as_u32(slot>>32)","windows[at+1]==as_u32(slot>>32)"),
       "fallback":("clears and declaration==1","clears and declaration==0"),
       "registration":("registry[at+3]=binding","registry[at+3]=0"),
       "raw_flags":("data[props+13]>1","data[props+13]>0"),
       "inline_percent":("ordinal==60 or ordinal==179 or ordinal==158","ordinal==60 or ordinal==158"),
       "different_payload":("if ops[at+j]!=ops[other+j]","if ops[at+j]==ops[other+j]"),
       "retire":("handles[3]==0 and handles[4]==1","handles[4]==1"),
       "skip_clear":("tag==1 or tag==2 or tag==6: continue","tag==2 or tag==6: continue"),
       "alias_order":("keys[at+3]==lo and result==CP_PAINT_MISSING","keys[at+3]==lo"),
       "dynamic_key":("store[base+1]!=written","store[base+1]!=0"),
       "collision":("if count==0: return 4","if count==0: return 1"),
       "inline":("if journal and field==13","if journal and field==14"),
       "theme":("if themed: return false","if themed: return true"),
       "guard":("select: 32768","select: 0"),
       "number_key":("table[at+4]==hi","table[at+4]==0"),
       "palette":("rendering!=2","rendering!=3"),
       "percent":("value)/100.0","value)/10.0"),
       "pivot":("point-half*size","point+half*size"),
       "tint":("tag=sub+1","tag=sub+2"),
       "opacity":("one-f32_from_bits(bits)>eps","one-f32_from_bits(bits)<eps"),
       "scale":("diff< -eps","diff> -eps"),
       "shadow":("inputs[1]=id","inputs[0]=id"),
       "stop":("mask>63","mask>=63"),
       "exit":("if exit: slot=4","if exit: slot=2"),
       "alias":('b"layout_transition"','b"Layout_transition"'),
       "open":("tag<=16","tag<16"), "side":("31|(1<<8)","31|(0<<8)")}

def linked(source):
    # Use the same complete provider functions as the lead join. Keep this
    # test separate because the lead can check a copy of just this group.
    provider=Path("../vendor/engine/core-eval")
    wire=(provider/"wire.lsrk").read_text()
    strings=(provider/"strings.lsrk").read_text()
    regions=Path("../links/regions.lsrk").read_text()
    parts=[source]
    for name in ("CE_BAD","CE_SPACE","CE_WIDTH"):
        line,=[v for v in (strings+wire).splitlines() if v.startswith("const "+name+":")]
        parts.append(line)
    parts.extend([wire[wire.index("pub fn ce_instruction("):wire.index("fn ce_failure(")],
                  Path("../bytecode/scan.lsrk").read_text(),
                  regions[regions.index("pub fn cp_links_forest_step("):regions.index("// Input facts")],
                  Path("oracle/linked.lsrk").read_text()])
    (work/"linked.lsrk").write_text("\n".join(parts))
    run(2,laser,"test","linked.lsrk")

def check(focus=focus):
    if mode not in ("all","linked","integrate","replay","bench","probe","differential"):
        raise ValueError(mode)
    snapshots=Path(os.environ.get("PAINT_SNAPSHOTS","../../../base/snapshot"))
    for file in sorted(Path("vendor/base").rglob("*")):
        if not file.is_file(): continue
        rel=Path(*file.parts[3:])
        candidates=sorted(s for s in snapshots.iterdir() if s.name.isdigit())
        matches=[s.name for s in candidates if (s/rel).is_file() and (s/rel).read_bytes()==file.read_bytes()]
        print(file,"matches",matches,flush=True)
        if not matches or matches[-1]!=candidates[-1].name: raise ValueError(f"stale base file {file}")
        report.setdefault("base",{})[str(file)]=matches
    base=Path("vendor/base/006/text.lsrk").read_text()
    # The same whole provider functions are selected by the lead join.
    provider=base[:base.index("// Case data")]
    for item in ("const BASE_FLAGS:", "const BASE_PAGES:", "fn base_flags(", "pub fn base_whitespace("):
        start=base.index(item)
        end=base.index("\n" if item.startswith("const") else "\n\n",start)
        provider+=base[start:end]+"\n"
    schema=Path(os.getenv("PAINT_TYPES","../types.lsrk")).read_text()
    source=schema+"\n"+provider+"\n"+"\n".join(Path(f).read_text() for f in Path("join.txt").read_text().splitlines())
    if focus=="shadows": focus="motion"
    if focus in ("paint","baked"):
        source=provider+Path("paint_field.lsrk").read_text()+Path(focus+".lsrk").read_text()
    tests=suite(focus)
    (work/"paint.lsrk").write_text(source)
    (work/"replay.lsrk").write_text(source+tests)
    if mode=="linked":
        return linked(source)
    if mode=="replay":
        run(2,laser,"test","replay.lsrk")
        return
    shutil.copy("../types.lsrk",work)
    shutil.copy("paint_field.lsrk",work)
    shutil.copy("oracle/schema.lsrk",work)
    run(1,laser,"test","schema.lsrk")
    run(1,laser,"verify","paint.lsrk","--lean")
    run(1,laser,"build","paint.lsrk","--release","--lean","--emit-abi","abi","--static-lib","abi/libcppaint.a")
    if mode=="integrate":
        from integrate import integrated
        return integrated(work,rust,report["rungs"]["3"])
    harness()
    if mode=="bench": return
    if Path("../bytecode/scan.lsrk").exists() and Path("../links/regions.lsrk").exists():
        linked(source)
    run(2,laser,"test","replay.lsrk",vectors=len(vectors.splitlines()))
    run(1,laser,"build","replay.lsrk","--release","--lean","--target=wasm32","-o","replay.wasm")
    names=re.findall(r'pub fn (test_cp_\w+)',tests)
    run(2,"node",root/"oracle/wasm.js","replay.wasm",*names,count=len(names))
    if mode=="probe": return
    for seed,(before,after) in edits.items():
        subjects=[f for f in Path("join.txt").read_text().splitlines() if before in Path(f).read_text()]
        assert len(subjects)==1 and source.count(before)==1, seed
        subject=Path(subjects[0]).stem
        if subject=="shadows": subject="motion"
        deps={"motion":["shadows","motion"],"paint":["paint"],"baked":["baked"],
              "paint_field":[],"rows":["shadows","motion","paint","baked","rows"]}[subject]
        batch=provider+"\n".join(Path(f+".lsrk").read_text() for f in ["paint_field",*deps])
        (work/"fault.lsrk").write_text(batch.replace(before,after)+suite(subject))
        run(2,laser,"test","fault.lsrk",refuse=True,seed=seed)

    if mode=="all":
        from integrate import integrated
        integrated(work,rust,report["rungs"]["3"])

if __name__=="__main__":
 try:
    check()
 except Exception as error:
    print("Logs in",work)
    report["failure"]=str(error)
    raise
 else:
    shutil.rmtree(work)
 finally:
    if mode not in ("bench","replay","probe","linked"):
        Path("integration.json" if mode=="integrate" else "evidence.json").write_text(json.dumps(report,indent=2)+"\n")
