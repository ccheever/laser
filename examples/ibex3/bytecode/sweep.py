"""Replay K machine regions and compare Arm64 schedules on Ibex3 3b2d0647."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import walk
import indexed_trials
import loan_trials
import loop_trials
from live import HERE, LASER, require, engine
from prove import linked_words, require_body

def grouped(text, step):
    body = text[text.index("const NONE:"):].replace("  certify no_alloc\n","")
    i = body.index("      if a==i+4 and b==NONE")
    j = body.index("      else:\n        if a==i+4:",i)
    k = body.index("      let old=after.tail_mut(i)",j)
    l = body.index("    if ((diff|",k)
    scan = """      if a==i+4 and b==NONE and start==end:
        let hi=i+4
        var scanning=true
        while i>=4 and scanning:
          let prev=i-4
          if graph[prev]==i and graph[prev+1]==NONE and graph[prev+2]==graph[prev+3]:
            i=prev
          else:
            scanning=false
"""
    call="""        let next=sweep(defs:,uses:,edit incoming:,edit after:,lo:i,hi:,a:p,b:q,c:r,d:s,e:diff,f:diff1,g:diff2,h:diff3)
        p=next.p
        q=next.q
        r=next.r
        s=next.s
        diff=next.v
        diff1=next.w
        diff2=next.x
        diff3=next.y
"""
    return step+'\n\n'+body[:i]+scan+call+body[j:k]+''.join('  '+s+'\n' for s in body[k:l].splitlines())+body[l:]


def alternate(source):
    # Same transfer. Start by reading uses, use high scratch registers,
    # move the count update and change both addressing and back edge.
    head = '"ldp q4, q5, [x0, #-32]!" "ldp q6, q7, [x1, #-32]!"'
    alt = ('"ldp q6, q7, [x1, #-32]!" "sub x4, x4, #1" '
           '"sub x0, x0, #32" "ldp q4, q5, [x0]"')
    source = source.replace(head, alt).replace('"subs x4, x4, #1" "b.ne row"', '"cbnz x4, row"')
    return re.sub(r'([qv])([4567])\b', lambda m:m[1]+str(int(m[2])+12),source)


def gather():
    # @ref LLP 0046.043#revision — no new graph representation.
    src = grouped((HERE/"carry.lsrk").read_text(),(HERE/"join.lsrk").read_text())
    return (src.replace("if a==i+4 and b==NONE and start==end:",
                        "if start==end and ((a==i+4 and b==NONE) or (a!=NONE and b==i+4)):")
               .replace("if graph[prev]==i and graph[prev+1]==NONE and graph[prev+2]==graph[prev+3]:",
                        "if graph[prev+2]==graph[prev+3] and ((graph[prev]==i and graph[prev+1]==NONE) or (graph[prev]!=NONE and graph[prev+1]==i)):")
               .replace("after:,lo:i,hi:", "after:,graph:,lo:i,hi:"))


def early(src):
    # Pull column loads above both skip branches. Vary the GP and
    # SIMD scratch allocation and avoid the flags-based back edge.
    loads='"ldp q4, q5, [x0, #-32]!" "ldp q6, q7, [x1, #-32]!"'
    require(src.count(loads)==1, "indexed loads")
    code=src.replace(loads+' ', '').replace('"row:"','"row:" '+loads)
    code=code.replace('"subs x5, x5, #1" "b.ne row"', '"sub x5, x5, #1" "cbnz x5, row"')
    return (code.replace("w9","w13").replace("x9","x13").replace("w10","w14")
            .replace("x10","x14").replace("q16","q24").replace("q17","q25")
            .replace("v16.","v24.").replace("v17.","v25."))


def build(w, proved=False, indexed=False):
    carry=walk.carry_sources()
    src=grouped((HERE/"carry.lsrk").read_text(),(HERE/"sweep.lsrk").read_text())
    old=src
    if indexed:
        require(proved,"indexed trial requires both proofs")
        src=gather()
    if proved:
        # LLP 0046.042. All four functions now request no_alloc.
        src=src.replace("  facets no_gc, fuel\n","  facets no_gc, fuel\n  certify no_alloc\n")
        require(src.count("certify no_alloc")==4,"certification coverage")
    sources=dict(plain=carry["plain"],carry=carry["carry"],portable=src,
                 exact=src,replay=early(src) if indexed else alternate(src),
                 prior=src if proved else walk.variants()["carry"])
    if indexed:
        sources["prior"]=old.replace("  facets no_gc, fuel\n","  facets no_gc, fuel\n  certify no_alloc\n")
    packets={}
    for name,text in sources.items():
        code=w/"walk.lsrk"
        code.write_text(text)
        out=w/name
        lib="lib"+name+".a"
        args=[LASER,"build",code,"--release","--symbol-prefix",name+"_",
              "--emit-abi",out,"--static-lib",out/lib,"--json"]
        if name in ("exact","replay") or (proved and name=="prior"):
            args+=["--prove-asm" if proved else "--asm"]
            if name=="prior" and not indexed:
                args+=["--force-all-checks"]
            p=json.loads(subprocess.check_output([LASER,"query","machine",code,"sweep","--json"]))
            require(p["evidence"]=="symbolic_step" and not p["proved"] and not p["linked"],"evidence")
            packets[name]=p["words"]
        elif name=="portable":
            # Match the selected build's forced checks. The ordinary
            # unsplit comparison uses its regular release profile.
            args+=["--portable-blocks" if proved else "--force-all-checks"]
        report=json.loads(subprocess.check_output(args,text=True))
        if proved and name in packets:
            join=indexed and name!="prior"
            sel,=report["assembly"]["selections"]
            require(report["verification_mode"]=="lean4+machine-model"
                    and sel["evidence"]=="reverse_call_model"
                    and sel["words"]==packets[name]
                    and sel["displaced_sites"]==list(range(47 if join else 37))
                    and report["force_all_checks"]==(name=="prior" and not indexed)
                    and not (report["linked_verified"] or report["caller_verified"]),"reverse evidence")
            if join:
                require(sel["indexed_column"]==2 and sel["count"]=="x5","indexed interface")
            else:
                require(report["checks_elided"]== (0 if name=="prior" and not indexed else 61),"caller mask")
            for f in ("portable.lsrw","portable.json"):
                if name!="replay" and not (indexed and name=="prior"):
                    require((out/f).read_bytes()==(w/"portable"/f).read_bytes(),f)
            print("proved",name,report["checks_elided"],report["proof_ms"],report["elapsed_ms"],flush=True)
        elif name in packets:
            require(report["assembly"]==dict(target="arm64",mode="trusted",functions=["sweep"]),"selection")
        print("built", name, report["checks_emitted"],(out/lib).stat().st_size,flush=True)
        (out/lib).rename(w/lib)
        (out/"walk.rs").rename(w/(name+".rs"))
    require(packets["exact"]!=packets["replay"], "distinct schedules")
    if proved and not indexed:
        require(packets["exact"]==packets["prior"],"mask control changed words")
        require((w/"prior/selection.lean").read_bytes()==(w/"exact/selection.lean").read_bytes(),
                "mask control changed proof")
    subprocess.run(["clang","-c",HERE/("join_reference.s" if indexed else "sweep_reference.s"),"-o",w/"reference.o"],check=True)
    return packets




def shapes(w):
    # Vary the number of vector arguments and returned vector members.
    # These read-only folds also vary the scratch use independently.
    code=[]
    checks=[]
    for size in range(1,5):
        keys=range(2*size)
        def join(expr):
            return ",".join(expr)
        fields=join(f"r{i}:a{i}" for i in keys)
        inputs=join(f"a{i}" for i in keys)
        ops=" ".join(f'"eor v{i}.16b, v{i}.16b, v{6+i%2}.16b"' for i in range(size))
        code.extend([f"record R{size}:",*(f"  r{i}:u64" for i in keys),"",
          f"fn fold{size}(ids:Slice[u64],lo,hi:u32,{inputs}:u64)->R{size}:",
          f'  unsafe asm arm64 reverse "cbz x1, done" "row:" "ldp q6, q7, [x0, #-32]!" {ops} "subs x1, x1, #1" "b.ne row" "done:" "ret"',
          "  facets no_gc, fuel",
          *(f"  if {g}: return R{size}({fields})" for g in ("lo>hi","hi>ids.len","((hi-lo)&3)!=0")),
          *(f"  var r{i}=a{i}" for i in keys),"  var j=hi","  while j>lo:","    j=j-4",
          *(f"    r{i}=r{i}^ids[j+{i%4}]" for i in keys),
          f"  return R{size}("+join(f"r{i}:" for i in keys)+")",""])
        args=join(str(2**i) for i in keys)
        checks.append(f"R{size} out{size};")
        for lo,hi in [(1,9),(1,5),(4,4),(1,4),(8,4),(1,13)]:
            checks.append(f"assert(!laser_fold{size}(view,{lo},{hi},{args},&out{size}));")
            for i in keys:
                want=2**i
                if lo==1 and hi in (5,9):
                    for j in range(lo,hi,4):
                        want^=13*(j+i%4+3)
                checks.append(f"assert(out{size}.r{i} == {want});")
    code+=["@export_abi","pub fn count()->u64:","  facets no_gc, fuel","  return 4"]
    src=w/"shapes.lsrk"
    src.write_text("\n".join(code)+"\n")
    subprocess.run([LASER,"build",src,"--asm","--release","--emit-abi",w/"sizes"],
                   check=True,stdout=subprocess.PIPE)
    extra="""
#include <assert.h>
int main(void){
    uint64_t words[9];
    for(unsigned i=0;i<9;++i) words[i]=13*(i+3);
    LaserSliceU64 view={words,9};
"""
    (w/"sizes.c").write_text((w/"sizes/shapes.c").read_text()+extra+"\n".join(checks)+"\n}\n")
    for opt in ("-O0","-O3"):
        subprocess.run(["clang","-std=c11","-Isizes",opt,"sizes.c","-o","shapes"],cwd=w,check=True)
        subprocess.run([w/"shapes"],check=True)
    print("all four state widths passed")


def witness(w):
    # In a disposable build only, make the leaf clear one returned
    # vector at RET. This distinguishes actual entry from a listing
    # match or an unused call, even for a zero-trip run.
    text=(w/"exact/walk.c").read_text()
    ret=r'".inst 0xd65f03c0\n"'
    require(text.count(ret)==1,"expected one return")
    text=text.replace(ret,r'"eor v3.16b, v3.16b, v3.16b\n" '+ret)
    start=text.index("uint32_t exact_try_rows(",text.index(ret))
    end=text.index("\n}",start)
    edits,n=re.subn(r"(?m)^    l_6.ptr\[(.+)\] = ",r"    ++writes; l_6.ptr[\1] = ",text[start:end])
    require(n==8,"instrument all state writes")
    text="static unsigned writes;\n"+text[:start]+edits+text[end:]
    text+="""
#include <assert.h>
#include <string.h>
int main(void) {
    uint64_t d[10]={0},i[9]={0},a[9]={0},s[8]={1,2,4,8,16,32,64,128},ok=9;
    LaserSliceU64 defs={d,9}, uses={d+1,9};
    LaserMutSliceU64 incoming={i,9}, after={a,9}, state={s,8};
    State r={0};
    // Real C export guards must precede every write, including
    // overlaps invisible to the private machine interface.
    LaserMutSliceU64 shifted={d+1,9};
    assert(exact_try_rows(defs,uses,incoming,incoming,1,9,state,&ok)==LASER_TRAP_CONTRACT);
    assert(exact_try_rows(defs,uses,incoming,shifted,1,9,state,&ok)==LASER_TRAP_CONTRACT);
    assert(exact_try_rows(defs,uses,incoming,after,1,9,state,&s[1])==LASER_TRAP_CONTRACT);
    assert(ok==9 && !writes && s[1]==2);
    assert(!exact_sweep(defs,uses,incoming,after,1,4,1,2,4,8,16,32,64,128,&r));
    assert(r.x==64 && r.y==128 && !i[0] && !a[0]);
    assert(!exact_try_rows(defs,uses,incoming,after,1,4,state,&ok));
    assert(!ok && !writes && s[7]==128);
    assert(!exact_try_rows(defs,uses,incoming,after,1,9,state,&ok));
    assert(ok && writes==8 && s[7]==0 && s[6]==0 && i[1]==1 && a[8]==8);
    for(unsigned col=0;col<4;++col) {
        uint32_t *lens[]={&defs.len,&uses.len,&incoming.len,&after.len};
        *lens[col]=8;
        memset(i,0,sizeof(i)); memset(a,0,sizeof(a));
        assert(!exact_sweep(defs,uses,incoming,after,1,9,1,2,4,8,16,32,64,128,&r));
        assert(r.x==64 && r.y==128);
        assert(!exact_try_rows(defs,uses,incoming,after,1,9,state,&ok));
        assert(!ok && writes==8);
        for(int j=0;j<9;++j) assert(!i[j] && !a[j]);
        *lens[col]=9;
    }
    for(unsigned n=0;n<8;++n){
        state.len=n;
        assert(!exact_try_rows(defs,uses,incoming,after,1,9,state,&ok));
        assert(!ok && writes==8);
    }
    LaserSliceU64 e={0,0}; LaserMutSliceU64 z={0,0};
    assert(!exact_sweep(e,e,z,z,0,0,1,2,4,8,16,32,64,128,&r));
    assert(r.x==0 && r.y==0 && r.w==32);
}
"""
    (w/"witness.c").write_text(text)
    for opt in ("-O0","-O3"):
        subprocess.run(["clang","-std=c11","-Iexact",opt,"witness.c","-o","witness"],cwd=w,check=True)
        subprocess.run([w/"witness"],check=True)
    print("witness and failure writes passed")


def direct_calls(data,caller,dest):
    addr,code=linked_words(data,[caller])[caller]
    calls=[]
    for i,raw in enumerate(code):
        word=int(raw,16)
        if word>>26==0b100101: # BL, PC-relative signed word displacement
            offset=((word&0x3ffffff)^0x2000000)-0x2000000
            if addr+4*(i+offset)==dest:
                calls.append(4*i)
    require(calls, f"{caller} bypassed {hex(dest)}")
    return calls


def linked(exe,packets,indexed=False):
    data=exe.read_bytes()
    # A final assembly input can have linker padding in __text.
    # Check every frozen word and account for the padding separately.
    # K symbols have no allowance.
    hand="_reference_join" if indexed else "_reference_sweep"
    n=27 if indexed else 17
    _,ref=linked_words(data,[hand])[hand]
    require(len(packets["exact"])==n and ref[:n]==packets["exact"],"hand reference")
    require(all(x=="0x00000000" for x in ref[n:]),"unexpected reference trailer")
    print("reference padding",4*(len(ref)-n))
    syms=subprocess.check_output(["llvm-nm","-n",exe],text=True)
    for line in syms.splitlines():
        if "sweep_compare5solve" in line or line.endswith((" _apply_run"," "+hand)):
            print(exe.name,"Rust comparison",line)
    result=[]
    for name,words in packets.items():
        symbol="_"+name+"___k_reverse_sweep"
        report=require_body(data,symbol,words)
        dest=int(report["address"],16)
        result.append(dest)
        callers=["_"+name+"_solve"]
        # The straight-only control has no descriptor argument, so
        # indexed trials never call its standalone export.
        if not (indexed and name=="prior"):
            callers.append("_"+name+"_try_rows")
        for caller in callers:
            calls=direct_calls(data,caller,dest)
            print(exe.name,caller,"direct call offsets",calls,report)
    return result


def check_proof(w,packets):
    # Each site's complete linked listing has to equal the same words.
    # Separately assemble the closed propositions from trusted constants
    # and bounded numeric literals only, outside the ordinary build.
    text=(HERE/"Sweep.lean").read_text()
    expected=[]
    for tag,ops,flags in [("exact","standard","true"),("replay","second","false")]:
        words=packets[tag]
        require(len(words)<=64 and all(re.fullmatch("0x[0-9a-f]{8}",x) for x in words),"invalid words")
        text+=f"""
open Ibex.Sweep in
theorem image_{tag} : code {ops} {flags} = [{",".join(words)}] ∧
    ∀ scratch z s cs, execute {ops} {flags} scratch z s cs = some (spec s cs) :=
  ⟨by decide, complete {ops}Step⟩
#print axioms image_{tag}
"""
    p=w/"Image.lean"
    p.write_text(text)
    result=subprocess.check_output(["lean","-DwarningAsError=true",p],
        cwd=HERE.parents[2]/"lean/LaserCheck",text=True)
    for name in ("Ibex.Sweep.standardStep","Ibex.Sweep.secondStep",
                 "Ibex.Sweep.complete","image_exact","image_replay"):
        axioms="propext, Quot.sound" if name.endswith("Step") else "propext, Classical.choice, Quot.sound"
        expected.append(f"'{name}' depends on axioms: [{axioms}]")
    require(result.strip().splitlines()==expected,result)
    print(result,flush=True)



def lengths(w,path,packet,root,tools,apps,indexed=False):
    from live import retain, summary
    from words import FLAGS
    # In the indexed trial use the already proved straight-only
    # control in the same comparison slot as the forced-check solver.
    for name in (("regular",) if indexed else ("forced","regular")):
        source=walk.carry_sources()["carry"] if name=="forced" else grouped(
            (HERE/"carry.lsrk").read_text(),(HERE/"sweep.lsrk").read_text())
        if indexed and name=="regular":
            source=gather()
        src=w/"walk.lsrk"
        src.write_text(source)
        out=w/name
        args=[LASER,"build",src,"--release","--symbol-prefix",name+"_",
              "--emit-abi",out,"--static-lib",out/"lib.a","--json"]
        if name=="forced":
            args.append("--force-all-checks")
        report=json.loads(subprocess.check_output(args,text=True))
        print(name,report["checks_emitted"])
        (out/"walk.rs").rename(w/(name+".rs"))
    shutil.copy(HERE/"sweep_lengths.rs",w)
    shutil.copy(HERE/"walk_graph.rs",w)
    text=(root/"crates/ibex-aot/src/analyze.rs").read_text()
    a=text.index("pub(crate) fn op_normal_succs(")
    (w/"succ.rs").write_text(text[a:text.index("\n}",a)+2])
    positions=set()
    for order in ("forward","backward"):
        libs=["libcarry.a","libexact.a","libprior.a" if indexed else "forced/lib.a","regular/lib.a"]
        args=FLAGS+["-C","lto=fat","--cfg",'feature="raw_batches"',"sweep_lengths.rs","-o",order]
        args+=["--cfg",'feature="broad"',"-L",f"dependency={tools['ibex_aot'].parent}"]
        if indexed:
            args+=["--cfg",'feature="indexed"']
        for lib in ("ibex_bc","ibex_aot"):
            args+=["--extern",f"{lib}={tools[lib]}"]
        for lib in (libs if order=="forward" else libs[::-1]):
            args+=["-C","link-arg="+lib]
        subprocess.run(args,cwd=w,check=True)
        report=require_body((w/order).read_bytes(),"_exact___k_reverse_sweep",packet)
        positions.add(report["address"])
    require(len(positions)==2,"fixed position")
    rows=[]
    for i in range(9):
        for order in (("forward","backward") if i%2==0 else ("backward","forward")):
            for line in subprocess.check_output([w/order,str(i),*apps],text=True).splitlines():
                tag,*parts=line.split()
                require(tag=="ns" and parts[2]==str(i),line)
                rows.append([order,*parts])
    require(len(rows)==2*9*12*4*16,"length comparisons")
    retain(path,rows)
    summary(rows)


def region_cases(w,root,tools,apps):
    from words import FLAGS
    for f in ("walk_graph.rs","walk_snapshots.rs","region_cases.rs","join_compare.rs"):
        shutil.copy(HERE/f,w)
    text=(root/"crates/ibex-aot/src/analyze.rs").read_text()
    a=text.index("pub(crate) fn op_normal_succs(")
    (w/"succ.rs").write_text(text[a:text.index("\n}",a)+2])
    flags=FLAGS+["-C","lto=fat","--cfg",'feature="region_cases"', "region_cases.rs",
                 "-L",f"dependency={tools['ibex_aot'].parent}"]
    for lib in ("ibex_bc","ibex_aot"):
        flags+=["--extern",f"{lib}={tools[lib]}"]
    subprocess.run(flags,cwd=w,check=True)
    with (w/"capture").open("w") as out:
        subprocess.run([w/"region_cases",*apps],cwd=w,stdout=out,check=True)
    loan_trials.split_capture(w)


def assembled(w,text):
    # Resolve local labels independently, including negative displacements.
    subprocess.run(["llvm-mc","-triple=aarch64","-filetype=obj","-o",w/"body.o"],
                   input=text,text=True,check=True)
    subprocess.run(["llvm-objcopy","--only-section=.text","-O","binary",w/"body.o",w/"words"],check=True)
    data=(w/"words").read_bytes()
    require(len(data)%4==0,"unaligned assembly")
    return ["0x"+data[i:i+4][::-1].hex() for i in range(0,len(data),4)]


def check_spans(packet,expected):
    # @ref LLP 0046.044.001#revision — every candidate must survive
    # concrete replay. An empty view acquires no visit to the validator.
    for site in packet["code"]:
        if site["memory"]:
            span=site["memory"]["span"]
            require(span and span["status"]=="conditional" and span["producer_offsets"]
                    and span["replays"]==site["visits"]>0,f"missing span at {site['offset']}")
    actual=[]
    for v in packet["conditional_validations"]:
        require(v["edge"]=="fallthrough" and v["predicates"],"missing field evidence")
        actual.append((v["view"],v["stride_elements"],v["replayed_entries"]))
    require(actual==expected,f"validation coverage changed: {actual}")
    print("validated fields",actual)


def solver_region(w):
    graph=HERE/"solver.lsrm"
    packet=json.loads(subprocess.check_output([
        LASER,"query","region",HERE/"carry.lsrk",graph,"--json","--strict",
        "--budgets","10000000","10000000","--replay",w/"solver.cases"]))
    require(not packet["diagnostics"] and not packet["linked"] and not packet["proved"]
            and not packet["selectable"],"unexpected solver evidence")
    require(packet["pilot_cases"]==packet["expected_cases"]==packet["boundary"]["entries"]==521,
            "incomplete solver replay")
    require(packet["boundary"]["input_locations"]==13,"solver convention")
    words=[site["word"] for site in packet["code"]]
    body=graph.read_text().split("  start:\n",1)[1]
    require(len(words)==179 and words==assembled(w,body),"solver assembler mismatch")
    memory=[s for s in packet["code"] if s["memory"]]
    require(len(memory)==17 and all(s["visits"] for s in memory),"missing solver memory sites")
    check_spans(packet,[("graph",4,519),("edges",2,98)])
    print("solver",475,"app and",46,"bit-oracle calls",len(words),"words",sum(s["visits"] for s in memory),"accesses",
          "open offsets",[s["offset"] for s in memory if not s["memory"]["span"]],
          "unvisited labels",[s["label"] for s in packet["code"] if s["label"] and not s["visits"]])
    return words


def fixed_solver(w,words):
    # Only the separately reviewed, frozen comparator enters the native build.
    # The proposed region supplies comparison words, never assembly input.
    src=(HERE/"solver_reference.s").read_bytes()
    require(hashlib.sha256(src).hexdigest()==
            "f45d3a56fec39f2a169c95fd10b92c0f51f0fbaed25080569004840a40a70245","review solver control")
    expected=["0xa94027e8","0xa9412fea","0xf94013ec",*words]
    require(assembled(w,src.decode())==expected,"control or adapter drift")
    subprocess.run(["clang","-x","assembler","-c","-","-o",w/"solver.o"],input=src,check=True)
    return expected


def linked_solver(exe,expected):
    symbol="_reference_solve"
    data=exe.read_bytes()
    address,actual=linked_words(data,[symbol])[symbol]
    n=len(expected)
    require(actual[:n]==expected and all(x=="0x00000000" for x in actual[n:]),"solver control drift")
    symbols=subprocess.check_output(["llvm-nm","-n",exe],text=True).splitlines()
    for tail in ["4walk5whole","6kwhole7analyze16compute_liveness"]:
        [caller]=[line.split()[-1] for line in symbols if line.endswith(tail)]
        calls=direct_calls(data,caller,address)
        print(exe.name,caller,"direct solver calls",calls)
    print(exe.name,symbol,hex(address),"bytes",4*n,"padding",4*(len(actual)-n))
    return address


def holdout_cases(w):
    from words import FLAGS
    d=HERE.parents[1]/"direct"/"holdouts"
    subprocess.run(FLAGS+[d/"oracle.rs","-o",w/"oracle"],cwd=w,check=True)
    subprocess.run([w/"oracle"],cwd=w,check=True)
    return d


def holdouts(w):
    d=holdout_cases(w)
    for name,count in [("swaps",5698),("chain",4200),("cycle",4900),("buckets",10015)]:
        graph=d/(name+".lsrm")
        packet=json.loads(subprocess.check_output([
            LASER,"query","region",d/(name+".lsrk"),graph,"--json","--strict",
            "--replay",w/(name+".cases")]))
        require(count==packet["pilot_cases"]==packet["expected_cases"],"incomplete holdout")
        require(not any(packet[k] for k in ("diagnostics","selectable","linked","proved")),
                "unexpected holdout evidence")
        code=packet["code"]
        body=graph.read_text().split("  start:\n",1)[1]
        require([s["word"] for s in code]==assembled(w,body),"holdout encoding mismatch")
        require(all(s["visits"] for s in code),"unvisited holdout instruction")
        check_spans(packet,{"swaps":[("pairs",1,112)],"chain":[("links",1,1722)],"cycle":[],
                            "buckets":[("parts",2,2256),("items",2,367)]}[name])
        print(name,count,"cases",len(code),"words","open offsets",
              [s["offset"] for s in code if s["memory"] and not s["memory"]["span"]],
              "unvisited edges",[(s["offset"],e["kind"]) for s in code for e in s["edges"]
                                  if not e["visits"]])


def regions(w,root,tools,apps):
    holdouts(w)
    region_cases(w,root,tools,apps)
    solver_region(w)
    base=(HERE/"join.lsrm").read_text()
    alternate=early((HERE/"join.lsrk").read_text())
    ops=re.findall(r'"([^"]+)"',next(s for s in alternate.splitlines() if "unsafe asm" in s))
    second=base[:base.index("    cbz")]+"\n".join(ops)+"\n"
    (w/"early.lsrm").write_text(second)
    (w/"early.lsrk").write_text(alternate)
    for graph,k,cases,count in [(HERE/"join.lsrm",HERE/"join.lsrk","join",1095),
                                (w/"early.lsrm",w/"early.lsrk","join",1095),
                                (HERE/"initial.lsrm",HERE/"initial.lsrk","scan",113)]:
        packet=json.loads(subprocess.check_output(
            [LASER,"query","region",k,graph,"--replay",w/(cases+".cases"),"--json"]))
        require(not packet["diagnostics"] and not packet["linked"] and not packet["proved"]
                and not packet["selectable"],"unexpected evidence")
        require(count==packet["pilot_cases"]==packet["expected_cases"],"incomplete replay")
        words=[s["word"] for s in packet["code"]]
        memory=[s for s in packet["code"] if s["memory"]]
        require(len(memory)==(7 if cases=="join" else 3),"changed site count")
        indexed=0
        for s in memory:
            fact=s["memory"]["span"]
            require(fact and fact["status"]=="conditional" and fact["producer_offsets"]
                    and fact["replays"]==s["visits"]>0, "missing conditional evidence")
            indexed+=fact["rule"]=="guarded_index"
        require(indexed==int(cases=="join"),"unexpected index coverage")
        boundary=packet["boundary"]
        require(boundary["entries"]==count and boundary["moves"] is None
                and boundary["input_locations"]==(12 if cases=="join" else 6),"boundary evidence")
        print("span visits",sum(s["visits"] for s in memory),flush=True)
        body=graph.read_text().split("  start:\n",1)[1]
        require(words==assembled(w,body),"independent assembler mismatch")
        if cases=="join":
            old=json.loads(subprocess.check_output([LASER,"query","machine",k,"sweep","--json"]))
            require(words==old["words"],"different from the closed schedule")
            if graph.stem=="join":
                require(words==assembled(w,(HERE/"join_reference.s").read_text()),"reference drift")
        print(graph.name,count,"calls",len(words),"words",flush=True)
        for site in packet["code"]:
            if len(site["edges"])==2:
                print(site["instruction"],*[e["visits"] for e in site["edges"]])


# @ref LLP 0046.044#a-bounded-hardware-trial
def displacement_words(w):
    # Compare the entire displacement domain with LLVM at fixed registers.
    # This is an object encoding test. Do not run any of these sequences.
    cases=[]
    for side in ("ld","st"):
        for reg,unit in (("w",4),("x",8),("q",16)):
            for scale in range(-64,64):
                for form in ("[x0, #{}]","[x0, #{}]!","[x0], #{}"):
                    cases.append(f"{side}p {reg}1, {reg}2, "+form.format(scale*unit))
        for operand,unit in (("rb w1",1),("r w1",4),("r x1",8)):
            for scale in range(4096):
                cases.append(f"{side}{operand}, [x0, #{unit*scale}]")
            for n in range(-256,256):
                cases.extend([f"{side}{operand}, [x0, #{n}]!",f"{side}{operand}, [x0], #{n}"])
    require(len(cases)==len(set(cases))==33024,"displacement coverage")
    k=w/"offsets.lsrk"
    graph=w/"offsets.lsrm"
    k.write_text("fn trial(edit a:Slice[u64])->u64:\n  facets no_gc, fuel\n  return 0\n")
    init=["mov x1, #7","mov x2, #9","movi v1.16b, #1","movi v2.16b, #0"]
    for i in range(0,len(cases),1000):
        text="\n".join(init+cases[i:i+1000]+["mov x1, #0","ret"])+"\n"
        graph.write_text("machine arm64 trial:\n bind x0=base(a)\n returns x1\n entry:\n"+text)
        q=json.loads(subprocess.check_output([LASER,"query","region",k,graph,"--strict","--json"]))
        require([op["word"] for op in q["code"]]==assembled(w,text),f"offsets from {i}")
    print("displacement words",len(cases),flush=True)


def invalid_cases():
    bad=(1<<64)-1
    show=lambda a:json.dumps(a,separators=(",",":"))
    rejects=[]
    def reject(g,e=(),limit=3,broken=None,dirty=None):
        fields=[[0]*len(g) for _ in range(4)]
        if broken is not None:
            fields[broken]=[]
        if dirty is not None:
            fields[dirty][-1]=1<<63
        rejects.append(" ".join(map(show,[g,e,*fields]))+f" {limit} => {bad} "+
                       " ".join(map(show,fields[2:]))+"\n")

    row=[0,0,0,0]
    for i in range(4):
        reject(row,broken=i)
    for i in [2,3]:
        reject(row,dirty=i)
    reject(row,limit=bad)
    reject(row,[0])
    reject(row,[0,0])
    for n in [1,2,3]:
        reject(row[:n])
    for lane in [0,1]:
        for x in [1,2,4]:
            a=row[:]
            a[lane]=x
            reject(a)
    for x in [1,2,4]:
        reject([0,0,0,2],[x,0])
    reject([0,0,2,2],[0,0])
    reject([0,0,0,1],[0,0])
    reject([0,0,0,4],[0,0])
    reject([0,0,0,2,0,0,2,0],[0,0])
    return rejects


def hardware(w,exact=False):
    displacement_words(w)
    d=HERE.parents[1]/"direct"/"holdouts"

    identities={}
    def run(source,graph,cases,count,indexed=False,ceiling=None):
        args=[source,graph,"--replay",w/(cases+".cases")]
        unchanged=exact and (indexed or graph.stem in (
            "join","early","initial","initial_pairs","initial_vector","initial_phases","swaps","overlap2","leb128","varints"))
        if unchanged:
            args.append("--exact-body")
        if ceiling is not None:
            require(unchanged,"explicit ceiling without an exact body")
            args.extend(["--exact-step-limit",str(ceiling)])
        p=json.loads(subprocess.check_output([LASER,"test-region",*args,"--json"]))
        require(p["passed"] and p["test_only"] and not p["proved"] and not p["selectable"],p)
        require(p["cases"]==p["expected_cases"]==count,p)
        # Independently assemble the uninstrumented source in the fixture.
        # The test driver itself only spells typed operands.
        q=json.loads(subprocess.check_output([LASER,"query","region",source,graph,"--strict","--json"]))
        body=graph.read_text().split("  start:\n",1)[1]
        require([i["word"] for i in q["code"]]==assembled(w,body),"assembly drift")
        require(p["region_blake3"]==q["region_blake3"] and p["source_blake3"]==q["source_blake3"],p)
        print("hardware",graph.stem,cases,count,p["steps"],p["source_words"],p["linked_trial_words"],
              p["checked_addresses"],p["relocated_branches"],p["preflight_ms"],p["build_ms"],p["trial_ms"],
              p["linked_trial_blake3"],flush=True)
        if unchanged:
            indexed_trials.record(identities,p,graph,cases,count)
            limit=ceiling or 10_000_000
            require(p["guarded_peak_steps"]<=p["exact_step_bound"]<=p["exact_step_limit"]==limit,p)
            require(p["termination_only"]==(limit>10_000_000),p)
            print("bounds",graph.stem,cases,p["guarded_peak_steps"],p["exact_step_bound"],limit,flush=True)
        return p

    for name,count in [("swaps",5698),("chain",4200),("cycle",4900),("buckets",10015),
                       ("overlap2",19534),("leb128",10316),("varints",10316)]:
        k="leb128" if name=="varints" else name
        run(d/(k+".lsrk"),d/(name+".lsrm"),k,count)
    run(HERE/"join.lsrk",HERE/"join.lsrm","join",1095)
    run(w/"early.lsrk",w/"early.lsrm","join",1095)

    if exact:
        indexed_trials.check(w,run)
        loan_trials.check(w,run)

    # Edge cases use explicit expectations separate from captured Rust calls.
    bad=(1<<64)-1
    show=lambda a:json.dumps(a,separators=(",",":"))
    extra=[]
    for n in range(12):
        uses=[1<<(i*7%64) for i in range(n)]
        zeros=[0]*n
        for i in range(-1,2*n):
            arrays=[uses,zeros[:],zeros[:]]
            if i>=0:
                arrays[1+i//n][i%n]=1<<63
            extra.append(" ".join(map(show,arrays))+f" => {sum(set(uses)) if i<0 else bad}\n")
    extra.extend([f"[1] [] [0] => {bad}\n",f"[1] [0] [] => {bad}\n"])
    (w/"tails.cases").write_text("".join(extra))
    scans=["initial","initial_vector"]+(["initial_pairs","initial_phases"] if exact else [])
    for leaf in scans:
        run(HERE/"initial.lsrk",HERE/(leaf+".lsrm"),"scan",113)
        run(HERE/"initial.lsrk",HERE/(leaf+".lsrm"),"tails",146)

    if exact:
        # The solver checks for complete rows before the initial scan.
        # Keep the all-length contract and its oracle separate.
        rows=HERE/"initial_rows.lsrk"
        body=HERE/"initial_rows.lsrm"
        run(rows,body,"scan",113,indexed=True)
        def complete(line):
            if len(json.loads(line.split()[0]))%4:
                return line.split(" => ")[0]+f" => {bad}\n"
            return line
        (w/"rows.cases").write_text("".join(map(complete,extra)))
        run(rows,body,"rows",146,indexed=True)

    rejects=invalid_cases()
    (w/"invalid.cases").write_text("".join(rejects))

    # Move the three scratch cursors out of the repeated scan.
    # Read the trailing descriptor first with a constant displacement.
    old=(HERE/"solver.lsrm").read_text()
    before=old[old.index("  scan:\n"):old.index("    orr v2.16b")]
    revised="""    add x10, x3, #0
    add x11, x4, #0
    add x12, x5, #0
  scan:
    ldp q4, q5, [x10], #32
    ldp q6, q7, [x11], #32
    ldp q16, q17, [x12], #32
"""
    pair="    ldp w11, w12, [x10], #8\n    ldp w13, w14, [x10]"
    require(old.count(pair)==1 and before.count("ldp ")==3,"solver drift")
    nxt=old.replace(before,revised).replace(pair,"    ldp w13, w14, [x10, #8]\n    ldp w11, w12, [x10]")
    (w/"cursors.lsrm").write_text(nxt)
    for path in [HERE/"solver.lsrm",w/"cursors.lsrm"]:
        run(HERE/"carry.lsrk",path,"solver",521)
        run(HERE/"carry.lsrk",path,"invalid",25)
    if exact:
        loop_trials.check(w,run)


# @ref LLP 0046.044#check-an-exact-body-at-entry
def reject_streams(w):
    # All pass preflight and the guarded hardware run on the supplied
    # sample. The static check or entry inequality must still refuse.
    def refused(root,name,old,new,case,reason):
        graph=(root/(name+".lsrm")).read_text()
        require(graph.count(old)==1,old)
        altered=w/"altered.lsrm"
        altered.write_text(graph.replace(old,new))
        cases=w/"one.cases"
        cases.write_text(case+"\n")
        p=subprocess.run([LASER,"test-region",root/(name+".lsrk"),altered,"--replay",cases,
                          "--exact-body","--json"],capture_output=True,text=True)
        indexed_trials.reject_reason(p,reason)
        print("exact refusal",name,reason,flush=True)

    d=HERE.parents[1]/"direct"/"holdouts"
    refused(d,"overlap2","tbnz w1, #0, invalid","","[] => 0","missing odd exit")
    empty="[] [] [] => 0"
    refused(HERE,"initial_rows","tbnz w3, #1","tbnz w3, #0",empty,"missing second bit exit")
    refused(HERE,"initial","subs x3, x3, #1","subs x3, x3, #1\n    cmp w3,w3",
            empty,"unproved positive")
    refused(HERE,"initial","subs x3, x3, #1","cmp w3,w3",empty,"no finite streaming")
    refused(HERE,"initial","lsr w3, w3, #0","lsr w3, w3, #1",empty,"missing W normalization")
    refused(HERE,"initial","orr x6, x6, x7",
            "cbnz x7,keep\n    mov x3,#1\n  keep:\n    orr x6,x6,x7",empty,"streaming proof failed")
    refused(HERE,"initial","cmp w3, w5\n    b.ne invalid","",
            "[1,2] [1,0] [0] => 18446744073709551615","streaming budget 5")


def run(args,w):
    root=args.ibex.resolve()
    libs=engine(root)
    apps=[]
    for app in ("mini-react-runtime","sloppy-react-dashboard"):
        image=w/(app+".ibc")
        subprocess.run([libs["ibex3c"],root/f"bench/apps/{app}.tsx","-o",image],check=True)
        apps.append(image)
    if getattr(args,"regions",False):
        regions(w,root,libs,apps)
        if args.hardware:
            hardware(w,args.exact_body)
            if args.exact_body:
                reject_streams(w)
        return
    walk.check_model()
    indexed=getattr(args,"indexed",False)
    whole=getattr(args,"whole",False)
    count=103 if whole else 86
    if whole:
        region_cases(w,root,libs,apps)
        expected=fixed_solver(w,solver_region(w))
    packets=build(w,args.proved,indexed)
    if not indexed:
        witness(w)
        shapes(w)
    adapter="join_call.c" if indexed else "sweep_call.c"
    subprocess.run(["clang","-O3","-std=c11","-c",HERE/adapter,"-o",w/"call.o"],check=True)
    walk.compile_engines(root,w,libs,True,whole)
    walk.check_fallback(root,w,libs,apps)
    layouts={}
    for order in ("memory","normal","reverse"):
        exe=walk.link(w,libs,order,True,True,args.proved,indexed,whole)
        layouts[order]=walk.inspect(exe,None)+linked(exe,packets,indexed)
        if whole:
            layouts[order].insert(0,linked_solver(exe,expected))
        subprocess.run([exe,"check",*apps],check=True)
        if order=="memory":
            walk.memory(exe,apps,count)
    # The forced control shares a static library position in both
    # images. Require movement for every primary solver and leaf.
    n=len(layouts["normal"])-int(args.proved)
    require(all(a!=b for a,b in zip(layouts["normal"][:n],layouts["reverse"][:n])),
            "stationary solver or leaf")
    if not indexed:
        check_proof(w,packets)
    walk.measure(w,apps,count,args.csv)
    if args.lengths:
        lengths(w,args.lengths,packets["exact"],root,libs,apps,indexed)


if __name__ == "__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("ibex",type=Path)
    parser.add_argument("--regions",action="store_true",help="compare region replay with Pilot and Rust")
    parser.add_argument("--exact-body",action="store_true",help="also check streaming bounds with Lean and compare exact bodies")
    parser.add_argument("--hardware",action="store_true",help="also test instrumented regions on Darwin arm64")
    parser.add_argument("--whole",action="store_true",help="include the fixed solver control")
    parser.add_argument("--proved",action="store_true")
    parser.add_argument("--indexed",action="store_true")
    parser.add_argument("--csv",type=Path)
    parser.add_argument("--lengths",type=Path)
    with tempfile.TemporaryDirectory() as wd:
        args=parser.parse_args()
        if args.exact_body and not args.hardware:
            parser.error("--exact-body requires --hardware")
        if args.hardware and not args.regions:
            parser.error("--hardware requires --regions")
        if args.whole:
            if args.lengths:
                parser.error("--whole excludes the run-length experiment")
            args.indexed=True
        if args.regions and (args.indexed or args.proved or args.csv or args.lengths):
            parser.error("--regions is a separate replay experiment")
        if args.indexed:
            args.proved=True
        run(args,Path(wd))
