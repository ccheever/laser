"""Force a skipped dispatch and replace a successful cost in the exact same test."""
import json
from pathlib import Path
import os
import re
from assemble import scratch

def check(run, commands, staged, flags):
    target = scratch/"end_faults"
    target.mkdir(exist_ok=True)
    binding = (scratch/"native/engine.rs").read_text()
    start = binding.index("pub fn te_end_tick(")
    body = binding.index("\n",start)
    end = binding.index("    Ok(out_ret)",body)
    assert binding.index("LaserError::from_status(st)?;",body)<end
    # Keep every native edit intact in the second fault. Only hide the cost.
    binding = binding[:body] + """
    if std::env::var("TE_END_FAULT").as_deref()==Ok("skip") {
        eprintln!("TE_END_SKIP");
        return Err(LaserError::Fail(417));
    }
""" + binding[body:end] + """
    if out_ret>0 && std::env::var("TE_END_FAULT").as_deref()==Ok("free") {
        static SEEN: std::sync::Once = std::sync::Once::new();
        SEEN.call_once(|| eprintln!("TE_END_FREE"));
        return Ok(0);
    }
""" + binding[end:]
    names = (Path(__file__).parent / "native.txt").read_text().split()
    events = target/"events"
    events.mkdir(exist_ok=True)
    ink=(scratch/"te_ink/te_ink.rs").read_text()
    for entry in names:
        (events/entry).unlink(missing_ok=True)
        owner=entry.startswith("te_ink_")
        code=ink if owner else binding
        header="pub fn r#"+entry[7:]+"(" if owner else "pub fn "+entry+"("
        pos=code.index("\n",code.index(header))
        status="        status(" if owner else "    LaserError::from_status(st)?;"
        after=code.index("\n",code.index(status,pos))
        err="Error::Refused" if owner else "LaserError::Fail(417)"
        pre="""
    static ENTRY_CHECK: std::sync::Once = std::sync::Once::new();
    let mut inject = false;
    ENTRY_CHECK.call_once(|| {
        inject=true;
        if std::env::var_os("TE_OBSERVE").is_some() {
            std::fs::write(concat!(env!("TMPDIR"),"/end_faults/events/NAME"),
                std::thread::current().name().unwrap_or_default()).unwrap();
        }
    });
    if inject && std::env::var("TE_SKIP").as_deref()==Ok("NAME") {
        eprintln!("TE_SKIP NAME");
        return Err(ERROR);
    }
"""
        post="""
    // Run the untouched witness instead of completing this dispatch.
    // The original method has no per-step ABI, so substitute at the test
    // result boundary. Require the normal return record independently.
    if inject && std::env::var("TE_STOCK").as_deref()==Ok("NAME") {
        eprintln!("TE_STOCK NAME");
        let result=std::process::Command::new(std::env::var_os("STOCK_EXE").unwrap())
            .current_dir(std::env::var_os("STOCK_ROOT").unwrap())
            .arg("--exact").arg(std::env::var("STOCK_CASE").unwrap())
            .status().unwrap();
        std::process::exit(result.code().unwrap_or(1));
    }
    if inject && std::env::var("TE_POST").as_deref()==Ok("NAME") {
        eprintln!("TE_POST NAME");
        return Err(ERROR);
    }
"""
        def hook(block): return block.replace("NAME",entry).replace("ERROR",err)
        code=code[:pos]+hook(pre)+code[pos:after]+hook(post)+code[after:]
        if owner: ink=code
        else: binding=code
    (target/"called").mkdir(exist_ok=True)
    binding=binding.replace('"/called/','"/end_faults/called/')
    ink=ink.replace('"/called/','"/end_faults/called/')
    (target/"te_ink.rs").write_text(ink)
    run("rustc","--crate-type=rlib","--crate-name","te_ink","--edition=2021","-O",
        "-L","native=.","-l","static=te_ink","end_faults/te_ink.rs","-o","end_faults/libte_ink.rlib")
    (target/"engine.rs").write_text(binding)
    run("rustc","--crate-type=rlib","--crate-name","engine_k","--edition=2021","-O",
        "-L","native=.","-l","static=engine","end_faults/engine.rs","-o","end_faults/libengine_k.rlib")
    overrides={key: v.replace(str(scratch/"libengine_k.rlib"),str(target/"libengine_k.rlib")) + f" --extern te_ink={target}/libte_ink.rlib -L dependency={target}"
               for key,v in flags.items()}
    name = "lines::paint::ends::tests::no_call_between_two_yields_reads_more_of_a_lines_end_than_the_paint_bound"
    result = {}
    for mode in ("control","skip","free"):
        attempt = run("cargo","test","--offline","--locked","--lib","-p","exact-text",
                      "--target-dir",target/"build",name,"--","--exact",cwd=staged,
                      env=dict(os.environ,TE_END_FAULT=mode,**overrides),probe=True)
        commands[-1]=commands[-1].replace("&& ",f"&& TE_END_FAULT={mode} ")
        if mode=="control":
            ok = attempt.returncode==0 and "test result: ok. 1 passed" in attempt.stdout
        else:
            ok = (attempt.returncode!=0 and "TE_END_"+mode.upper() in attempt.stdout and
                  "test result: FAILED. 0 passed; 1 failed" in attempt.stdout)
        if not ok:
            raise RuntimeError(mode+": "+attempt.stdout[-1600:])
        result[mode]=re.search("test result: [^\n]+", attempt.stdout)[0].split(" finished")[0]
    env=dict(os.environ,**overrides)
    env["RUST_TEST_THREADS"]="1"
    logs=run("cargo","test","--offline","--locked","-p","exact-text","--no-run",
             "--target-dir",target/"build","--message-format=json",cwd=staged,env=env)
    stock=scratch/"stock"
    controls=run("cargo","test","--offline","--locked","-p","exact-text","--no-run",
                 "--message-format=json",cwd=stock)
    binaries={}
    for line in controls.splitlines():
        if not line.startswith("{"): continue
        item=json.loads(line)
        if item.get("executable") and item.get("profile",{}).get("test"):
            binaries[item["target"]["name"]]=item["executable"]
    matched={}
    root=staged/"text/engine"
    found={}
    for line in logs.splitlines():
        if not line.startswith("{"): continue
        item=json.loads(line)
        if not item.get("executable") or not item.get("profile",{}).get("test"): continue
        exe=Path(item["executable"])
        matched[exe]=binaries[item["target"]["name"]]
        out=run(exe,cwd=root,env=dict(env,TE_OBSERVE="1"))
        commands[-1]=commands[-1].replace("&& ","&& TE_OBSERVE=1 RUST_TEST_THREADS=1 ")
        assert "test result: ok." in out
        for entry in names:
            path=events/entry
            if not path.exists() or entry in found: continue
            witness=path.read_text()
            if "test "+witness+" ... ok" in out:
                found[entry]=(exe,witness)
        if len(found)==len(names): break
    assert set(found)==set(names),set(names)-set(found)
    refused={}
    for entry,(exe,witness) in sorted(found.items()):
        out=run(exe,"--exact",witness,cwd=root,env=dict(env,TE_SKIP=entry),probe=True)
        commands[-1]=commands[-1].replace("&& ",f"&& TE_SKIP={entry} RUST_TEST_THREADS=1 ")
        assert out.returncode and "TE_SKIP "+entry in out.stdout and "test result: FAILED" in out.stdout,(entry,witness,out.stdout[-800:])
        refused[entry]=witness
    # A native success must still reach the consumer. Inject the error
    # after all of the real edits and require the same test to notice it.
    post={}
    for entry,(exe,witness) in sorted(found.items()):
        out=run(exe,"--exact",witness,cwd=root,env=dict(env,TE_POST=entry),probe=True)
        commands[-1]=commands[-1].replace("&& ",f"&& TE_POST={entry} RUST_TEST_THREADS=1 ")
        assert out.returncode and "TE_POST "+entry in out.stdout and "test result: FAILED" in out.stdout,(entry,witness,out.stdout[-800:])
        post[entry]=witness
    from runtime_calls import verify
    replaced={}
    for entry,(exe,witness) in sorted(found.items()):
        marker=target/"called"/entry
        assert marker.exists(),entry
        marker.unlink()
        try:
            out=run(exe,"--exact",witness,"--nocapture",cwd=root,
                    env=dict(env,TE_STOCK=entry,STOCK_CASE=witness,STOCK_EXE=matched[exe],
                             STOCK_ROOT=str(stock/"text/engine")))
            commands[-1]=commands[-1].replace("&& ",f"&& TE_STOCK={entry} STOCK_CASE={witness} STOCK_EXE={matched[exe]} STOCK_ROOT=$TMPDIR/stock/text/engine ").replace(str(scratch),"$TMPDIR")
            assert "TE_STOCK "+entry in out and "test result: ok. 1 passed" in out,(entry,out[-500:])
            try:
                verify({entry},{path.name for path in marker.parent.iterdir()})
            except RuntimeError:
                replaced[entry]=witness
        finally:
            marker.unlink(missing_ok=True)
    assert set(replaced)==set(names)
    return dict(test=name,results=result,dispatch_refused=refused,post_call_refused=post,
                stock_test_result_refused=replaced)
