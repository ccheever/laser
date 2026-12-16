import shutil, hashlib, json, os, platform, subprocess, sys
from pathlib import Path

here = Path.cwd()
api = Path(os.environ.get("TREE_API",here.parent)).resolve()
out = Path(os.environ["TMPDIR"]).resolve()
laser = os.environ["LASER"]
rust = Path(os.environ.get("RUST_TREE", ".")).resolve()
pin = here/"oracle/compiler-pin"
def digest():
    return hashlib.sha256(Path(laser).read_bytes()).hexdigest()
evidence = dict(exact3=os.environ.get("EXACT3_PIN"),
                laser=os.environ.get("K_PIN") or os.environ.get("LASER_PIN"), host=platform.platform(), commands=[])

def run(*args, cwd=out, fail=False, env=None):
    cmd = list(map(str,args))
    p = subprocess.run(cmd, cwd=cwd, env=env, stdout=subprocess.PIPE, text=True)
    prefix="CARGO_PROFILE_RELEASE_LTO=false " if env and env.get("CARGO_PROFILE_RELEASE_LTO")=="false" else ""
    if env and env.get("CCC_OVERRIDE_OPTIONS")=="#x-fuse-ld=lld":
        prefix="CCC_OVERRIDE_OPTIONS='#x-fuse-ld=lld' "+prefix
    evidence["commands"].append(prefix+" ".join(cmd).replace(str(pin),"$COMPILER_PIN").replace(str(here),"$TREE").replace(str(out),"$OUT")
                                .replace(str(Path(os.environ["CARGO_TARGET_DIR"])),"$TARGET").replace(laser,"laser").replace(str(out.parent),"$TARGET"))
    if (p.returncode != 0) != fail:
        print(p.stdout[-3000:])
        raise RuntimeError(cmd)
    return p.stdout

def test_entry(name,fail=False):
    # The SDK 27 libm.tbd stubs require Apple's native linker. Limit
    # the override to the C test drivers. Keep all K arms and flags.
    env=None
    if sys.platform=="darwin":
        env={**os.environ,"CCC_OVERRIDE_OPTIONS":"#x-fuse-ld=lld"}
    data=json.loads(run(laser,"test",name,"--json","--native-timeout-ms","3600000",fail=fail,env=env))
    assert data["test_report_version"]==2 and not data["entry_errors"]
    entry,=data["entries"]
    assert entry["path"]==name and entry["status"]=="complete",entry
    assert data["ok"]!=fail and (data["failed"]>0)==fail
    assert all(t["status"] in ("passed","failed") for t in entry["tests"])
    return data

def flags():
    data=run("cargo","build","--offline","--locked","-p","exact-layout","--release",
             "--message-format=json", cwd=rust,env={**os.environ,"CARGO_PROFILE_RELEASE_LTO":"false"})
    libs={r["target"]["name"]:Path(f) for r in map(json.loads,data.splitlines()) if "filenames" in r
          for f in r["filenames"] if f.endswith(".rlib")}
    flags.dependencies=libs
    return ["--edition=2024","-Copt-level=3","-Cpanic=abort","--extern",f"exact_layout={libs['exact_layout']}",
            *sorted({f"-Ldependency={lib.parent}" for lib in libs.values()})]

def production():
    paths=Path("SOURCES").read_text().split()
    if not os.environ.get("TREE_PORTABLE"):
        paths[paths.index("portable.lsrk")]="session.lsrk"
        paths.extend(["provider.lsrk","journal.lsrk","pages.lsrk","calcs.lsrk","transactions.lsrk","debug.lsrk"])
    return paths

def siblings():
    if os.environ.get("TREE_PORTABLE"): return []
    return ["tree.lsrk","styles.lsrk","leaves.lsrk","fields.lsrk","calculations.lsrk","paged_tree.lsrk"]

def stage(folder):
    for name in siblings():
        src=api/"shared"/name
        dst=folder/name
        # The compiler requires regular sibling files. Stage build inputs
        # in scratch only. Never publish another copy of a shared module.
        assert dst.resolve()!= (here/name).resolve()
        shutil.copyfile(src,dst)
        assert dst.read_bytes()==src.read_bytes()
        evidence.setdefault("modules",{})[name]=hashlib.sha256(src.read_bytes()).hexdigest()

def implementation_file(path):
    body=path.read_text()
    if path==api/"txn/owners/capture.lsrk":
        # Import just the node owner and operations. Its siblings also
        # contain unrelated graph/cache operations with separate imports.
        return body[body.index("record LaTxnNodeSave:"):body.index("// Keep the key returned")]
    if path==api/"shared/node_journal.lsrk":
        # capture now carries the complete field save. Older journal
        # publications still refer to the former direct style member.
        return body.replace("saved.style.", "saved.fields.styles.")
    if path==here/"undo.lsrk" and not os.environ.get("TREE_PORTABLE"):
        # The lead extracts its two independent reference loops by name
        # from this file. Link the module-backed pair in journal.lsrk.
        body,reference=body.split("// Parent reference loops.")
        assert reference.count("\nfn ")==2
    return body

def sources():
    import ast
    recipe=ast.parse((api/"oracle/run.py").read_text())
    core=next(ast.literal_eval(a.value) for a in recipe.body if isinstance(a,ast.Assign) and getattr(a.targets[0],"id","")=="SOURCES")
    files=[api/n for n in core]
    files.append(here/"vendor/base/002/text.lsrk")
    files.extend(api/"lengths"/n for n in (api/"lengths/SOURCES").read_text().split())
    if not os.environ.get("TREE_PORTABLE"):
        for name in ["calc_values.lsrk","paged_text.lsrk","ancestors.lsrk","node_journal.lsrk","style_debug.lsrk",
                     "../graph/lifetime.lsrk","../txn/rollback.lsrk","../txn/owners/capture.lsrk"]:
            path=(api/"shared"/name).resolve()
            files.append(path)
            evidence.setdefault("includes",{})[name]=hashlib.sha256(path.read_bytes()).hexdigest()
    stage(out)
    files.extend(here/p for p in production())
    sources.inputs=files
    items=[implementation_file(f) for f in files]
    # Import directives must precede all joined private declarations.
    body="\n".join(items)
    import re
    return "\n".join(re.findall("^from .+$",body,re.M))+"\n"+re.sub("^from .+\n","",body,flags=re.M)

def vendor_check():
    root=Path(os.environ.get("BASE_SNAPSHOTS",api.parents[1]/"base/snapshot"))
    snapshots=sorted(p for p in root.iterdir() if p.is_dir() and p.name.isdigit())
    newest=snapshots[-1]
    copies=[(here/"vendor/base/002/text.lsrk","text.lsrk"),
            (api/"vendor/base/table.lsrk","table.lsrk")]
    for rel in (api/"lengths/SOURCES").read_text().split():
        if rel.startswith("vendor/base/"):
            copies.append((api/"lengths"/rel,"/".join(Path(rel).parts[3:])))
    evidence["base"]={}
    for path,rel in copies:
        matches=[p.name for p in snapshots if (p/rel).is_file() and (p/rel).read_bytes()==path.read_bytes()]
        print("base",rel,"matches",matches,flush=True)
        assert newest.name in matches,(path,newest.name,matches)
        evidence["base"][rel]=newest.name

def compare_private():
    stock=(rust/"layout/api/src/style/admission.rs").read_text()
    (out/"planner.rs").write_text(stock[stock.index("#[derive(Default)]\npub(super) struct RefusingChildren"):stock.index("/// Classifies one")])
    for name in ("bitmap","unicode","wide"):
        (out/(name+".rs")).write_text(Path("oracle",name+".rs").read_text())
        run("rustc","--edition=2024","-O","-Lnative=.","-lstatic=tree",name+".rs")
    for source in ("oracle/refusals.rs","oracle/adapter/refusal.rs"):
        shutil.copyfile(source,out/Path(source).name)
    run("rustc",*flags(),out/"refusals.rs",f"-Lnative={out}","-lstatic=tree","-o",out/"refusals",cwd=rust)
    evidence["rung2"]["refusals"]=int(run("./refusals"))
    *counts,edges,appends,polls=map(int,run("./bitmap").split())
    assert len(counts)==3 and edges>=24 and appends>0 and polls>=sum(counts)+edges+appends
    evidence["rung2"]["bitmap_state"]=dict(edges=edges,appends=appends,polls=polls,seed="0x9b709385")
    assert sum(counts)>=200000 and min(counts)>0
    evidence["rung2"]["bitmap_ops"]=counts
    evidence["rung2"]["case_mappings"],evidence["rung2"]["debug_scalars"]=map(int,run("./unicode").split())
    evidence["rung2"]["wide_lengths"]=int(run("./wide"))
    print("Bitmap operations",counts,"Unicode mappings",evidence["rung2"]["case_mappings"],flush=True)

def harvest():
    args=flags()
    run("rustc",*args,here/"oracle/answers.rs","-o",out/"answers",cwd=rust)
    raw=run("./answers")
    stock=(rust/"layout/api/src/style/tests.rs").read_text()
    part=stock[stock.index("fn authored_lengths_"):stock.index("fn whole_tree_state_")]
    (out/"lengths.rs").write_text(Path("oracle/lengths.rs").read_text()+part.replace("#[test]",""))
    run("rustc",*args,out/"lengths.rs","-o",out/"lengths",cwd=rust)
    raw+=run("./lengths")
    (out/"answers.txt").write_text(raw)
    assert raw==Path("oracle/answers.txt").read_text()
    return raw

def vectors():
    raw=Path("oracle/answers.txt").read_text() if os.environ.get("KMUTATE_ROOT") else harvest()
    tests=[]
    for i,line in enumerate(raw.splitlines()):
        if line.startswith(("length","edges")):
            from fixtures import lengths
            tests.append(lengths(line,i))
            continue
        if line.startswith("admission"):
            from fixtures import admission
            tests.append(admission(line))
            continue
        if line.startswith("state_values "):
            from fixtures import state_values
            tests.append(state_values(line))
            continue
        if line.startswith("state"):
            from fixtures import state
            tests.append(state(line))
            continue
        if line.startswith("undo"):
            from fixtures import undo
            tests.append(undo(line))
            continue
        if line.startswith("tree"):
            from fixtures import trace
            tests.append(trace(line))
            continue
        if line.startswith("order"):
            from fixtures import order
            _,n,digest=line.split()
            if int(n)<=257: tests.append(order(int(n),digest))
            continue
        if line.startswith("children"):
            from fixtures import children
            tests.append(children(line))
            continue
        if line.startswith("scan"):
            _,change,answer=line.split()
            tests.append(f"pub fn test_la_tree_scan_{change}() -> bool:\n\treturn la_tree_fixture_scan({change})=={answer}\n")
            continue
        rule,n,b,answer=map(int,line.split())
        tests.append(f"""pub fn test_la_tree_render_{i}() -> bool:
	var a: FixedArray[u8, {max(1,n)}]=fixed_new()
	for j in 0..<{n}:
		a[j]=32
""" + (f"\ta[{n-1}]={b}\n" if n else "") +
        f"\treturn la_rendered_text(text: a.as_slice().take({n}), rule: {rule})=={str(bool(answer)).lower()}\n")
    evidence["vectors"]=len(tests)
    return "\n".join(tests)

def implementation():
    src=sources()+"\n"+Path("oracle/order.lsrk").read_text()+"\n"+Path("oracle/adapter/order.lsrk").read_text()
    src+="\n"+Path("oracle/adapter/admission.lsrk").read_text()
    src+="\n"+Path("oracle/adapter/reads.lsrk").read_text()
    return src

def session_calls(body):
    # The published child operation needs a writable loan even on rewind.
    if os.environ.get("TREE_PORTABLE"): return body
    return body.replace("la_simple_tree_restore_children(edit m:, h:,", "la_simple_tree_restore_children(edit m:, edit h:,")

def replay_source(src):
    if not os.environ.get("TREE_PORTABLE"):
        src+="\n"+Path("oracle/session.lsrk").read_text()
        src+="\n"+(api/"shared/ancestors_tests.lsrk").read_text()
        src+="\n"+(api/"shared/style_debug_tests.lsrk").read_text()
    src+="\n"+(api/"leaf/table.lsrk").read_text()
    return src+"\n"+"\n".join(session_calls(Path(f"oracle/{p}.lsrk").read_text()) for p in ["lengths","trace","rollback","children","boundaries","regressions"])+"\n"+vectors()

def generated():
    (out/"generated.rs").write_text(Path("oracle/generated.rs").read_text())
    run("rustc",*flags(),out/"generated.rs",f"-Lnative={out}","-lstatic=tree","-o",out/"generated",cwd=rust)
    count,steps,invalid,retries,paged=map(int,run("./generated").split())
    assert count>=paged>=1_000_000 and steps>count and invalid>0
    evidence["rung2"]["generated"]=dict(valid=count,paged=paged,scan_steps=steps,invalid_utf8=invalid,heap_retries=retries,seed="0x5eed1248")
    print("Generated text cases",evidence["rung2"]["generated"],flush=True)

def check():
    src=implementation()
    if "audit" in sys.argv:
        replay=replay_source(src)+"\n"+Path("oracle/limits.lsrk").read_text()
        stamp=Path(os.environ["TREE_AUDIT"])/hashlib.sha256((digest()+str(evidence.get("modules"))+replay).encode()).hexdigest()
        if not stamp.exists():
            Path(out/"fault.lsrk").write_text(replay)
            result=test_entry("fault.lsrk")
            assert result["ok"] and result["passed"]==replay.count("pub fn test_la_")
            stamp.touch()
        return
    vendor_check()
    Path(out/"owner.lsrk").write_text(src)
    evidence["compiler_sha256"]=digest()
    evidence["compiler_commit"]=evidence["laser"]
    assert pin.read_text().strip()==evidence["compiler_commit"]==evidence["laser"]
    evidence["compiler_version"]=run(laser,"--version").strip()
    assert "git="+evidence["compiler_commit"] in evidence["compiler_version"].split()
    if not "build" in sys.argv:
        assert evidence["exact3"]=="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f"
        evidence["rustc"]=run("rustc","--version",cwd=rust).strip()
        assert evidence["rustc"].startswith("rustc 1.100.1 ")
    evidence["rung1"]={}
    for target in ["native64","wasm32"]:
        arg="--target="+target
        v=json.loads(run(laser,"verify","owner.lsrk",arg,"--lean","--json"))
        assert v["lean_certify_ok"] and v["ok"]
        opts=["--emit-abi",".","--static-lib","libtree.a"] if target=="native64" else ["-o","tree.wasm"]
        run(laser,"build","owner.lsrk",arg,"--release","--lean",*opts)
        total=v["lean_total_sites"]
        good=v["lean_approved_sites"]
        evidence["rung1"][target]=dict(approved=good,residual=total-good)
        print(target,good,total)
    if "build" in sys.argv: return
    shutil.copyfile(out/"owner.rs",out/"tree.rs")
    if "bench" in sys.argv:
        os.environ["TREE_ABI"]=str(out/"tree.rs")
        run("rustc",*flags(),here/"oracle/bench.rs",f"-Lnative={out}","-lstatic=tree","-o",out/"bench",cwd=rust)
        print(run("./bench"))
        return
    replay=replay_source(src)
    (out/"replay.lsrk").write_text(replay)
    r=test_entry("replay.lsrk")
    assert r["ok"] and r["passed"]==replay.count("pub fn test_la_") and len(r["arms"])==3
    evidence["rung2"]={k:r[k] for k in ["passed","failed","arms"]}
    print(evidence["rung2"])
    (out/"large.rs").write_text(Path("oracle/large.rs").read_text())
    run("rustc","--edition=2024","-Copt-level=3","-Lnative=.","-lstatic=tree","large.rs")
    run("./large")
    run("node",here/"oracle/large.mjs")
    generated()
    compare_private()
    sizes=[int(x.split()[1]) for x in (out/"answers.txt").read_text().splitlines() if x.startswith("order ")]
    assert {16,64,65,128,129,257,8192,65536}<=set(sizes)
    evidence["rung2"]["order_traces_per_target"]=len(sizes)
    if "trial" in sys.argv: return
    seeds=[("b==12","b==11"),("checkpoint[6]==version","true"),("checkpoint[1]==identity","true"),("display==LA_DISPLAY_NONE or","false or")]
    seeds.extend([("at: start, length: end-start, offset: 0", "at: 1, length: end-start, offset: 0"),
                  ("shifted=(part<<1)|b.carry", "shifted=part<<2"),
                  ("h[at]=h[at]|mask", "h[at]=h[at]")])
    seeds.extend([("m[0]=m[0]+1","m[0]=m[0]+2"),
                  ("m[la_tree_row(key.index)+3]=epoch", "m[la_tree_row(key.index)+3]=0"),
                  ("m[6]=1\n\treturn m[7]", "m[6]=0\n\treturn m[7]"),
                  ("version: snap.version, class: snap.class, retiring: 0", "version: 0, class: snap.class, retiring: 0"),
                  ("if rule==4: return class!=1", "if rule==4: return false"),
                  ("bit=la_tree_next(m:, h:, r:, start: bit+1)", "bit=LA_TREE_NONE"),
                  ("if refusal!=0: return refusal","if refusal!=0: return 0")])
    extra={
        "m[r+37]!=0: return 2":("m[r+37]!=0: return 0","nan_subtree"),
        "g.count<128:":("g.count<127:","insert_limit"),
        "as_u64(i)==m[r+18] or":("false or","bitmap_append"),
        "m[16]=m[16]+%1":("m[16]=m[16]+%2","dimension_reads"),
        "m[10]=m[10]+1":("m[10]=m[10]+2","vertical_path"),
        "if t.properties.present: hints.unproven_natural_height":("if false: hints.unproven_natural_height","restyle"),
        "let after=count-old+fresh":("let after=count-old+fresh+1","vertical_path"),
        "dst[2]=end-start":("dst[2]=0","order_16"),
        "return la_lengths_linear_at(expr: e, basis:)":("return la_lengths_linear_at(expr: e, basis: 0)",r"length_\d+"),
        "style_epoch: snap.style_epoch":("style_epoch: m[0]","restyle"),
        'text: b"Some(0x"':('text: b"Some(0X"',"state_values"),
        "done==1 and was!=now":("done==1 and was==now","write_requests"),
        "if done==1 and table:":("if done==2 and table:","undo_services"),
        "let join=g.count<=64 and end<n":("let join=g.count<64 and end<n","group_limit"),
        "if nibble>9: ch=nibble+87":("if nibble>=9: ch=nibble+87","state_values"),
        "as_u64(i)==m[r+18] or as_u64(i)>=size":("as_u64(i)==m[r+18] or as_u64(i)>size","sparse_insert"),
        "if walk[0]!=0: walk[top+5]=LA_TREE_BEFORE":("if walk[0]!=0: walk[top+5]=0","audit_contents"),
        "if m.len==0 or m[0]==0xffffffffffffffff":("if m.len==0 or m[0]==0xfffffffffffffffe","audit_turn"),
        "result[1]=ticket.generation":("result[1]=0","directory"),
        "dst[9]=saved.epoch":("dst[9]=saved.style_epoch","saved_fields"),
        "wire[15]=2":("wire[15]=0","saved_fields"),
        "child[2]=m[r+3]":("child[2]=m[0]","saved_row"),
        "h[5]=saved.parent_epoch":("h[5]=0","saved_row"),
        "if stage==14:":("if stage==13:","debug_text"),
        "if x>=size.width or y>=size.height":("if x>size.width or y>=size.height","local_style"),
    }
    # The property contribution is observed independently of the flag bits.
    seeds.extend((a,entry[0]) for a,entry in extra.items())
    evidence["seeds"]=[a for a,_ in seeds]
    def reject(item):
        index,(a,b)=item
        assert replay.count(a)==1,(a,replay.count(a))
        print("Mutating",a,flush=True)
        import re
        # Run the relevant witnesses against each mutant, retaining the full clean suite above.
        focused=re.sub(r"pub fn test_la_tree_order_(129|257|128|64)\(",r"fn la_tree_trim_\1(",replay)
        if a in extra:
            keep=extra[a][1]
        elif a.startswith("bit=") or "snap." in a:
            keep=r"rollback_one"
        elif a in [x for x,y in seeds[:4]]:
            keep=r"(scan_\d+|render_\d+|new|measured)"
        elif a in [x for x,y in seeds[4:7]]:
            keep=r"order_(16|65)"
        else:
            keep="trace"
        focused=re.sub(r"pub fn test_la_tree_("+r"(?!"+keep+r"\().+?)\(",r"fn la_tree_unused_\1(",focused)
        assert "pub fn test_la_" in focused, a
        name=f"mutant_{index:02}.lsrk"
        (out/name).write_text(focused.replace(a,b))
        m=test_entry(name,fail=True)
        assert m["failed"]>0
    from concurrent.futures import ThreadPoolExecutor
    # Mutants have individual roots. The uninstrumented archive and
    # Cargo overlay have separate outputs. At most two workers each.
    sys.modules["run_tree"]=sys.modules[__name__]
    from adapter.integrate import integrate
    with ThreadPoolExecutor(max_workers=2) as pool:
        faults=[pool.submit(reject,item) for item in enumerate(seeds)]
        if "quick" not in sys.argv: suites=integrate()
        for result in faults: result.result()
    evidence["mutations_refused"]=len(seeds)
    if "quick" in sys.argv: return
    evidence["rung3"]={"suites":suites,"bypassed":["style/children.rs","TextScan","renders_text","LengthValue predicates","FlexItemKeywords","text and limit edits","dependency walks","ancestor scheduling","undo reparent, field tickets, removed rows and child restoration","job_tree.rs","style/order.rs","RefusingChildren","style/admission.rs projections","style/tree.rs selectors and reads","style/state.rs cursor and field writer","Display",
        "CalcTable storage and resolution","CalcValue installation","calculation intern and rollback",
        "paged slot and StoredText ownership","field journal and ancestor page transitions"]}
    assert evidence["compiler_sha256"]==digest()
    (out/"main.json").write_text(json.dumps(evidence,indent=2)+"\n")

if __name__=="__main__":
    check()
