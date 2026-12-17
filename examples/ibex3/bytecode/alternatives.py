"""LLP 0047. Derive alternative K sources and compare to the same Ibex3 calls."""
import argparse
from collections import Counter
import csv
import json
from pathlib import Path
import random
import shutil
import statistics as stats
import subprocess
import tempfile

import sweep
from sweep import HERE, LASER, engine, require, walk
from words import FLAGS

APPS = ("mini-react-runtime", "sloppy-react-dashboard")
LEAN = HERE.parents[2] / "lean/LaserCheck"


def prefixes(w):
    for line in (w / "solver.cases").read_text().splitlines():
        left, right = line.split(" => ")
        graph, edges, defs, uses, incoming, after, limit = map(json.loads, left.split())
        result, new, tail = map(json.loads, right.split())
        yield graph, edges, defs, uses, limit, result, new, tail


# @ref LLP 0047.000#revision — check targets against the actual prior
# state. Measure this upper bound separately from the cheap static test.
def opportunities(w):
    total = Counter()
    counts = (66, 47)  # pinned modules, also checked by the native driver
    app = 0
    for g, e, defs, uses, limit, result, new, tail in prefixes(w):
        if limit == 0:
            n = len(g) // 4
            before = new
            targets = set()
            simple = not e
            for i in range(0, len(g), 4):
                a, b, lo, hi = g[i:i+4]
                simple &= a > i and b > i
                targets.update(t for t in [a, b, *e[lo:hi:2]] if t <= i)
            width = max([j % 4 + 1 for j, u in enumerate(uses) if u] or [1])
            saved = None
            logical = 0
            continue
        if limit > logical + 1:  # final large-budget repeat
            require(result == logical and state == (new, tail), "full solve")
            total["functions"] += 1
            total["rows"] += n
            total["visits"] += n * logical
            total["exact"] += n * int(saved is not None)
            total["static"] += n * int(simple and logical > 1)
            total["width"+str(width)] += n * logical
            if total["functions"] == counts[app]:
                require(total["rows"] == (3808, 3133)[app], "app size")
                print("opportunity", APPS[app], dict(total))
                app += 1
                total = Counter()
            continue
        logical = limit
        if saved is not None:
            require(result == saved and state == (new, tail), "prediction failed")
        if not result and all(before[t:t+4] == new[t:t+4] for t in targets):
            saved = limit+1
        before, state = new, (new, tail)
        for j, word in enumerate(new):
            require(word == (tail[j] | uses[j]), "row equation")
            require(j % 4 < width or word == tail[j] == 0, "closure")
    require(app == len(APPS) and not total, "app partition")

def edit(src, old, new):
    require(src.count(old) == 1, "source drift at " + old)
    return src.replace(old, new)


def skip(src):
    # NONE is greater than every valid position. A flat handler walk
    # cannot establish that every handler target is forward.
    validator, solve = src.split("// A valid fixed point")
    validator = edit(validator, "-> bool:", "-> u32:")
    validator = validator.replace("return false", "return 0")
    validator = edit(validator, "  var end:u32=0",
                     "  var kind:u32=2\n  if edges.len!=0: kind=1\n  var end:u32=0")
    validator = edit(validator, "    if a!=NONE", "    if a<=i or b<=i: kind=1\n    if a!=NONE")
    validator = edit(validator, "return true", "return kind")
    solve = edit(solve, "if not valid(graph:,edges:): return ALL",
                 "let kind=valid(graph:,edges:)\n  if kind==0: return ALL")
    solve = edit(solve, "==0: return passes", """==0: return passes
    if kind==2:
      if passes==limit: return 0
      return passes+%1""")
    return validator+"// A valid fixed point"+solve


def predicate(src):
    # @ref LLP 0047.003#revision — on later passes compare after.
    src = edit(src, "    first=first|uses[p]\n", "") if "    first=first|uses[p]" in src else src
    start = src.index("      diff=diff|")
    end = src.index("      old[0]=")
    return src[:start] + """      if passes==1:
        diff=diff|p|q|r|s
      else:
""" + "".join("  "+s for s in src[start:end].splitlines(True)) + src[end:]


def narrow(src):
    # @ref LLP 0047.004#revision — omitted words stay zero in both edits.
    src = edit(src, "  var first:u64=0", "  var high:u64=0\n  var first:u64=0")
    src = edit(src, "    first=first|uses[p]",
               "    first=first|uses[p]\n    if (p&3)!=0: high=high|uses[p]")
    exit_code = src[src.index("    if ((diff"):src.rindex("  return 0")]
    body = """  if high==0:
    var turn:u64=0
    while turn<limit:
      turn=turn+%1
      var delta=first
      first=0
      var prev:u64=0
      var t=n
      while t>=4:
        invariant t<=n
        t=t-4
        let left=graph[t]
        let right=graph[t+1]
        var bits:u64=0
        if left==t+4: bits=prev
        else:
          if left!=NONE: bits=incoming[left]
        if right!=NONE: bits=bits|incoming[right]
        bits=bits&(defs[t]^ALL)
        var cursor=graph[t+2]
        let stop=graph[t+3]
        while stop-cursor>=2:
          invariant cursor<=stop
          let target=edges[cursor]
          let reg=edges[cursor+1]
          var value=incoming[target]
          if reg<64: value=value&((as_u64(1)<<(reg&63))^ALL)
          bits=bits|value
          cursor=cursor+2
        prev=bits|uses[t]
        delta=delta|(bits^after[t])
        after[t]=bits
        incoming[t]=prev
""" + "".join("  "+s for s in exit_code.replace("((diff|diff1)|(diff2|diff3))", "delta").replace("passes","turn").splitlines(True)) + "    return 0\n"
    return edit(src, "  var passes:u64=0", body+"  var passes:u64=0")


def specialize(src):
    # One private caller. Bit 0 means forward only, 1 means high
    # words are present, 2 means at least one use. Preserve limit.
    src = edit(src, "limit: u64)", "limit: u64, facts: u32)")
    return src[:src.index("  let kind=valid")] + """  let kind=1+(facts&1)
  let high=facts&2
  var first=as_u64(facts&4)
""" + src[src.index("  if high==0:"):]


def single(src):
    # With no handlers, strict forward order and one active word, a
    # single sweep suffices. Use the known nonempty-use flag for the
    # logical pass count. No read of a previous output or convergence OR.
    start = src.index("      var prev:u64=0")
    loop = src[start:src.index("        var cursor=",start)]
    loop += "        prev=bits|uses[t]\n        after[t]=bits\n        incoming[t]=prev\n"
    path = """  if high==0 and kind==2:
    if limit==0: return 0
    if first==0: return 1
""" + "".join(line[2:] for line in loop.splitlines(True)) + """    if limit==1: return 0
    return 2
"""
    return edit(src,"  if high==0:\n",path+"  if high==0:\n")


def scheduled():
    # Preserve the uniform checked Rust traversal, including whole-row
    # loads and its four independent reductions. Add only the skip exit.
    src = (HERE/"walk_graph.rs").read_text()
    body = src[src.index("    for pass in 1..=limit",src.index("pub fn scheduled(")):]
    return """fn wide(g:&Graph,state:&mut State,limit:u64,mut change:Row,forward:bool)->u64 {
    let n=g.rows.len();
    let [incoming,after]=state;
    assert_eq!(incoming.len(),n);
    assert_eq!(after.len(),n);
    assert_eq!(g.defs.len(),n);
    assert_eq!(g.uses.len(),n);
""" + edit(body,"        change = [0; 4];",
           "        if forward {return if pass<limit {pass+1}else{0}}\n        change = [0; 4];")


def builder():
    src = (HERE/"walk_graph.rs").read_text()
    src = src[src.index("pub fn prepare("):src.index("impl Graph")]
    src = edit(src, "pub fn prepare(", "fn construct(")
    src = edit(src, "usize>)>", "usize>, u32)>")
    src = edit(src, "    let n = insts.len();",
               "    use flow::words;\n    let mut any=[0u64;4];\n"
               "    let mut forward=true;\n    let n = insts.len();")
    src = edit(src, "        g.uses.push(u.words());",
               "        for j in 0..4 { any[j] |= u.words()[j] }\n"
               "        g.uses.push(u.words());")
    src = edit(src, "        let start = words",
               "        forward &= a.is_none_or(|v|v>i) && b.is_none_or(|v|v>i);\n"
               "        let start = words")
    return edit(src, "    Some((g, map))", """
    let facts=u32::from(forward && g.edges.is_empty()) |
        (u32::from(any[1..]!=[0;3])<<1) | (u32::from(any!=[0;4])<<2);
    Some((g,map,facts))""")


def sources():
    src = walk.carry_sources()["carry"]
    valid = "  if not valid(graph:,edges:): return ALL\n"
    clean = "    if (incoming[p]|after[p])!=0: return ALL\n"
    built = edit(src, valid, "")
    fresh = edit(src, clean, "")
    private = edit(built, clean, "")
    first = edit(private, "  for p in 0..<n:\n    first=first|uses[p]\n", "")
    # Run the portable row kernel separately, with assembly removed.
    run = (HERE/"carry.lsrk").read_text().split("const NONE:")[0]
    run = "".join(line for line in run.splitlines(True) if "unsafe asm" not in line)
    return dict(base=src, skip=skip(src), thin=narrow(src), joint=narrow(skip(src)),
                first=predicate(src), built=built, fresh=fresh, trusted=private,
                folded=predicate(first), straight=run, specialized=specialize(narrow(skip(src))),
                single=single(specialize(narrow(skip(src)))))


def build_k(w):
    for name, text in sources().items():
        path = w / (name+".lsrk")
        path.write_text(text)
        out = w / name
        p = json.loads(subprocess.check_output(
            [LASER, "build", path, "--release", "--symbol-prefix", name+"_",
             "--emit-abi", out, "--static-lib", out/("lib"+name+".a"), "--json"]))
        require(p["verification_mode"] == "lean4", "unexpected verification path")
        require("LASER_TRAP_FUEL" not in (out/(name+".c")).read_text(), "native debit")
        shutil.copy(out/(name+".rs"), w)
        shutil.copy(out/("lib"+name+".a"), w)
        print("built", name, p["checks_elided"], p["checks_emitted"],
              round(p["elapsed_ms"], 2), (w/("lib"+name+".a")).stat().st_size, flush=True)

def addresses(exe):
    lines = subprocess.check_output(["nm","-n",exe],text=True).splitlines()
    return {fields[2]:fields[0] for line in lines if len(fields:=line.split())==3
            and fields[1] in ("t","T") and ("7control7analyze" in fields[2]
            or fields[2].startswith(("_laser_view_", "_view_checked", "_hinted_checked")) or fields[2].endswith(("_quick","_solve","_run","_laser_trial","_measured_limited","_frame_trial","_laser_site","_local_site","_trial_begin")))}


def build_driver(root, w, libs, *, callers=False, handoff=False, construction=False, validated=False, borrowed=False, writer=False, extents=(), fields=False, reuse=False, authored=False, packed=False, adjacent=False):
    src = w/"ibex-aot/src"
    shutil.copytree(root/"crates/ibex-aot/src", src)
    (w/"ibex-vm").symlink_to(root/"crates/ibex-vm", target_is_directory=True)
    path = src/"analyze.rs"
    text = path.read_text()
    require(sweep.hashlib.sha256(text.encode()).hexdigest() ==
            "2e7d2b5ec8bf17b2fa10ca927d1e8c85dc5f0eb2e1c99fe9df9c0678fdb7c2d4",
            "use Ibex3 3b2d0647")
    path.write_text(walk.analyzer(text, "control", True) +
                    '\n#[path="../../alternatives.rs"] pub mod alternatives;\n')
    for f in ("alternatives.rs","pairs.rs","alt_vector.c"):
        shutil.copy(HERE/f,w)
    # Identical generated ABI wrappers for the two simple row kernels.
    (w/"vector.rs").write_text((w/"straight.rs").read_text().replace("straight_run","vector_run"))
    methods = []
    for name in [*sources(),"vector"]:
        methods.append(f'mod {name};')
        if name in ("specialized","single"):
            continue
        if name in ("straight","vector"):
            alias = "kline" if name=="straight" else "cline"
            call = f"let _=bound;{name}::run(g.defs.as_flattened(),g.uses.as_flattened(),incoming.as_flattened_mut(),after.as_flattened_mut()).unwrap()"
        else:
            alias = name
            call = walk.CALL.replace("selected::", name+"::")
        methods.append(f'fn {alias}(g:&Graph,s:&mut State,bound:u64)->u64 {{let [incoming,after]=s;{call}}}')
    compact = (HERE/"walk_compact.rs").read_text().replace("compute_liveness(","compact_live(")
    methods.append("use super::{Inst,ExceptionHandler,op_normal_succs,op_use_def,compute_liveness as original_liveness};")
    methods.append("use std::collections::BTreeMap;")
    methods.extend([builder(),scheduled()])
    (w/"variants.rs").write_text("\n".join(methods)+"\n"+compact)
    start = "run"
    if callers:
        start = "compare_callers"
        with (w/"alternatives.rs").open("a") as out:
            out.write((HERE/"caller_pairs.rs").read_text())
    if borrowed:
        start = "compare_borrowed"
        shutil.copy(HERE/"borrowed_pairs.rs", w)
        if writer:
            start = "compare_writer"
            with (w/"borrowed_pairs.rs").open("a") as f:
                f.write((HERE/"writer_pairs.rs").read_text())
                if authored:
                    from authored import include_trial
                    start = "compare_packed" if packed else "compare_authored"
                    include_trial(f, w, packed, adjacent)
                elif fields:
                    start = "compare_fields"
                    f.write((HERE/"field_pairs.rs").read_text())
                if extents:
                    start = "compare_extents"
                    shutil.copy(HERE/"writer_pairs.rs", w)
                    f.write((HERE/"extent_pairs.rs").read_text())
        with (w/"alternatives.rs").open("a") as out:
            out.write('\n#[path="borrowed_pairs.rs"] mod borrowed_pairs;\npub use borrowed_pairs::'+start+';\n')
    if construction:
        start = "compare_construction"
        shutil.copy(HERE/"construction_pairs.rs", w)
        with (w/"alternatives.rs").open("a") as out:
            out.write('\n#[path="construction_pairs.rs"] mod construction_pairs;\npub use construction_pairs::compare_construction;\n')
    (w/"main.rs").write_text("fn main(){control::analyze::alternatives::"+start+"()}\n")
    deps = libs["ibex_aot"].parent
    [libc] = deps.glob("liblibc-*.rlib")
    subprocess.run(["clang","-std=c11","-O3","-c","alt_vector.c"],cwd=w,check=True)
    common = FLAGS + ["-L", f"dependency={deps}", "-L", ".", "--cfg", 'feature="broad"']
    if adjacent:
        common += ["--cfg",'feature="adjacent"']
    if packed:
        common += ["--cfg",'feature="packed"']
    if reuse:
        common += ["--cfg",'feature="reuse"']
    if validated:
        common += ["--cfg", 'feature="validated"']
    if handoff:
        common += ["--cfg", 'feature="handoff"']
    for mode in ("normal","reverse","memory"):
        args = common + ["--crate-name","control","--crate-type=rlib","-C","linker-plugin-lto",
                         "--extern",f"libc={libc}","--extern",f"ibex_bc={libs['ibex_bc']}"]
        if construction and mode == "normal":
            from construction import ownership
            ownership(w, [*args, "--emit=metadata", src/"lib.rs"])
        if mode == "memory":
            args += ["--cfg",'feature="memory"']
        if mode != "reverse":
            subprocess.run([*args,src/"lib.rs"],cwd=w,check=True)
        cmd = common+["-C","lto=fat","--extern","control=libcontrol.rlib","main.rs","-o",mode]
        names = list(sources())
        if borrowed:
            names.extend(["view","hinted",*extents])
            if fields:
                names.append("entryfields")
        if callers:
            names += ["limited", "measured"]
        if construction:
            names.extend(["construction", "both_abi", "geometry_abi", "scratch_abi", "neither_abi"])
        if validated:
            names.extend(["shared_abi", "repeat_abi"])
        for name in names[::-1] if mode=="reverse" else names:
            cmd += ["-l","static="+name]
        cmd += ["-C","link-arg=alt_vector.o"]
        if mode == "reverse":
            # Reorder the Rust consumers, too. A different archive order
            # alone can leave every hot Rust address unchanged.
            before = addresses(w/"normal")
            (w/"order").write_text("\n".join(reversed(list(before)))+"\n")
            cmd += ["-C","link-arg=-Wl,-order_file,order"]
        if authored:
            from authored import record_inputs
            record_inputs(w, mode, args, cmd)
        subprocess.run(cmd,cwd=w,check=True)
        if mode == "reverse":
            after = addresses(w/mode)
            terms = ("5fused", "_specialized_solve", "4flow7prepare", "_base_solve")
            if callers:
                terms = ("4flow7prepare", "_base_solve", "_laser_trial", "_measured_limited")
            if handoff:
                terms = (*terms[:-1], "_frame_trial", "_laser_site", "_measured_quick", "_registers_quick", "_local_site", "_local_quick", "_wide_quick")
            if construction:
                terms = ("5fused", "4flow7prepare", "16compute_liveness", "6inputs5solve",
                         "12alternatives4wide", "_specialized_solve", "_laser_trial", "_local_site",
                         "_both_quick", "_geometry_quick", "_scratch_quick", "_neither_quick")
            if borrowed:
                terms = (*terms, "16compute_liveness", "_view_checked", "_hinted_checked", "_laser_view_")
            if authored:
                terms = (*terms, "_authored_trial_begin", "_authored_local_site")
                if adjacent:
                    terms = (*terms, "_incumbent_trial_begin", "_incumbent_local_site",
                             "8authored6expert", "8authored9same_rust", "8authored15integrated_call")
                if packed:
                    terms = (*terms, "_packed_trial_begin", "_packed_local_site")
            elif fields:
                terms = (*terms, "_prior_quick", "_scanned_quick", "_loaded_quick",
                         "_prior_trial_begin", "_loaded_trial_begin", "_scanned_trial_begin")
            if reuse:
                terms = (*terms, "_walked_quick", "_reused_quick", "_walked_trial_begin", "_reused_trial_begin")
            if validated:
                terms = (*terms, "_shared_quick", "_repeat_quick")
            for term in terms:
                hits = [k for k in before if term in k]
                require(hits and all(before[k]!=after[k] for k in hits), "fixed placement "+term)
                print("positions",term,[(before[k],after[k]) for k in hits])
        apps = [w/(app+".ibc") for app in APPS]
        subprocess.run([w/mode,"check",*apps],check=True)
        print("tested",mode,flush=True)

def measure(w, out, count=15, comparisons=46):
    apps = [w/(app+".ibc") for app in APPS]
    mem = subprocess.check_output([w/"memory","memory",*apps],text=True)
    # The shared harness uses historical Rust/K labels for left/right.
    # These pairs can compare two variants in the same language.
    mem = mem.replace(" Rust ", " left ").replace(" K ", " right ")
    out.with_suffix(".memory").write_text(mem)
    samples = {}
    for i in range(count):
        for mode in (("normal","reverse") if i%2==0 else ("reverse","normal")):
            lines = subprocess.check_output([w/mode,str(i),*apps],text=True)
            for line in lines.splitlines():
                unit, app, case, pid, k, a, b = line.split()
                row = samples.setdefault((mode,app,case,int(pid)), [])
                require(unit=="ns" and i==int(pid) and len(row)==int(k)*2, "sample order")
                row.extend([int(a),int(b)])
    with out.open("w") as f:
        writer = csv.writer(f,lineterminator="\n")
        writer.writerow(["order","app","comparison","process"]+
                        [x+str(j) for j in range(12) for x in ("left","right")])
        for keys, vals in samples.items():
            require(len(vals)==24, "incomplete pairs")
            writer.writerow([*keys,*vals])
    require(len(samples)==count*2*2*comparisons, "missing comparisons")


def summarize(out):
    samples = {}
    with out.open() as f:
        reader = csv.reader(f)
        next(reader)
        for order, app, case, _, *data in reader:
            values = list(map(int,data))
            samples.setdefault((case,app,order),[]).append(
                stats.median(b/a for a,b in zip(values[::2],values[1::2])))
    for key, vals in sorted(samples.items()):
        r = random.Random(47)
        boot = sorted(stats.median(r.choices(vals,k=len(vals))) for _ in range(10000))
        print(*key, *(round(v,3) for v in (stats.median(vals),boot[249],boot[9749])))

def query(w, name, graph, cases=None, fail=None, budgets=(10000000,10000000)):
    path = w/"input.lsrm"
    path.write_text(graph)
    command = [LASER,"query","region",HERE/(name+".lsrk"),path,"--strict","--json"]
    if cases:
        command.extend(["--replay",cases,"--budgets",*map(str,budgets)])
    result = subprocess.run(command,stdout=subprocess.PIPE,text=True)
    p = json.loads(result.stdout)
    require(not (p["proved"] or p["linked"] or p["selectable"]), "query status")
    if fail:
        require(result.returncode != 0 and fail in p["error"], str(p.get("error")))
        return
    require(result.returncode == 0 and not p["diagnostics"], str(p.get("error")))
    return p


def transition(w, name, text, cases, count, start, end, exits, baseline=None):
    p = query(w,name,text,cases)
    code = p["code"]
    require(p["pilot_cases"]==p["expected_cases"]==count, "coverage")
    words = [i["word"] for i in code]
    require(words==sweep.assembled(w,text.split("  start:\n",1)[1]), "encoding")
    require(all(site["offset"]==4*i for i,site in enumerate(code)), "position")
    if baseline is not None:
        require(len(baseline)==len(code) and
                all(a["word"]==b["word"] for a,b in zip(baseline,code)
                    if not start<=a["offset"]<end), "outside edit")
    for site in code:
        for edge in site["edges"]:
            to = edge["to"]
            if to is not None and start < to < end:
                require(edge["kind"]=="fallthrough" and site["offset"]+4==to, "interior entry")
            if start <= site["offset"] < end and not start <= to < end:
                require(to in exits, "unmodelled exit")
    for pc,label in exits.items():
        site = code[pc//4]
        live = set(site["live_in"])
        require(site["label"]==label and live.isdisjoint({"N","Z","C","V"}), "live flags")
        require(label!="invalid" or "x8" not in live, "live rejecting count")
    return code


def statement(tag, code, ops, solver=True):
    block,pc,claim = ("solver",208,"Correct") if solver else ("joinLoop",96,"Countdown")
    words = "["+",".join(x["word"] for x in code[pc//4:pc//4+len(ops)])+"]"
    return f"""
theorem {tag} : {claim} {words} := by
  have h : program {block} {pc} {words} = [{','.join('.'+o for o in ops)}] := by decide
  unfold {claim} execute
  rw [h]
  intros
  rfl
#print axioms {tag}
"""


def schedules(w):
    # @ref LLP 0047.001#review-resolution — independent local relations.
    graph = (HERE/"solver.lsrm").read_text()
    old = "b.hs invalid\n    subs x8, x8, #2\n    b.ne validate_edges"
    new = "sub x8, x8, #2\n    b.hs invalid\n    cbnz x8, validate_edges"
    moved = edit(graph,old,new)
    wrong = edit(graph,old,new.replace("sub ","subs "))
    args = (w/"solver.cases",521,208,224,{196:"validate_edges",224:"clean",564:"invalid"})
    base = transition(w,"carry",graph,*args)
    other = transition(w,"carry",moved,*args,base)
    require([x["word"] for x in base[49:52]]==["0xb840856c","0x37000b6c","0x37080b4c"],
            "changed load or alignment tests")
    require(base[147]["memory"]["span"] and base[147]["memory"]["bytes"]==32
            and base[147]["memory"]["view"]=="incoming", "span premise")
    query(w,"carry",wrong,args[0],":3: result 0:")
    try:
        transition(w,"carry",edit(moved,"  invalid:\n    mov x0, #0",
                                   "  invalid:\n    lsr w0, w8, #0"),*args)
    except ValueError as error:
        require("live rejecting count" in str(error),str(error))
    else:
        raise AssertionError("accepted observable change")
    join = (HERE/"join.lsrm").read_text()
    shifted = edit(join,"subs x5, x5, #1\n    b.ne row","sub x5, x5, #1\n    cbnz x5, row")
    args = (w/"join.cases",1095,96,104,{4:"row",104:"done"})
    a = transition(w,"join",join,*args)
    b = transition(w,"join",shifted,*args,a)
    bad = query(w,"carry",wrong)["code"]
    bad_words = "["+",".join(i["word"] for i in bad[52:56])+"]"
    proof = (HERE/"Alternatives.lean").read_text()+"\nopen Alternatives\n"
    proof += statement("original",base,["cmp","hs","subs","ne"])
    proof += statement("rescheduled",other,["cmp","sub","hs","cbnz"])
    proof += statement("oldCount",a,["subs","ne"],False)
    proof += statement("newCount",b,["sub","cbnz"],False)
    proof += f"""
theorem counterexample : ¬ Correct {bad_words} := by
  intro h
  have impossible := h 0 4 2 false false
  revert impossible
  decide
#print axioms Alternatives.confirmation
#print axioms Alternatives.room
#print axioms Alternatives.absent
#check Alternatives.room rescheduled
"""
    subprocess.run(["lean","-j2","--stdin"],input=proof,cwd=LEAN,check=True,text=True)
    import loans
    for code in (base, other):
        require(all(not s["memory"] or s["memory"]["span"] for s in code), "lost span")
        loan = code[147]["loan"]
        require(loan and loan["reload"] == 580 and loan["lane"] == 0
                and loan["target"] == "incoming" and code[147]["visits"] > 0, "loan")
    loans.experiment(w, LEAN, graph, moved)
    loans.intervals(w, LEAN, graph, moved)

def costs(w):
    # @ref LLP 0047.007#revision — count the loops of the original
    # portable definition, separately from the graph's instruction count.
    graph = (HERE/"solver.lsrm").read_text()
    case = w/"fuel.cases"
    counts = Counter()
    checks = 0
    lines = (w/"solver.cases").read_text().splitlines()
    for line,(g,e,d,u,limit,result,x,y) in zip(lines,prefixes(w)):
        rows, handlers = len(g)//4, len(e)//2
        turns = result or limit
        # One call of valid plus one call of step per fast row.
        fast = sum(g[i]==i+4 and g[i+1]==2**32-1 and g[i+2]==g[i+3]
                   for i in range(0,len(g),4))
        expected = 1+rows+handlers+len(g)+turns*(1+rows+handlers+fast)
        case.write_text(line+"\n")
        report = query(w,"carry",graph,case,budgets=(10000000,expected))
        if expected>1:
            query(w,"carry",graph,case,"FuelExhausted",(10000000,expected-1))
            checks += 1
        counts["instructions"] += sum(t["visits"] for t in report["code"])
        counts["fuel"] += expected
    require(len(lines)==521,"replay size")
    # A malformed shape returns after the call of valid. It never pays
    # the cost of a traversal. The same topology can converge in one
    # pass with no uses or take three passes on the self edge.
    case.write_text("[1] [] [0] [0] [0] [0] 4 => 18446744073709551615 [0] [0]\n")
    query(w,"carry",graph,case,budgets=(10000000,1))
    for use,passes in [(0,1),(1,3)]:
        case.write_text(f"[0,4294967295,0,0] [] [0,0,0,0] [{use},0,0,0] [0,0,0,0] [0,0,0,0] 4 => {passes} [{use},0,0,0] [{use},0,0,0]\n")
        fuel = 6+2*passes
        query(w,"carry",graph,case,budgets=(10000000,fuel))
        query(w,"carry",graph,case,"FuelExhausted",(10000000,fuel-1))
    print("budgets (CLI minimum 1)",len(lines),"insufficient",checks,dict(counts))

def experiment(root, w, out):
    libs = engine(root)
    apps = [w/(name+".ibc") for name in APPS]
    for image in apps:
        subprocess.run([libs["ibex3c"],root/f"bench/apps/{image.stem}.tsx","-o",image],check=True)
    sweep.region_cases(w,root,libs,apps)
    opportunities(w)
    schedules(w)
    costs(w)
    build_k(w)
    build_driver(root,w,libs)
    measure(w,out)
    summarize(out)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("ibex",type=Path,nargs="?")
    parser.add_argument("--csv",type=Path,required=True)
    args = parser.parse_args()
    if args.ibex is None:
        summarize(args.csv)
    else:
        with tempfile.TemporaryDirectory() as tmp:
            experiment(args.ibex.resolve(),Path(tmp),args.csv.resolve())
