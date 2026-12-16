"""Build a whole K liveness traversal against the Ibex3 3b2d0647 analyzer."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

from live import HERE, LASER, encoding, engine, observe, require, retain, summary
from words import FLAGS

K = ("plain", "carry", "portable", "exact", "replay")
RUST = dict(flat="false,true", carried="true,true", prepared="false,false")
CRATES = ["control", "tuned", *RUST, *["k"+n for n in K if n != "replay"]]


def variants():
    src = (HERE/"walk.lsrk").read_text()
    public = src.index("// A valid fixed point")
    helper = src.rindex("\n\n", 0, src.index("record Step:")) + 2
    base = src[:helper] + src[public:]
    start = base.index("      if a!=NONE and b==NONE")
    end = base.index("      else:\n", start)+len("      else:\n")
    stop = base.index("    if diff==0:", end)
    slow = base[end:stop]
    plain = base[:start] + "".join(line[2:] for line in slow.splitlines(keepends=True)) + base[stop:]
    # Carry the previous incoming row without taking another view of incoming.
    # A join or handler still takes the ordinary path and refreshes the carry.
    fast = base[start:end].removesuffix("      else:\n")
    before, result = fast.split("        let row=")
    _, result = result.split("        diff=diff|(row.lo|row.hi)\n")
    prev = "    var i=n\n" + "".join(f"    var last{j}:u64=0\n" for j in range(4))
    fast = before.replace("a!=NONE", "a==i+%4")
    for j, field in enumerate("abcd"):
        result = result.replace("row."+field, "new"+str(j))
        fast += f"        let new{j}=last{j}&(defs[i+{j}]^ALL)\n"
        fast += f"        diff=diff|(after[i+{j}]^new{j})\n"
    fast += result + "".join(f"        last{j}={name}\n" for j,name in enumerate("uvwx"))
    fast += "      else:\n" + slow
    fast += "".join(f"        last{j}=incoming[i+{j}]\n" for j in range(4))
    carry = (base[:start]+fast+base[stop:]).replace("    var i=n\n",prev)
    return dict(plain=plain, carry=carry, portable=src, exact=src,
                replay=src.replace("  certify no_alloc\n", ""))


def build(w):
    sources = variants()
    require(tuple(sources) == K, "variant list")
    packet = None
    for name, src in sources.items():
        f = w/"walk.lsrk"
        f.write_text(src)
        d = w/name
        opt = dict(exact=["--prove-asm"], portable=["--portable-blocks"], replay=["--check-asm"])
        lib = "lib"+name+".a"
        args = [LASER,"build",f,"--release",*opt.get(name,[]),"--symbol-prefix", name+"_",
                "--emit-abi", d, "--static-lib", d/lib, "--json"]
        raw = subprocess.check_output(args, text=True)
        r = json.loads(raw)
        if name in ("portable","exact"):
            identity = tuple(r[k+"_blake3"] for k in ("ir","witness","mask"))
            if name == "portable":
                first = identity
            else:
                require(identity == first, "portable evidence changed")
                packet = json.loads(subprocess.check_output([LASER,"query","machine",f,"changed","--proof-input"]))
                [sel] = r["assembly"]["selections"]
                require(sel["words"] == encoding(src) == [c["expected_word"] for c in packet["code"]], "words")
                require(r["prefix_guards"]==3 and r["displaced_prefix_sites"]==12 and
                        all(v["prefix_elements"]==4 for v in sel["views"]), "input guards")
                c = (d/"walk.c").read_text()
                bridge = c.split("static LASER_ALWAYS_INLINE uint32_t exact_changed(")[-1]
                start = bridge.split(" {\n",1)[1]
                guards = "".join(f'    _Static_assert(sizeof(*l_{j}.ptr) == 8, "machine input width");\n'
                                 f'    if (l_{j}.len < 4u) return LASER_TRAP_BOUNDS;\n' for j in range(3))
                require(start.startswith(guards), "unconditional guards before loads")
        print(name, r.get("lean_ir", r.get("lean_approved")), r.get("checks_emitted"),
              r.get("proof_ms"), r.get("elapsed_ms"), sum(x.stat().st_size for x in d.iterdir()),
              (d/lib).stat().st_size, flush=True)
        (d/lib).rename(w/lib)
        (d/"walk.rs").rename(w/(name+".rs"))
    return packet


# @ref LLP 0046.037#revision — every API here lives in the disposable
# directory. Use the untouched loop for reference snapshots and time
# the original preparation separately without instruments in that loop.
HOOKS = """
#[path="../../walk_graph.rs"]
pub mod flow;

pub fn isolated(f:&FuncAnalysis)->(Vec<RegSet>,Vec<RegSet>,BTreeMap<usize,usize>){
    compute_liveness(&f.insts,&f.handlers,f.meta.num_regs)
}

pub fn self_edge() {
    let row = Inst { pc: 0, len: 4, op: DecodedOp::JTrue { cond: 255, target: 0 } };
    let (before,after,_)=compute_liveness(&[row],&[],256);
    let mut want=RegSet::EMPTY;
    want.insert(255);
    assert_eq!((before,after),(vec![want],vec![want]));
}
"""

REPLACE = """
    let Some((g,map))=flow::prepare(insts,handlers,num_regs) else {
        return original_liveness(insts,handlers,num_regs);
    };
    let mut state=g.empty();
    let bound=g.budget();
    let passes=RUN;
    assert!(passes>0 && passes<=bound);
    let [xs,ys]=state.map(|rows|rows.into_iter().map(RegSet).collect());
    (xs,ys,map)
}
"""

CALL = """selected::solve(g.rows.as_flattened(),g.edges.as_flattened(),
    g.defs.as_flattened(),g.uses.as_flattened(),
    incoming.as_flattened_mut(),after.as_flattened_mut(),bound).unwrap()"""


def analyzer(text, name):
    i = text.index("fn compute_liveness(")
    j = text.index("#[cfg(test)]",i)
    header,loop = text[i:j].split("    let n = insts.len();")
    prep = "    let n = insts.len();"+loop.split("    let mut live_in")[0]
    body = text+HOOKS
    case = text[text.index("    fn liveness_preserves_dst"):].rsplit("\n}",1)[0]
    body += case.replace("    fn liveness_preserves_dst_when_live_in_exception_handler","\npub fn exception_case")
    if name=="control":
        trace = text[i:j].replace(header, "pub fn trace(f:&FuncAnalysis)->Vec<flow::State>{\n"
            "let (insts,handlers,num_regs)=(&f.insts,&f.handlers,f.meta.num_regs);let mut log=vec![];\n")
        # Capture only between sweeps. Do not instrument the timed copy.
        trace = trace.replace("        if !changed {","        log.push([&live_in,&live_after].map(|s|s.iter().map(|r|r.words()).collect()));\n        if !changed {")
        trace = trace.replace("    (live_in, live_after, pc_to_idx)", "    log")
        return body+trace+"""pub fn original_prepare(f:&FuncAnalysis)->impl Sized {
            let (insts,handlers,num_regs)=(&f.insts,&f.handlers,f.meta.num_regs);
            """+prep+"(pc_to_idx,uses,defs,succs,exc_targets)\n}\n"
    if name=="tuned":
        return body[:i]+(HERE/"walk_tuned.rs").read_text()+body[j:]
    body += "\n"+text[i:j].replace("fn compute_liveness(","fn original_liveness(")
    if name in RUST:
        call = f"flow::solve::<{RUST[name]}>(&g,&mut state,bound)"
    else:
        body += f'\n#[allow(unused_imports)] #[path="../../{name[1:]}.rs"] mod selected;\n'
        call = "{let [incoming,after]=&mut state;"+CALL+"}"
    return body[:i]+header+REPLACE.replace("RUN",call)+body[j:]


def compile_engines(root, w, libs):
    src = w/"ibex-aot/src"
    shutil.copytree(root/"crates/ibex-aot/src",src)
    (w/"ibex-vm").symlink_to(root/"crates/ibex-vm",target_is_directory=True)
    path = src/"analyze.rs"
    text = path.read_text()
    require(hashlib.sha256(text.encode()).hexdigest() ==
            "2e7d2b5ec8bf17b2fa10ca927d1e8c85dc5f0eb2e1c99fe9df9c0678fdb7c2d4", "review analyzer")
    deps = libs["ibex_aot"].parent
    [libc] = deps.glob("liblibc-*.rlib")
    for file in ("walk_graph.rs","pairs.rs","walk.rs"):
        shutil.copy(HERE/file,w)
    for name in CRATES:
        path.write_text(analyzer(text,name))
        args = FLAGS+["--crate-name",name,"--crate-type=rlib","-C","linker-plugin-lto",
                     "-L",f"dependency={deps}","--extern","libc="+str(libc),
                     "--extern","ibex_bc="+str(libs["ibex_bc"])]
        subprocess.run(args+[src/"lib.rs"],cwd=w,check=True)
        libs[name]=w/f"lib{name}.rlib"
        print("built",name,flush=True)


def link(w, libs, order):
    cmd = FLAGS + ["-C", "lto=fat", "-L", f"dependency={libs['ibex_aot'].parent}", "-L", "."]
    if order == "memory":
        cmd += ["--cfg", 'feature="memory"']
    crates = ["ibex_bc", "ibex_aot", *CRATES]
    for k in (crates[::-1] if order == "reverse" else crates):
        cmd += ["--extern", f"{k}={libs[k]}"]
    for n in (K[::-1] if order == "reverse" else K):
        cmd += ["-l", "static=" + n]
    for f in ("walk_checks.rs","walk.rs"):
        shutil.copy(HERE/f,w)
    exe = w/order
    subprocess.run(cmd+["walk.rs","-o",exe],cwd=w,check=True)
    return exe


def check_model():
    result = subprocess.check_output(["lean","-DwarningAsError=true",HERE/"Walk.lean"],
                                     cwd=HERE.parents[2]/"lean/LaserCheck",text=True)
    expected = [f"'Ibex.Walk.{theorem}' depends on axioms: [propext, Classical.choice, Quot.sound]"
                for theorem in ("stop","convergence")]
    require(result.strip().splitlines()==expected, result)
    print(result.strip(),flush=True)


def check_fallback(root, w, libs, apps):
    # Trigger the same preparation failures on small graphs, without
    # perturbing the timed bodies or exhausting the host's memory.
    text = (root/"crates/ibex-aot/src/analyze.rs").read_text()
    i = text.index("fn compute_liveness(")
    normal = text[text.index("pub(crate) fn op_normal_succs("):i]
    original = text[i:text.index("#[cfg(test)]",i)]
    header = original.split("    let n = insts.len();")[0]
    source = """#![allow(dead_code)]
use ibex_aot::analyze::*;
use ibex_bc::ExceptionHandler;
use std::collections::BTreeMap;
// This test is outside the module where the tuple constructor is private.
fn rebuild(row:[u64;4])->RegSet {
    let mut out=RegSet::EMPTY;
    for r in 0..=255u8 {
        if row[(r>>6) as usize] & (1<<(r&63))!=0 {out.insert(r);}
    }
    out
}
""" + normal + original.replace("fn compute_liveness(", "fn original_liveness(")
    for name,width in [("rows",4),("edges",2)]:
        graph = (HERE/"walk_graph.rs").read_text()
        anchor = "    u32::try_from(n).ok()?.checked_mul(width)"
        require(graph.count(anchor)==1,"check representation limit")
        graph = graph.replace(anchor, f"    if width=={width} && n>0 {{return None;}}\n"+anchor)
        (w/f"{name}_limit.rs").write_text(graph)
        source += f'mod {name} {{use super::*; #[path="../{name}_limit.rs"] mod flow;\n'
        (w/name).mkdir()
        # The first call can only fall back on a nonempty function.
        # The second must also encounter at least one real handler.
        source += header.replace("fn compute_liveness(","pub fn run(") + REPLACE.replace(".map(RegSet)",".map(rebuild)").replace("RUN",
            "flow::solve::<false,true>(&g,&mut state,bound)").replace(
                "return original_liveness", "HITS.fetch_add(1,std::sync::atomic::Ordering::Relaxed); return original_liveness")
        source += """pub static HITS:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
}
"""
    source += """
fn main(){
    for path in std::env::args().skip(1){
        let input=std::fs::read(path).unwrap();
        let m=ibex_bc::verify_module_header(&input).unwrap();
        for id in 0..m.header.num_functions {
            let f=analyze_function(&m,id).unwrap();
            for run in [rows::run,edges::run] {
                let (x,y,map)=run(&f.insts,&f.handlers,f.meta.num_regs);
                assert_eq!((&x,&y,&map),(&f.live_in,&f.live_after,&f.pc_to_idx));
            }
        }
        for which in [&rows::HITS,&edges::HITS] {
            let hits=which.swap(0,std::sync::atomic::Ordering::Relaxed);
            assert!(hits>0);
            println!("forced fallback {hits}");
        }
    }
}
"""
    (w/"fallback.rs").write_text(source)
    cmd = FLAGS+["-C","lto=fat","-L",f"dependency={libs['ibex_aot'].parent}"]
    for lib in ("ibex_bc","ibex_aot"):
        cmd += ["--extern", f"{lib}={libs[lib]}"]
    subprocess.run(cmd+["fallback.rs"],cwd=w,check=True)
    subprocess.run([w/"fallback",*apps],check=True)


def inspect(exe, packet):
    data = exe.read_bytes()
    symbols = subprocess.check_output(["llvm-nm","-n",exe],text=True)
    rust = [s.split()[-1] for s in symbols.splitlines()
            if s.endswith("7analyze16compute_liveness") or "7analyze4flow5solve" in s]
    require(any("control7analyze16" in s for s in rust), "missing Rust comparison")
    addresses = []
    for symbol in [f"_{name}_solve" for name in K]+rust:
        if symbol in ("_exact_solve","_replay_solve"):
            found = observe(data,[packet],symbol)
            print(symbol,found["word_matches"][0]["offsets"],found["sha256"])
        out = subprocess.check_output(["llvm-objdump","--disassemble-symbols="+symbol,exe],text=True)
        ops = re.findall(r"^[0-9a-f]+:\s+[0-9a-f]{8}\s+(.+)",out,re.M)
        require(ops,symbol)
        address = re.search(r"^([0-9a-f]+) <",out,re.M).group(1)
        if symbol.endswith("_solve"):
            addresses.append(address)
        frame = re.search(r"\bsub\s+sp, sp, #(0x[0-9a-f]+|\d+)",out)
        print(exe.name,symbol,address,len(ops)*4,"bytes",frame[1] if frame else "-","explicit sub",
              sum("[sp" in s or "[x29" in s for s in ops),"frame references",
              sum(s.startswith(("b.","cb","tb")) for s in ops),"conditional branches",flush=True)
    return addresses


def memory(exe, apps):
    records = {}
    for line in subprocess.check_output([exe,"memory",*apps],text=True).splitlines():
        tag,app,case,side,count,peak = line.split()
        key = app,case,side
        require(tag=="memory" and side in ("Rust","K") and key not in records,line)
        records[key] = (int(count),int(peak))
        if case.startswith("rows_"):
            require(records[key]==(0,0),line)
        if case.startswith("rows_") or "_direct_" in case:
            require(records[key]==records[app,case,"Rust"],line)
    require(len(records)==78*2*2,"memory coverage")
    for app,case,side in records:
        if side=="Rust":
            print("memory",app,case,*[records[app,case,s] for s in ("Rust","K")])


def run(args,w):
    root = args.ibex.resolve()
    libs = engine(root)
    apps = []
    for app in ("mini-react-runtime","sloppy-react-dashboard"):
        output = w/(app+".ibc")
        subprocess.run([libs["ibex3c"],root/f"bench/apps/{app}.tsx","-o",output],check=True)
        apps.append(output)
    check_model()
    packet = build(w)
    compile_engines(root,w,libs)
    check_fallback(root,w,libs,apps)
    layouts = {}
    for order in ("memory","normal","reverse"):
        exe = link(w,libs,order)
        layouts[order] = inspect(exe,packet)
        subprocess.run([exe,"check",*apps],check=True)
        if order=="memory":
            memory(exe,apps)
    require(all(a != b for a,b in zip(layouts["normal"], layouts["reverse"])),
            "a K solver did not move")
    if args.csv:
        rows = []
        for i in range(9):
            for order in (("normal","reverse") if i%2==0 else ("reverse","normal")):
                for line in subprocess.check_output([w/order,str(i),*apps],text=True).splitlines():
                    tag,*parts = line.split()
                    require(tag=="ns" and parts[2]==str(i),line)
                    rows.append([order,*parts])
                print("timed",order,i,flush=True)
        require(len(rows)==78*2*2*9*12,"time pairs")
        retain(args.csv,rows)
        summary(rows)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("ibex",type=Path)
    parser.add_argument("--csv",type=Path)
    with tempfile.TemporaryDirectory() as wd:
        run(parser.parse_args(),Path(wd))
