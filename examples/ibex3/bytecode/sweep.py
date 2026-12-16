"""LLP 0046.041. Replay two closed Arm64 schedules on Ibex3 3b2d0647."""
import argparse
import json
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import walk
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


def build(w, proved=False):
    carry=walk.carry_sources()
    src=grouped((HERE/"carry.lsrk").read_text(),(HERE/"sweep.lsrk").read_text())
    if proved:
        # LLP 0046.042. All four functions now request no_alloc.
        src=src.replace("  facets no_gc, fuel\n","  facets no_gc, fuel\n  certify no_alloc\n")
        require(src.count("certify no_alloc")==4,"certification coverage")
    sources=dict(plain=carry["plain"],carry=carry["carry"],portable=src,
                 exact=src,replay=alternate(src),prior=src if proved else walk.variants()["carry"])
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
            if name=="prior":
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
            sel,=report["assembly"]["selections"]
            require(report["verification_mode"]=="lean4+machine-model"
                    and sel["evidence"]=="reverse_call_model"
                    and sel["words"]==packets[name]
                    and sel["displaced_sites"]==list(range(37))
                    and report["force_all_checks"]==(name=="prior")
                    and not (report["linked_verified"] or report["caller_verified"]),"reverse evidence")
            require(report["checks_elided"]== (0 if name=="prior" else 61),"caller mask")
            for f in ("portable.lsrw","portable.json"):
                if name!="replay":
                    require((out/f).read_bytes()==(w/"portable"/f).read_bytes(),f)
            print("proved",name,report["proof_ms"],report["elapsed_ms"],flush=True)
        elif name in packets:
            require(report["assembly"]==dict(target="arm64",mode="trusted",functions=["sweep"]),"selection")
        print("built", name, report["checks_emitted"],(out/lib).stat().st_size,flush=True)
        (out/lib).rename(w/lib)
        (out/"walk.rs").rename(w/(name+".rs"))
    require(packets["exact"]!=packets["replay"], "distinct schedules")
    if proved:
        require(packets["exact"]==packets["prior"],"mask control changed words")
        require((w/"prior/selection.lean").read_bytes()==(w/"exact/selection.lean").read_bytes(),
                "mask control changed proof")
    subprocess.run(["clang","-c",HERE/"sweep_reference.s","-o",w/"reference.o"],check=True)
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


def linked(exe,packets):
    data=exe.read_bytes()
    # This assembly input is last in __text. The linker can leave
    # zero padding after it. Check the frozen 17 words and account
    # separately for every trailing word. K symbols have no allowance.
    _,ref=linked_words(data,["_reference_sweep"])["_reference_sweep"]
    require(len(packets["exact"])==17 and ref[:17]==packets["exact"],"hand reference")
    require(all(x=="0x00000000" for x in ref[17:]),"unexpected reference trailer")
    print("reference padding",4*(len(ref)-17))
    syms=subprocess.check_output(["llvm-nm","-n",exe],text=True)
    for line in syms.splitlines():
        if "sweep_compare5solve" in line or line.endswith((" _apply_run"," _reference_sweep")):
            print(exe.name,"Rust comparison",line)
    result=[]
    for name,words in packets.items():
        symbol="_"+name+"___k_reverse_sweep"
        report=require_body(data,symbol,words)
        dest=int(report["address"],16)
        result.append(dest)
        for caller in ("_"+name+"_solve","_"+name+"_try_rows"):
            addr,code=linked_words(data,[caller])[caller]
            calls=[]
            for i,raw in enumerate(code):
                word=int(raw,16)
                if word>>26==0b100101: # BL, PC-relative signed word displacement
                    offset=((word&0x3ffffff)^0x2000000)-0x2000000
                    if addr+4*(i+offset)==dest:
                        calls.append(4*i)
            require(calls, f"{caller} bypassed {symbol}")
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



def lengths(w,path,packet,root,tools,apps):
    from live import retain, summary
    from words import FLAGS
    for name in ("forced","regular"):
        source=walk.carry_sources()["carry"] if name=="forced" else grouped(
            (HERE/"carry.lsrk").read_text(),(HERE/"sweep.lsrk").read_text())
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
        libs=["libcarry.a","libexact.a","forced/lib.a","regular/lib.a"]
        args=FLAGS+["-C","lto=fat","--cfg",'feature="raw_batches"',"sweep_lengths.rs","-o",order]
        args+=["--cfg",'feature="broad"',"-L",f"dependency={tools['ibex_aot'].parent}"]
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


def run(args,w):
    root=args.ibex.resolve()
    libs=engine(root)
    apps=[]
    for app in ("mini-react-runtime","sloppy-react-dashboard"):
        image=w/(app+".ibc")
        subprocess.run([libs["ibex3c"],root/f"bench/apps/{app}.tsx","-o",image],check=True)
        apps.append(image)
    walk.check_model()
    packets=build(w,args.proved)
    witness(w)
    shapes(w)
    subprocess.run(["clang","-O3","-std=c11","-c",HERE/"sweep_call.c","-o",w/"call.o"],check=True)
    walk.compile_engines(root,w,libs,True)
    walk.check_fallback(root,w,libs,apps)
    layouts={}
    for order in ("memory","normal","reverse"):
        exe=walk.link(w,libs,order,True,True,args.proved)
        layouts[order]=walk.inspect(exe,None)+linked(exe,packets)
        subprocess.run([exe,"check",*apps],check=True)
        if order=="memory":
            walk.memory(exe,apps,86)
    # The forced control shares a static library position in both
    # images. Require movement for every primary solver and leaf.
    n=len(layouts["normal"])-int(args.proved)
    require(all(a!=b for a,b in zip(layouts["normal"][:n],layouts["reverse"][:n])),
            "stationary solver or leaf")
    check_proof(w,packets)
    walk.measure(w,apps,86,args.csv)
    if args.lengths:
        lengths(w,args.lengths,packets["exact"],root,libs,apps)


if __name__ == "__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("ibex",type=Path)
    parser.add_argument("--proved",action="store_true")
    parser.add_argument("--csv",type=Path)
    parser.add_argument("--lengths",type=Path)
    with tempfile.TemporaryDirectory() as wd:
        run(parser.parse_args(),Path(wd))
