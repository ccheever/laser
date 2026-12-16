"""Portable worker suite. All staged Rust bodies come from the pinned source."""
import csv,hashlib,json,os,platform,re,shutil,struct,subprocess,sys
from pathlib import Path
S=Path(os.environ["S"])
laser=os.environ["LASER"]
mode=sys.argv[1] if len(sys.argv)>1 else "check"
commands=[]

def run(args,log,allowed=(0,),**kwargs):
    p=subprocess.run(args,text=True,capture_output=True,**kwargs)
    (S/log).write_text(p.stdout+"\n"+p.stderr)
    cmd=" ".join(map(str,args)).replace(str(S),"$W").replace(laser,"$LASER")
    cmd=cmd.replace(os.environ["CARGO_TARGET_DIR"],"$CARGO_TARGET_DIR")
    if "GV_ENTRY" in kwargs.get("env",{}):
        env=kwargs["env"]
        cmd=f'GV_ENTRY={env["GV_ENTRY"]} GV_CONTROL={env["GV_CONTROL"]} GV_CHANGE={env["GV_CHANGE"]} '+cmd
    if "GV_BYPASS" in kwargs.get("env",{}):
        cmd="GV_BYPASS="+kwargs["env"]["GV_BYPASS"]+" "+cmd
    if os.environ.get("RUST_TREE"):
        cmd=cmd.replace(os.environ["RUST_TREE"],"$RUST_TREE")
    if "RUSTC_WRAPPER" in kwargs.get("env",{}):
        cmd="RUSTC_WRAPPER=oracle/rustc.py "+cmd
    commands.append(dict(command=cmd,exit=p.returncode))
    if p.returncode not in allowed:
        for line in p.stdout.splitlines():
            if line.startswith('{"reason":"compiler-message"'):
                msg=json.loads(line)["message"]
                if msg["level"]=="error": print(msg["rendered"],file=sys.stderr)
        print((p.stdout+"\n"+p.stderr)[-2500:],file=sys.stderr)
        sys.exit(p.returncode)
    if args[:2]==[laser,"test"]:
        result=json.loads(p.stdout)
        sys.path.insert(0,str(Path("../oracle").resolve()))
        import laser_report
        laser_report.check(result,args[2])
    return p.stdout

skipped=[]

def skip(binary,case,name,var="GV_TRACES"):
    # Exercise a real successful early return in a separate process. A timeout
    # or setup failure does not meet the failed-test requirement.
    args=[binary,"--exact",case,"--test-threads=1"]
    output=run(args,name+"-bypass.log",env={**os.environ,var:str(S/"discard"),"GV_BYPASS":name},
               allowed=(101,),timeout=30)
    assert "test "+case+" ... FAILED" in output and "1 failed" in output
    skipped.append(name)

def build():
    import owner
    owner.stage(S)
    run(owner.assemble(S,S),"owner-build.log")
    import campaign
    radix,base=campaign.radix()
    fields=Path("../vendor/manifest/bytes.lsrk").read_text().splitlines()
    space=next(line for line in fields if line.startswith("const GM_SPACE:"))
    prefix=radix+space+"\n"+Path("../vendor/manifest/hash.lsrk").read_text().split("\n// Opaque continuation",1)[0]+"\n"
    (S/"cache.prefix").write_text(prefix)
    src=prefix+"\n".join(Path(f).read_text() for f in Path("join.txt").read_text().splitlines())
    (S/"wcore.lsrk").write_text(src)
    output=run([laser,"build",S/"wcore.lsrk","--release","--lean","--emit-abi",S/"abi",
                "--static-lib",S/"libwcore.a"],"build.log")
    approved,total=map(int,re.search(r"(\d+)/(\d+) CheckIr sites approved by Lean",output).groups())
    # The production ABI stays untouched. Build an instrumented adapter for
    # the paired test executables, with one switch per generated entry.
    binding=(S/"abi/wcore.rs").read_text()
    def fault(m):
        return m[0]+("""
    static SKIP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *SKIP.get_or_init(|| std::env::var("GV_BYPASS").as_deref()==Ok("%s")) {
        return Ok(Default::default())
    }
""" % m[1])
    binding=re.sub(r"(?m)^pub fn (gv_\w+)\([^\n]+\{",fault,binding)
    import flow
    binding=flow.instrument(S,binding)
    (S/"adapter.rs").write_text(binding)
    run(["rustc","--edition=2024","--crate-type=rlib","--crate-name","worker_bridge",S/"adapter.rs",
         "-L",f"native={S}","-lstatic=wcore","-lstatic=gvcompiler","-o",S/"libworker_bridge.rlib"],"bridge.log")
    return dict(base=base,approved=approved,total=total,residual=total-approved,sha256=hashlib.sha256(src.encode()).hexdigest())

def threads():
    import threads
    threads.stage()
    results={}
    for kind in ("stock","overlay"):
        root=S/kind
        args=["rustc","--edition=2024","--test",root/"src/lib.rs","--cfg",'feature="surface-tests"',"-o",root/"test"]
        if kind=="overlay":
            args += ["--extern",f"worker_bridge={S}/libworker_bridge.rlib"]
        run(args,kind+"-build.log")
        log=run([root/"test","--test-threads=1"],kind+".log",env={**os.environ,"GV_TRACES":str(root/"traces")},timeout=160)
        results[kind]=sorted(re.findall(r"^test (.*?) \.\.\. ok$",log,re.M))
    assert results["stock"]==results["overlay"] and "gv_worker_traces" in results["stock"]
    skip(S/"overlay/test","gv_one_worker","gv_workers_step")
    skip(S/"overlay/test","gv_one_join","gv_join_step")
    path=S/"stock/traces"
    assert path.read_bytes()==(S/"overlay/traces").read_bytes()
    if mode=="record":
        shutil.copyfile(path,"oracle/traces")
    assert path.read_bytes()==Path("oracle/traces").read_bytes()
    return dict(tests=results["stock"],passed_per_side=len(results["stock"]))

def replay():
    batches=[]
    joins=[]
    for line in Path("oracle/traces").read_text().splitlines():
        op,*data=line.split()
        if op=="batch": batches.append(bytearray())
        elif op=="pool": batches[-1].extend(struct.pack("<11I",*map(int,data)))
        elif op=="join": joins.append(bytes(map(int,data)))
        else: raise ValueError(op)
    sources=[]
    for name,file,rows,func in [("kept","pool",batches,"gv_workers_trace"),("thread_join","join",joins,"gv_workers_join")]:
        body=Path(f"oracle/{file}_tests.lsrk").read_text()
        for i,b in enumerate(rows):
            buf="".join(f"\\x{n:02x}" for n in b)
            body+=f'\npub fn test_gv_{file}_{i}() -> bool:\n\treturn {func}(b"{buf}")\n'
        (S/(name+".tests")).write_text(body)
        sources.append(body)
    from cache_vectors import render
    n,cache_cases=render(Path("oracle"))
    (S/"cache.tests").write_text(cache_cases)
    sources.append(cache_cases)
    import warm_vectors,pipeline_vectors
    sizes={}
    for name,mod in (("warm",warm_vectors),("pipelines",pipeline_vectors)):
        sizes[name],body=mod.render(Path("oracle"))
        (S/(name+".tests")).write_text(body)
        sources.append(body)
    (S/"replay.lsrk").write_text((S/"wcore.lsrk").read_text()+"\n"+"\n".join(sources))
    result=json.loads(run([laser,"test",S/"replay.lsrk","--json"],"test.log"))
    assert result["ok"] and result["passed"]==sum(body.count("pub fn test_") for body in sources) and len(result["arms"])==3
    return dict(**sizes,cache=n,batch_steps=sum(map(len,batches))//44,joins=len(joins),tests=result["passed"],arms=result["arms"])

def unit(name):
    tests=Path(f"oracle/{name}_tests.lsrk").read_text()
    (S/(name+".tests")).write_text(tests)
    path=S/(name+".lsrk")
    path.write_text(Path(name+".lsrk").read_text()+"\n"+tests)
    stats=json.loads(run([laser,"test",path,"--json"],name+".log"))
    assert stats["passed"]==tests.count("pub fn test_")
    return dict(tests=stats["passed"],arms=stats["arms"])


def mutations(only=None):
    sys.path.insert(0,str(Path("../oracle").resolve()))
    from sweeps import previous
    import campaign
    counts={}
    for name in ("thread_join","kept","cache","messages","warm","pipelines","compiler","handoff","warm_queue","compiler_owner"):
        if only and name not in only:
            continue
        saved=None if name.startswith("compiler") or name in ("handoff","warm_queue") else previous("workers",name)
        if saved:
            saved=campaign.historical(name,S,saved)
        if saved:
            counts[name]=saved
            continue
        if name in ("cache","messages"):
            inputs='"$S/cache.prefix" cache.lsrk messages.lsrk "$S/cache.tests"'
        else:
            inputs=f'{name}.lsrk "$S/{name}.tests"'
        command=('if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
                 f'cat {inputs} > mutated.lsrk && "$LASER" test mutated.lsrk --json')
        shell='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
        if name in ("compiler","handoff","warm_queue"):
            command=shell+('cp "$S"/shared.lsrk "$S"/context.lsrk "$S"/compile_turn.lsrk '
                           '"$S"/native_result.lsrk "$S"/prepared.lsrk . && '
                           f'cat {name}.lsrk "$S/{name}.tests" > mutated.lsrk && "$LASER" test mutated.lsrk --json')
        if name=="compiler_owner":
            command=shell+'python3 oracle/owner.py'
        table=S/(name+".tsv")
        import campaign
        args=["kmutate",name+".lsrk","--root",".","--jobs","2","--timeout","120","--run",command]
        cached=campaign.key(name,S,args)
        if cached.exists():
            proof=json.loads(cached.read_text())
            commands.append(proof["command"])
            table.write_text(proof["rows"])
        else:
            run([*args,"--out",table],name+"-mutations.log",allowed=(0,1))
        with table.open() as f:
            rows=list(csv.DictReader(f,delimiter="\t"))
        assert len(rows)==40
        survivors=[(r["file"],r["line"],r["was"],r["became"],r["result"],r["source"]) for r in rows if r["result"]!="refused"]
        # At 72 the subtraction yields zero too. Do not waive any other change.
        expected=[("cache.lsrk","8","<","<=","SURVIVED","if limit<72: return 0")] if name=="cache" else []
        if name=="messages":
            # Zero already returned SUCCESS above the signed decimal fallback.
            expected=[("messages.lsrk","61","<","<=","SURVIVED","if code<0:")]
        assert survivors==expected, survivors
        assert commands[-1]["exit"]==int(bool(expected))
        assert all(r["file"]==name+".lsrk" for r in rows)
        cached.write_text(json.dumps(dict(command=commands[-1],rows=table.read_text())))
        counts[name]=dict(seeded=len(rows),refused=len(rows)-len(survivors),equivalent=survivors,
                          compiler=os.environ["K_PIN"],cache_key=cached.stem)
    return counts

if __name__=="__main__":
    assert mode in ("test","check","bench","integrated","record","mutations")
    version=run([laser,"--version"],"version.log").strip()
    assert "git="+os.environ["K_PIN"] in version
    lean=build()
    lean["compiler_version"]=version
    lean["owner_sha256"]=hashlib.sha256((S/"gvcompiler.lsrk").read_bytes()).hexdigest()
    if mode=="integrated":
        from integrate import suite
        results=suite(S,run,commands)
        (S/"suite.json").write_text(json.dumps(results,indent=2))
        sys.exit(int("blocked" in results or any(v["overlay"]["exit"] for v in results.values())))
    if mode=="bench":
        from cache import cache
        samples=cache(S,run,S/"libworker_bridge.rlib",Path("oracle"),skip,bench=True)
        Path("baseline.json").write_text(json.dumps(dict(workload="2048 x 4096 byte seal/open",
            compiler=os.environ["K_PIN"],exact3=os.environ["EXACT3_PIN"],host=platform.platform(),
            rustc=run(["rustc","--version"],"rustc.log").strip(),pairs=samples),indent=2)+"\n")
        sys.exit(0)
    integrated={}
    if mode not in ("test","mutations"):
        integrated=threads()
        from cache import cache
        integrated.update(cache(S,run,S/"libworker_bridge.rlib",Path("oracle"),skip))
        import flow
        integrated["adapter_flow"]=flow.verify(S,run,S/"cache-reference/vulkan")
        integrated["early_returns_refused"]=skipped
        assert len(set(skipped))==12
        for stem in ("cache","launch","pipeline","meter"):
            name=stem+"-vectors"
            if mode=="record":
                shutil.copyfile(S/name,Path("oracle")/name)
            assert (Path("oracle")/name).read_bytes()==(S/name).read_bytes()
    import owner,portable
    stats=replay()
    stats["meter"]=owner.replay(S,run)
    stats["handoff"]=unit("handoff")
    stats["warm_queue"]=unit("warm_queue")
    stats["wasm32"]={src:portable.wasm(S,run,src,n) for src,n in
                     [("replay",stats["tests"]),("meter",stats["meter"]["tests"]),("handoff",stats["handoff"]["tests"]),("warm_queue",stats["warm_queue"]["tests"])]}
    print(lean,integrated,stats,flush=True)
    if mode in ("check","mutations"):
        if mode=="mutations":
            print(mutations(),flush=True)
            sys.exit(0)
        from integrate import suite
        results=suite(S,run,commands)
        refused=mutations()
        evidence=dict(exact3=os.environ["EXACT3_PIN"],compiler=os.environ["K_PIN"],
                      host=[platform.system(),platform.machine()],rustc=run(["rustc","--version"],"rustc.log").strip(),
                      commands=commands,rung1=lean,rung2=stats,native=integrated,mutations=refused,integration=results,rung3=False)
        Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
